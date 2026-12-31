// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Project named arrays in open author files through the Formats MAT decoder.

use std::io::{Cursor, Read};
use std::path::Path;

use csv::{Writer, WriterBuilder};
use nirs4all_formats::{read_arrays, ArrayFile, ArrayValues};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::{Error, Result};

const RICE: &str = "data_in_brief_rice_amylose_transflection_nir_matio";
const HERBS: &str = "medicinal_edible_herbs_nir";
const MIXTURES: &str = "mlnir_mixtures";
const PGA: &str = "pga_batches";
const PROTEIN: &str = "protein_titration";
const WHEAT: &str = "wheat_salinity";

pub(crate) fn supports(id: &str) -> bool {
    matches!(id, RICE | HERBS | MIXTURES | PGA | PROTEIN | WHEAT)
}

fn invalid(error: impl std::fmt::Display) -> Error {
    Error::NotFetchable(format!("Original MAT projection: {error}"))
}

fn file<'a>(files: &'a [BrowserFile], name: &str) -> Result<&'a BrowserFile> {
    files
        .iter()
        .find(|f| f.name == name)
        .ok_or_else(|| invalid(format!("Missing {name}")))
}

fn decode(name: &str, bytes: &[u8]) -> Result<ArrayFile> {
    read_arrays(Path::new(name), bytes, u64::MAX).map_err(invalid)
}

fn decode_file(files: &[BrowserFile], name: &str) -> Result<ArrayFile> {
    decode(name, &file(files, name)?.bytes)
}

struct Matrix<'a> {
    rows: usize,
    width: usize,
    values: &'a [f64],
}

fn matrix<'a>(doc: &'a ArrayFile, name: &str) -> Result<Matrix<'a>> {
    let mut arrays = doc.arrays.iter().filter(|array| array.name == name);
    let array = arrays
        .next()
        .ok_or_else(|| invalid(format!("Missing MAT array {name}")))?;
    if arrays.next().is_some() {
        return Err(invalid(format!("Duplicate MAT array {name}")));
    }
    let [rows, width] = array.shape.as_slice() else {
        return Err(invalid(format!("{name} must be a matrix")));
    };
    let ArrayValues::Numbers(data) = array.values.as_ref().map_err(invalid)? else {
        return Err(invalid(format!("{name} must contain numbers")));
    };
    if *rows == 0 || *width == 0 || rows.checked_mul(*width) != Some(data.values.len()) {
        return Err(invalid(format!("Invalid shape of {name}")));
    }
    Ok(Matrix {
        rows: *rows,
        width: *width,
        values: &data.values,
    })
}

impl<'a> Matrix<'a> {
    fn row(&self, index: usize) -> &'a [f64] {
        &self.values[index * self.width..(index + 1) * self.width]
    }

    fn column(&self, index: usize) -> impl Iterator<Item = f64> + '_ {
        self.values
            .chunks_exact(self.width)
            .map(move |row| row[index])
    }

    fn vector(self, name: &str) -> Result<&'a [f64]> {
        if self.rows == 1 || self.width == 1 {
            Ok(self.values)
        } else {
            Err(invalid(format!("{name} must be a vector")))
        }
    }
}

fn writer() -> Writer<Vec<u8>> {
    WriterBuilder::new().delimiter(b';').from_writer(Vec::new())
}

fn scalar(value: f64) -> String {
    if value.is_nan() {
        String::new()
    } else {
        value.to_string()
    }
}

struct Projection {
    files: Vec<BrowserFile>,
    metadata: Writer<Vec<u8>>,
    targets: Option<Writer<Vec<u8>>>,
}

impl Projection {
    fn new(metadata: &[&str], targets: &[&str]) -> Result<Self> {
        let mut m = writer();
        m.write_record(
            ["observation_id", "sample_id"]
                .into_iter()
                .chain(metadata.iter().copied()),
        )
        .map_err(invalid)?;
        let y = if targets.is_empty() {
            None
        } else {
            let mut y = writer();
            y.write_record(std::iter::once("observation_id").chain(targets.iter().copied()))
                .map_err(invalid)?;
            Some(y)
        };
        Ok(Self {
            files: Vec::new(),
            metadata: m,
            targets: y,
        })
    }

    fn annotate(
        &mut self,
        id: &str,
        sample: &str,
        metadata: &[&str],
        targets: &[&str],
    ) -> Result<()> {
        self.metadata
            .write_record([id, sample].into_iter().chain(metadata.iter().copied()))
            .map_err(invalid)?;
        if let Some(y) = &mut self.targets {
            y.write_record(std::iter::once(id).chain(targets.iter().copied()))
                .map_err(invalid)?;
        }
        Ok(())
    }

    fn collect(&mut self, name: &str, table: Writer<Vec<u8>>) -> Result<()> {
        self.files.push(output(name, table)?);
        Ok(())
    }

    fn finish(mut self) -> Result<Vec<BrowserFile>> {
        self.files.push(output("M.csv", self.metadata)?);
        if let Some(y) = self.targets {
            self.files.push(output("Y.csv", y)?);
        }
        Ok(self.files)
    }
}

fn output(name: &str, table: Writer<Vec<u8>>) -> Result<BrowserFile> {
    Ok(BrowserFile {
        name: name.into(),
        bytes: table.into_inner().map_err(invalid)?,
    })
}

fn spectra(axis: impl IntoIterator<Item = f64>) -> Result<Writer<Vec<u8>>> {
    let mut x = writer();
    x.write_record(
        std::iter::once("observation_id".to_owned()).chain(axis.into_iter().map(scalar)),
    )
    .map_err(invalid)?;
    Ok(x)
}

fn scan(x: &mut Writer<Vec<u8>>, id: &str, values: impl IntoIterator<Item = f64>) -> Result<()> {
    x.write_field(id).map_err(invalid)?;
    x.write_record(values.into_iter().map(scalar))
        .map_err(invalid)
}

fn rice(files: &[BrowserFile]) -> Result<Vec<BrowserFile>> {
    let archive = file(files, "rice_mmc3.zip")?;
    let mut zip = zip::ZipArchive::new(Cursor::new(&archive.bytes)).map_err(invalid)?;
    let mut member = zip.by_name("mmc3.mat").map_err(invalid)?;
    // The catalog's raw inventory identifies this archive member and its size.
    const MAT_SIZE: u64 = 5_459_849;
    if member.size() != MAT_SIZE {
        return Err(invalid("Unexpected size for the Rice archive member"));
    }
    let mut mat = Vec::with_capacity(MAT_SIZE as usize);
    member.read_to_end(&mut mat)?;
    let doc = read_arrays(Path::new("mmc3.mat"), &mat, 128 << 20).map_err(invalid)?;
    let axis = matrix(&doc, "xaxis")?.vector("xaxis")?;
    if axis.len() != 1_154 {
        return Err(invalid("Unexpected wavelength width for the Rice dataset"));
    }
    let mut out = Projection::new(
        &["source_split", "source_split_index", "split_original"],
        &["amylose_percent"],
    )?;
    let mut x = spectra(axis.iter().copied())?;
    let mut rows = 0;
    for (xname, yname, split) in [("Xcal", "ycal", "calibration"), ("Xtest", "ytest", "test")] {
        let data = matrix(&doc, xname)?;
        let targets = matrix(&doc, yname)?.vector(yname)?;
        if data.width != axis.len() || targets.len() != data.rows {
            return Err(invalid("Rice spectra and assay dimensions differ"));
        }
        rows += data.rows;
        for (row, &target) in targets.iter().enumerate() {
            let index = row + 1;
            let id = format!("rice_amylose_{split}_{index:03}");
            scan(&mut x, &id, data.row(row).iter().copied())?;
            out.annotate(
                &id,
                &id,
                &[split, &index.to_string(), split],
                &[&scalar(target)],
            )?;
        }
    }
    if rows != 313 {
        return Err(invalid("Unexpected observation count for the Rice dataset"));
    }
    out.collect("X.csv", x)?;
    out.finish()
}

fn herbs(files: &[BrowserFile]) -> Result<Vec<BrowserFile>> {
    let doc = decode_file(files, "MFH_NIR_48.mat")?;
    let mut out = Projection::new(&["native_group"], &["class_code"])?;
    let mut x = spectra((1..=240).map(f64::from))?;
    for group in ["train", "val", "test"] {
        let data = matrix(&doc, &format!("{group}_x"))?;
        let codes = matrix(&doc, &format!("{group}_y"))?.vector("class labels")?;
        let mut ordered = codes.to_vec();
        ordered.sort_by(f64::total_cmp);
        if (data.rows, data.width) != (48, 240) || ordered.into_iter().ne((0..48).map(f64::from)) {
            return Err(invalid("Unexpected herb spectra or class labels"));
        }
        for (row, &code) in codes.iter().enumerate() {
            let id = format!("{group}_{}", row + 1);
            scan(&mut x, &id, data.row(row).iter().copied())?;
            out.annotate(&id, "", &[group], &[&scalar(code)])?;
        }
    }
    out.collect("X.csv", x)?;
    out.finish()
}

fn pga(files: &[BrowserFile]) -> Result<Vec<BrowserFile>> {
    let mut out = Projection::new(&["batch"], &["nominal_pga"])?;
    for (name, axis_name, dest) in [
        ("targetdata", "lamada", "X1.csv"),
        ("sourcedata", "wavenumber", "X2.csv"),
    ] {
        let doc = decode_file(files, &format!("{name}.mat"))?;
        let data = matrix(&doc, name)?;
        let axis = matrix(&doc, axis_name)?.vector(axis_name)?;
        let targets = matrix(&doc, "label")?.vector("label")?;
        let allowed = [50.0, 37.5, 25.0, 18.75, 12.5];
        if data.width != axis.len()
            || data.rows != targets.len()
            || !targets.iter().all(|v| allowed.contains(v))
            || !allowed.iter().all(|v| targets.contains(v))
        {
            return Err(invalid(
                "PGA axes or nominal concentrations are inconsistent",
            ));
        }
        let mut x = spectra(axis.iter().copied())?;
        for (row, &target) in targets.iter().enumerate() {
            let id = format!("{name}_{}", row + 1);
            let sample = format!("{name}_{target}");
            scan(&mut x, &id, data.row(row).iter().copied())?;
            out.annotate(&id, &sample, &[name], &[&scalar(target)])?;
        }
        out.collect(dest, x)?;
    }
    out.finish()
}

fn mixtures(files: &[BrowserFile]) -> Result<Vec<BrowserFile>> {
    const ARRAYS: [(&str, &str); 5] = [
        (
            "matrixXNirSpectrumData",
            "MLNIR_matrixX_NirSpectrumData.csv",
        ),
        (
            "matrixXNirSpectrumDataAxis",
            "MLNIR_matrixX_NirSpectrumDataAxis.csv",
        ),
        (
            "matrixXNirSpectrumDerivative",
            "MLNIR_matrixX_NirSpectrumDerivative.csv",
        ),
        (
            "matrixXNirSpectrumDerivativeAxis",
            "MLNIR_matrixX_NirSpectrumDerivativeAxis.csv",
        ),
        (
            "matrixYNirPropertyDensityNormalized",
            "MLNIR_matrixY_NirPropertyDensityNormalized.csv",
        ),
    ];
    let doc = decode_file(
        files,
        "MLNIRdata_matrixXY_NirSpectrum_DensityNormalized.mat",
    )?;
    for (name, other) in ARRAYS {
        let data = matrix(&doc, name)?;
        let rows = read_delimited_records(&file(files, other)?.bytes, ',', false, None)
            .map_err(invalid)?;
        if rows.len() != data.rows
            || rows.iter().any(|row| row.len() != data.width)
            || rows
                .iter()
                .flatten()
                .zip(data.values)
                .any(|(token, &expected)| {
                    !token.trim().parse::<f64>().is_ok_and(|value| {
                        (value - expected).abs() <= 2e-14 + 2e-14 * expected.abs()
                    })
                })
        {
            return Err(invalid(format!("MAT and CSV values differ for {name}")));
        }
    }
    let targets = matrix(&doc, ARRAYS[4].0)?.vector(ARRAYS[4].0)?;
    let mut out = Projection::new(&[], &["normalized_density"])?;
    for (row, &target) in targets.iter().enumerate() {
        let id = format!("mixture_{}", row + 1);
        out.annotate(&id, &id, &[], &[&scalar(target)])?;
    }
    for (index, dest) in [(0, "X1.csv"), (2, "X2.csv")] {
        let data = matrix(&doc, ARRAYS[index].0)?;
        let axis = matrix(&doc, ARRAYS[index + 1].0)?.vector(ARRAYS[index + 1].0)?;
        if data.rows != axis.len() || data.width != targets.len() {
            return Err(invalid("Mixture axes and density count are inconsistent"));
        }
        let mut x = spectra(axis.iter().copied())?;
        for row in 0..data.width {
            let id = format!("mixture_{}", row + 1);
            scan(&mut x, &id, data.column(row))?;
        }
        out.collect(dest, x)?;
    }
    out.finish()
}

fn protein(files: &[BrowserFile]) -> Result<Vec<BrowserFile>> {
    let mut out = Projection::new(&["source_column"], &[])?;
    for (name, filename, variable, dest) in [
        (
            "protein",
            "prtntitrationnewwvcorr.mat",
            "prtntitrationnewwvcorr",
            "X1.csv",
        ),
        (
            "surfactant",
            "siurftitrationnewwvcorr.mat",
            "surftitrationnewwvcorr",
            "X2.csv",
        ),
    ] {
        let doc = decode_file(files, filename)?;
        let data = matrix(&doc, variable)?;
        let mut x = spectra(data.column(0))?;
        for column in 1..data.width {
            let index = column + 1;
            let id = format!("{name}_c{index}");
            scan(&mut x, &id, data.column(column))?;
            out.annotate(&id, name, &[&index.to_string()], &[])?;
        }
        out.collect(dest, x)?;
    }
    out.finish()
}

fn wheat(files: &[BrowserFile]) -> Result<Vec<BrowserFile>> {
    let doc = decode_file(files, "Data.mat")?;
    let axis = matrix(&doc, "Calx")?.vector("Calx")?;
    let mut out = Projection::new(&["matrix"], &["genotype", "treatment"])?;
    let mut x = spectra(axis.iter().copied())?;
    for (name, genotype, treatment) in [
        ("COM", "COM", "control"),
        ("COM_125mM", "COM", "125mM"),
        ("ML1_125mM", "ML1", "125mM"),
        ("ML2_125mM", "ML2", "125mM"),
    ] {
        let data = matrix(&doc, name)?;
        if data.width != axis.len() {
            return Err(invalid("Wheat wavelength width differs from the spectra"));
        }
        for row in 0..data.rows {
            let id = format!("{name}_{}", row + 1);
            scan(&mut x, &id, data.row(row).iter().copied())?;
            out.annotate(&id, name, &[name], &[genotype, treatment])?;
        }
    }
    out.collect("X.csv", x)?;
    out.finish()
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    if descriptor["tier"] != "public" || descriptor["id"] != id {
        return Err(invalid("Expected the declared public dataset"));
    }
    match id {
        RICE => rice(files),
        HERBS => herbs(files),
        MIXTURES => mixtures(files),
        PGA => pga(files),
        PROTEIN => protein(files),
        WHEAT => wheat(files),
        _ => Err(Error::UnknownDataset(id.into())),
    }
}
