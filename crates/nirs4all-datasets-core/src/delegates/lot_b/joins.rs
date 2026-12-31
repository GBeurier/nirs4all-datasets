// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use super::*;

pub(super) fn agroscope(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let lab = find_file(files, "01_laboratory_analyses.csv")?;
    let lab = read_table(&lab.bytes, b',', 0, false, false)?;
    let names = ["km_id", "Culture", "field", "exp_id"];
    let lab_keys = names
        .iter()
        .map(|name| lab.column(name))
        .collect::<Result<Vec<_>>>()?;
    let outputs: Vec<_> = (5..lab.headers.len()).collect();
    let targets: Vec<_> = outputs
        .iter()
        .map(|&field| lab.headers[field].as_str())
        .collect();
    ["02_spectraA_psr.csv", "03_spectraA_neo.csv"]
        .into_iter()
        .map(|name| {
            let input = find_file(files, name)?;
            let scan = read_table(&input.bytes, b',', 0, false, false)?;
            let keys = names
                .iter()
                .map(|name| scan.column(name))
                .collect::<Result<Vec<_>>>()?;
            let rows: Vec<_> = (0..scan.rows.len()).collect();
            let mut metadata = scan.columns(1..7);
            metadata.extend(join(&scan, &lab, &keys, &lab_keys, &rows, &outputs, true)?);
            let sample = scan.column("km_id")?;
            let samples = scan.rows.iter().map(|row| row[sample].clone()).collect();
            let (axis, x) = spectra(&scan, 7, scan.headers.len(), "")?;
            block(name, axis, x, metadata, Some(samples), &targets)
        })
        .collect()
}

pub(super) fn soil(files: &[BrowserFile], peyne: bool) -> Result<Vec<Block>> {
    let chemistry = find_file(files, "_carbon_data.csv")?;
    let chemistry = read_table(&chemistry.bytes, b';', 0, false, false)?;
    let chemistry_key = chemistry.column("id_sample")?;
    let chemistry_fields: Vec<_> = (0..chemistry.headers.len())
        .filter(|&i| i != chemistry_key)
        .collect();
    let mut views = Vec::new();
    for file in files
        .iter()
        .filter(|file| file.name.ends_with("_spectra.csv"))
    {
        let scan = read_table(&file.bytes, b';', 0, false, false)?;
        let meta_file = if peyne {
            find_file(files, "metadata.tab")?
        } else {
            find_file(files, &file.name.replace("_spectra.csv", "_metadata.csv"))?
        };
        let mut context = read_table(
            &meta_file.bytes,
            if peyne { b'\t' } else { b';' },
            0,
            true,
            false,
        )?;
        context.drop_column("contact");
        let context_key = context.column("id_sample")?;
        let scan_key = scan.column("id_sample")?;
        let fields: Vec<_> = (0..context.headers.len())
            .filter(|&i| i != context_key)
            .collect();
        let rows: Vec<_> = (0..scan.rows.len()).collect();
        let mut metadata = scan.columns([scan_key]);
        metadata.extend(join(
            &scan,
            &chemistry,
            &[scan_key],
            &[chemistry_key],
            &rows,
            &chemistry_fields,
            true,
        )?);
        metadata.extend(join(
            &scan,
            &context,
            &[scan_key],
            &[context_key],
            &rows,
            &fields,
            true,
        )?);
        let samples = scan.rows.iter().map(|row| row[scan_key].clone()).collect();
        let (axis, x) = spectra(&scan, 1, scan.headers.len(), "")?;
        let targets = if peyne {
            &["soc_content", "sand", "silt", "clay"][..]
        } else {
            &["soc_content", "soc_stock"][..]
        };
        let name = if peyne && !file.name.contains('/') {
            format!("Vis-NIR_Spectral_Data/{}", file.name)
        } else {
            file.name.clone()
        };
        views.push(block(name, axis, x, metadata, Some(samples), targets)?);
    }
    Ok(views)
}

pub(super) fn phenotypes(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let names = [
        "Phenotyping_GrainYield_Wheat.txt",
        "Phenotyping_HeadingDate_Wheat.txt",
        "Phenotyping_Poplar.txt",
    ];
    let [grain, date, poplar] = names.map(|name| {
        let file = find_file(files, name)?;
        phenotype_table(file, name.contains("Wheat"))
    });
    let mut grain = grain?;
    let date = date?;
    let poplar = poplar?;
    let grain_key = grain.column("Variety")?;
    let date_key = date.column("Variety")?;
    let date_fields: Vec<_> = (1..date.headers.len()).filter(|&k| k != date_key).collect();
    let rows: Vec<_> = (0..grain.rows.len()).collect();
    let calendar = join(
        &grain,
        &date,
        &[grain_key],
        &[date_key],
        &rows,
        &date_fields,
        false,
    )?;
    // The exported first index column is not a phenotype.
    for index in 1..grain.headers.len() {
        if index != grain_key {
            grain.headers[index].insert_str(0, "grain_yield_");
        }
    }
    for (name, values) in calendar {
        grain.headers.push(format!("heading_date_{name}"));
        for (row, value) in grain.rows.iter_mut().zip(values) {
            row.push(value);
        }
    }
    let mut views = Vec::new();
    for file in files.iter().filter(|f| f.name.starts_with("NIRS_NormDer")) {
        let wheat = file.name.contains("Wheat");
        let data = phenotype_table(file, wheat)?;
        let (species, reference, key) = if wheat {
            ("Wheat", &grain, grain_key)
        } else {
            ("Poplar", &poplar, 0)
        };
        let fields: Vec<_> = (1..reference.headers.len())
            .filter(|&index| index != key)
            .collect();
        let rows: Vec<_> = (0..data.rows.len()).collect();
        let mut metadata = join(&data, reference, &[0], &[key], &rows, &fields, true)?;
        metadata.push(("population".into(), vec![species.into(); data.rows.len()]));
        let targets: Vec<_> = fields
            .iter()
            .map(|&i| reference.headers[i].as_str())
            .collect();
        let samples = data
            .rows
            .iter()
            .map(|row| format!("{species}:{}", row[0]))
            .collect();
        let (axis, x) = spectra(&data, 1, data.headers.len(), "")?;
        let expected = if wheat {
            (400..2500).step_by(2).map(f64::from).collect::<Vec<_>>()
        } else {
            (4000..8002).step_by(2).map(f64::from).collect()
        };
        if axis != expected {
            return Err(invalid(
                "Original phenotype spectral grid differs from the declared acquisition",
            ));
        }
        views.push(block(
            &file.name,
            axis,
            x,
            metadata,
            Some(samples),
            &targets,
        )?);
    }
    Ok(views)
}

fn phenotype_table(file: &BrowserFile, implicit_index: bool) -> Result<Table> {
    if implicit_index {
        // The R export writes row names without a header field for them.
        read_table_stream(
            b"export_index ".as_slice().chain(file.bytes.as_slice()),
            b' ',
            false,
            false,
        )
    } else {
        read_table(&file.bytes, b' ', 0, false, false)
    }
}
