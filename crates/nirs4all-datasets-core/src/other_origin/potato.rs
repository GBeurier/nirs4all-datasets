// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Mendeley potato edition 3 plot-level spectral products.

use std::collections::HashMap;
use std::io::Cursor;

use serde_json::Value;
use zip::ZipArchive;

use super::{
    check_dimensions, invalid, number, output, spectrum, table, write_axis, writer, Table,
};
use crate::browser::BrowserFile;
use crate::hash::sha256_hex_bytes;
use crate::Result;

const SHA256: &str = "65e52c468cf68e77b47caae980f1033fad1b5e4016c4a501c2ae8705aa075205";
pub(super) const ARCHIVE: &str = "potato_vnir_swir_pnn_2024.zip";
const ROOT: &str = "potato_vnir_swir_pnn_2024";
const PLOTS: usize = 60;
const CONDITIONS: [&str; 3] = ["field_canopy", "lab_fresh_leaf", "lab_powder"];
const PNN_FIELDS: [&str; 5] = [
    "plot_id",
    "plot_num",
    "PNN_percent",
    "original_plot_id",
    "pnn_source_file",
];
const PLOT_FIELDS: [&str; 17] = [
    "plot_id",
    "plot_num",
    "year",
    "crop",
    "cultivar",
    "location_name",
    "growth_stage",
    "treatment_id",
    "block",
    "instrument",
    "software",
    "wavelength_min_nm",
    "wavelength_max_nm",
    "spectral_interval_nm",
    "fertilizer_source",
    "N_rate_kg_ha",
    "treatment_notes",
];
const ANNOTATION_FIELDS: [&str; 19] = [
    "plot_id",
    "plot_num",
    "sample_type",
    "PNN_percent",
    "year",
    "crop",
    "cultivar",
    "location_name",
    "growth_stage",
    "treatment_id",
    "block",
    "fertilizer_source",
    "N_rate_kg_ha",
    "treatment_notes",
    "instrument",
    "software",
    "wavelength_min_nm",
    "wavelength_max_nm",
    "spectral_interval_nm",
];

struct Product {
    folder: &'static str,
    suffix: &'static str,
    intervals: &'static [(usize, usize)],
    signal_type: &'static str,
}

const RETAINED: [(usize, usize); 3] = [(401, 1289), (1501, 1789), (2051, 2349)];
const PRODUCTS: [Product; 3] = [
    Product {
        folder: "wide_format",
        suffix: "spectra_PNN_metadata_wide",
        intervals: &[(350, 2500)],
        signal_type: "reflectance",
    },
    Product {
        folder: "clean_reflectance_noisy_regions_removed",
        suffix: "clean_reflectance_PNN_metadata",
        intervals: &RETAINED,
        signal_type: "reflectance",
    },
    Product {
        folder: "preprocessed_SG_SNV_FD",
        suffix: "SG_SNV_FD_PNN_metadata",
        intervals: &RETAINED,
        signal_type: "auto",
    },
];

/// Verify the pinned third Mendeley edition and project the nine deposited
/// plot-level views. Native acquisitions and separately reconstructed
/// full-precision laboratory products remain in the original archive.
pub fn project_potato_manitoba_v3(bytes: Vec<u8>) -> Result<Vec<BrowserFile>> {
    let digest = sha256_hex_bytes(&bytes);
    if digest != SHA256 {
        return Err(crate::Error::ChecksumMismatch {
            name: ARCHIVE.into(),
            expected: SHA256.into(),
            actual: digest,
        });
    }
    assemble(&bytes, None)
}

pub(super) fn project(file: &BrowserFile, sources: &[Value]) -> Result<Vec<BrowserFile>> {
    assemble(&file.bytes, Some(sources))
}

fn read_table(archive: &mut ZipArchive<Cursor<&[u8]>>, member: &str) -> Result<Table> {
    use std::io::Read;

    let mut bytes = Vec::new();
    archive
        .by_name(&format!("{ROOT}/{member}"))
        .map_err(invalid)?
        .read_to_end(&mut bytes)
        .map_err(invalid)?;
    table(&bytes, b',')
}

fn index_plots(table: &Table) -> Result<HashMap<&str, &csv::StringRecord>> {
    let mut keys = HashMap::new();
    for row in &table.rows {
        let plot = &row[0];
        let number = row[1]
            .parse::<usize>()
            .ok()
            .filter(|n| (1..=PLOTS).contains(n));
        if number.is_none_or(|n| plot != format!("2024-N{n}")) || keys.insert(plot, row).is_some() {
            return Err(invalid("Invalid or repeated Manitoba potato plot key"));
        }
    }
    if keys.len() != PLOTS {
        return Err(invalid("Incomplete Manitoba potato plot support"));
    }
    Ok(keys)
}

fn assemble(bytes: &[u8], sources: Option<&[Value]>) -> Result<Vec<BrowserFile>> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(invalid)?;
    let plot_metadata = read_table(&mut archive, "metadata/plot_metadata.csv")?;
    let pnn = read_table(&mut archive, "metadata/pnn_data_cleaned.csv")?;
    if !plot_metadata.header.iter().eq(PLOT_FIELDS) || !pnn.header.iter().eq(PNN_FIELDS) {
        return Err(invalid("Unexpected Manitoba potato plot or PNN fields"));
    }
    let plot_metadata = index_plots(&plot_metadata)?;
    let references = index_plots(&pnn)?;
    let annotate = ANNOTATION_FIELDS
        .iter()
        .map(|field| PLOT_FIELDS.iter().position(|name| name == field))
        .collect::<Vec<_>>();
    let mut m = writer();
    let mut y = writer();
    m.write_record(
        ["observation_id", "sample_id", "sample_type"]
            .into_iter()
            .chain(PLOT_FIELDS)
            .chain(["original_plot_id", "pnn_source_file"]),
    )
    .map_err(invalid)?;
    y.write_record(["observation_id", "PNN_percent"])
        .map_err(invalid)?;
    let mut tables = Vec::new();
    for (product_index, product) in PRODUCTS.iter().enumerate() {
        let wavelengths: Vec<_> = product
            .intervals
            .iter()
            .flat_map(|&(first, last)| first..=last)
            .collect();
        let labels: Vec<_> = wavelengths.iter().map(usize::to_string).collect();
        let spectral_headers: Vec<_> = labels.iter().map(|label| format!("R{label}")).collect();
        let spectral_columns: Vec<_> =
            (ANNOTATION_FIELDS.len()..ANNOTATION_FIELDS.len() + labels.len()).collect();
        for (condition_index, condition) in CONDITIONS.iter().enumerate() {
            let source_index = product_index * CONDITIONS.len() + condition_index;
            let source_id = format!("X{}", source_index + 1);
            if let Some(sources) = sources {
                let source = &sources[source_index];
                check_dimensions(source, &source_id, PLOTS, labels.len())?;
                if source["axis_unit"] != "nm"
                    || source["signal_type"] != product.signal_type
                    || source["axis_min"].as_f64() != wavelengths.first().map(|v| *v as f64)
                    || source["axis_max"].as_f64() != wavelengths.last().map(|v| *v as f64)
                {
                    return Err(invalid("Unexpected Manitoba potato source declaration"));
                }
            }
            let spectra = read_table(
                &mut archive,
                &format!(
                    "processed_data/{}/{condition}_{}.csv",
                    product.folder, product.suffix
                ),
            )?;
            if !spectra.header.iter().eq(ANNOTATION_FIELDS
                .into_iter()
                .chain(spectral_headers.iter().map(String::as_str)))
            {
                return Err(invalid(
                    "Unexpected Manitoba potato annotation or native grid",
                ));
            }
            index_plots(&spectra)?;
            let mut x = writer();
            write_axis(&mut x, &labels)?;
            for row in &spectra.rows {
                let plot = &row[0];
                // The indexed plot and reference tables both cover the same fixed
                // plot-key domain. Only the source-provided plot key does the join.
                let metadata = plot_metadata[plot];
                let pnn = references[plot];
                if &row[2] != *condition
                    || number(&row[3])? != number(&pnn[2])?
                    || annotate
                        .iter()
                        .enumerate()
                        .any(|(column, metadata_column)| {
                            metadata_column.is_some_and(|column_in_metadata| {
                                row[column] != metadata[column_in_metadata]
                            })
                        })
                {
                    return Err(invalid(
                        "Manitoba potato annotations disagree with keyed metadata",
                    ));
                }
                let observation = format!("{condition}-{plot}");
                spectrum(&mut x, &observation, row, &spectral_columns)?;
                // The same condition/plot observations have three deposited products.
                if product_index == 0 {
                    m.write_record(
                        [observation.as_str(), plot, condition]
                            .into_iter()
                            .chain(metadata.iter())
                            .chain([&pnn[3], &pnn[4]]),
                    )
                    .map_err(invalid)?;
                    y.write_record([observation.as_str(), &pnn[2]])
                        .map_err(invalid)?;
                }
            }
            tables.push(output(x, format!("{source_id}.csv"))?);
        }
    }
    tables.push(output(m, "M.csv")?);
    tables.push(output(y, "Y.csv")?);
    Ok(tables)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plot_index_is_keyed_and_requires_the_complete_plot_domain() {
        let data = (1..=PLOTS)
            .rev()
            .map(|plot| format!("2024-N{plot},{plot}\n"))
            .collect::<String>();
        let rows = format!("plot_id,plot_num\n{data}");
        let plots = table(rows.as_bytes(), b',').unwrap();
        let indexed = index_plots(&plots).unwrap();
        assert_eq!(indexed["2024-N1"].get(1), Some("1"));

        let mismatched = rows.replace("2024-N2,2\n", "2024-N2,1\n");
        assert!(index_plots(&table(mismatched.as_bytes(), b',').unwrap()).is_err());
        let duplicate = rows.replace("2024-N2,2\n", "2024-N1,1\n");
        assert!(index_plots(&table(duplicate.as_bytes(), b',').unwrap()).is_err());
    }
}
