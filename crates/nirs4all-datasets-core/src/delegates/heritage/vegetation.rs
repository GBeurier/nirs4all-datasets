// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
use super::*;
use crate::delegates::unrar;
use regex::Regex;

pub(super) fn dom(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 4)?;
    let mut spectra: Option<Spectra> = None;
    let pattern = Regex::new(r"^DOM_(E|PA|PI|W)_1_100KBr_256scans_vac\.0$").map_err(invalid)?;
    for file in files {
        let mut records = nirs4all_formats::open_bytes("sample.0", &file.bytes).map_err(invalid)?;
        check(records.len() == 1, "Expected one plant residue spectrum")?;
        let record = &mut records[0];
        let history = record
            .metadata
            .get("bruker_opus_history")
            .and_then(serde_json::Value::as_array)
            .and_then(|entries| entries.first())
            .and_then(serde_json::Value::as_str)
            .and_then(|line| line.split('\t').nth(2))
            .ok_or_else(|| invalid("Missing plant residue OPUS history"))?;
        let codes = pattern
            .captures(history)
            .ok_or_else(|| invalid("Unknown residue OPUS name"))?;
        let code = &codes[1];
        let material = match code {
            "E" => "Eucalyptus",
            "PA" => "pasture",
            "PI" => "pine",
            "W" => "wheat",
            _ => return Err(invalid("Unknown plant residue")),
        };
        let signal = record
            .signals
            .remove("absorbance")
            .ok_or_else(|| invalid("Missing plant residue OPUS absorbance"))?;
        let block = spectra.get_or_insert_with(|| Spectra::new(signal.axis.values.clone()));
        check(
            signal.is_1d() && signal.axis.unit == "cm-1" && signal.axis.values == block.axis,
            "Incompatible plant residue OPUS grid",
        )?;
        let id = format!("dom_{code}");
        block.push(signal.values, vec![id.clone(), id, material.into()]);
    }
    let block = spectra.ok_or_else(|| invalid("Missing plant residue spectra"))?;
    Ok(vec![block.finish(
        "ftir",
        &["observation_id", "sample_id", "residue"],
        None,
    )?])
}

pub(super) fn brazil(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 1)?;
    check(
        digest(&files[0].bytes)
            == "e5f31f7f78aaa14c57ad618b2ce28135d81473abd1d4909d415627dbe198005e",
        "Unknown Brazil GAP species archive",
    )?;
    let members = unrar(&files[0])?;
    let parse_table = |name| {
        let member = members
            .iter()
            .find(|file| file.name == name)
            .ok_or_else(|| invalid(format!("Missing Brazil GAP species table {name}")))?;
        records(latin1(&member.bytes).as_bytes(), b',')
    };
    let table = parse_table("datasets/species-averaged-spectra/spectra-splice-correction.csv")?;
    let env = parse_table("datasets/species-environment/spp_environment.csv")?;
    let (head, rows) = csv_head(&table)?;
    let (env_head, env_rows) = csv_head(&env)?;
    check(
        rows.len() == 53 && env_rows.len() == rows.len(),
        "Unexpected Brazil GAP species count",
    )?;
    let species = csv_col(head, "Species")?;
    let family = csv_col(head, "Family")?;
    let env_species = csv_col(env_head, "Species")?;
    let env_family = csv_col(env_head, "Family")?;
    let lai = csv_col(env_head, "LAI")?;
    let species_key = |name: &str| {
        if name == "Psychotria sp." {
            "Psychotria sp".to_owned()
        } else {
            name.to_owned()
        }
    };
    let mut lookup = HashMap::new();
    for row in env_rows {
        let key = (
            species_key(csv_cell(row, env_species)?),
            csv_cell(row, env_family)?,
        );
        let value = number(csv_cell(row, lai)?)?;
        check(
            value.is_finite() && value >= 0.0 && lookup.insert(key, value).is_none(),
            "Invalid or repeated Brazil GAP canopy LAI",
        )?;
    }
    let pattern = Regex::new(r"\W+").map_err(invalid)?;
    let columns = (350..=2500)
        .map(|nm| csv_col(head, &format!("W{nm}")))
        .collect::<Result<Vec<_>>>()?;
    let mut block = Spectra::new((350..=2500).map(f64::from).collect());
    for row in rows {
        let original = csv_cell(row, species)?;
        let family = csv_cell(row, family)?;
        let species = species_key(original);
        let id = format!("gap_{}", pattern.replace_all(&species, "_"));
        let value = lookup
            .remove(&(species, family))
            .ok_or_else(|| invalid("Missing or repeated Brazil GAP species lookup key"))?;
        let signal = columns
            .iter()
            .map(|&col| number(csv_cell(row, col)?))
            .collect::<Result<_>>()?;
        block.push(
            signal,
            vec![
                id.clone(),
                original.into(),
                family.into(),
                value.to_string(),
                id,
            ],
        );
    }
    check(lookup.is_empty(), "Unused Brazil GAP species lookup key")?;
    Ok(vec![block.finish(
        "reflectance",
        &[
            "observation_id",
            "species",
            "family",
            "mean_local_lai",
            "sample_id",
        ],
        Some("mean_local_lai"),
    )?])
}

pub(super) fn knotweed(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 1)?;
    let mut archive = zip(&files[0])?;
    let mut block = None;
    let mut index = 0;
    for tissue in ["Chloroplasts", "Leaves", "Roots", "Stems"] {
        let data = member(
            &mut archive,
            &format!("{tissue} control and UVC treated normal and 2nd derivative spectra.xlsx"),
        )?;
        let table = sheet(&mut workbook(&data)?, "Sheet1")?;
        let (height, _) = dimensions(&table);
        for (col, condition) in [(0, "control"), (2, "UVC-treated")] {
            check(
                label(&table, 0, col).contains("Wavenumber (cm-1)")
                    && label(&table, 0, col + 1).ends_with(&format!("{condition} normal spectra")),
                "Unexpected knotweed ATR header",
            )?;
            let axis = column(&table, 1..height, col)?;
            let spectra = block.get_or_insert_with(|| Spectra::new(axis.clone()));
            check(
                axis.len() == 1133 && axis == spectra.axis,
                "Inconsistent knotweed ATR grids",
            )?;
            index += 1;
            spectra.push(
                column(&table, 1..height, col + 1)?,
                vec![format!("atr_{index:02}"), tissue.into(), condition.into()],
            );
        }
    }
    Ok(vec![block
        .ok_or_else(|| invalid("Missing knotweed spectra"))?
        .finish(
            "atr",
            &["observation_id", "tissue", "exposure"],
            Some("exposure"),
        )?])
}

pub(super) fn munsell(files: &[BrowserFile]) -> Result<Vec<Block>> {
    const BANDS: usize = 204;
    count(files, 2)?;
    let mut whole = zip(&files[1])?;
    let whole_pattern =
        Regex::new(r"^whole/[^/]+/results/REFLECTANCE_[^/]+\.hdr$").map_err(invalid)?;
    let whole_headers = names(&whole, |name| whole_pattern.is_match(name));
    check(
        whole_headers.len() == 13,
        "Changed Munsell chart header coverage",
    )?;
    let wavelengths = Regex::new(r"wavelength = \{([^}]+)\}").map_err(invalid)?;
    let mut baseline = None;
    for name in whole_headers {
        let raw = member(&mut whole, &name)?;
        let header = text(&raw)?;
        check(
            header.contains("bands = 204") && header.contains("sensor type = SPECIM IQ"),
            "Unknown Munsell chart sensor",
        )?;
        let axis = wavelengths
            .captures(header)
            .ok_or_else(|| invalid("Missing Munsell wavelengths"))?[1]
            .split(',')
            .map(number)
            .collect::<Result<Vec<_>>>()?;
        check(
            axis.len() == BANDS && baseline.get_or_insert_with(|| axis.clone()) == &axis,
            "Different Munsell chart axes",
        )?;
    }
    let mut block = Spectra::new(baseline.ok_or_else(|| invalid("Missing Munsell axes"))?);
    let mut labels = HashSet::new();
    let mut library = zip(&files[0])?;
    let library_pattern = Regex::new(r"^SLIs/[^/]+\.hdr$").map_err(invalid)?;
    let lightness = Regex::new(r"\bVALUE ([\d.]+)\b").map_err(invalid)?;
    for name in names(&library, |name| library_pattern.is_match(name)) {
        let raw = member(&mut library, &name)?;
        let header: HashMap<_, _> = text(&raw)?
            .lines()
            .filter_map(|line| line.split_once(" = "))
            .collect();
        for (key, value) in [
            ("samples", "204"),
            ("bands", "1"),
            ("header offset", "0"),
            ("data type", "4"),
            ("byte order", "0"),
            ("interleave", "bsq"),
        ] {
            check(
                header.get(key) == Some(&value),
                "Unexpected Munsell spectral library layout",
            )?;
        }
        let rows: usize = header
            .get("lines")
            .ok_or_else(|| invalid("Missing Munsell line count"))?
            .parse()
            .map_err(invalid)?;
        let names = header
            .get("spectra names")
            .ok_or_else(|| invalid("Missing Munsell spectral names"))?
            .trim_matches(['{', '}'])
            .split(',')
            .map(str::trim)
            .collect::<Vec<_>>();
        let base = name
            .strip_suffix(".hdr")
            .ok_or_else(|| invalid("Missing Munsell library name"))?;
        let page = base
            .strip_prefix("SLIs/")
            .ok_or_else(|| invalid("Missing Munsell page"))?;
        let bytes = member(&mut library, &format!("{base}.sli"))?;
        check(
            rows == names.len()
                && bytes.chunks_exact(BANDS * 4).len() == rows
                && bytes.len() % (BANDS * 4) == 0,
            "Changed Munsell spectral library extent",
        )?;
        for (index, (label, row)) in names
            .into_iter()
            .zip(bytes.chunks_exact(BANDS * 4))
            .enumerate()
        {
            let prefix = format!("{page} ");
            check(
                label.starts_with(&prefix) && labels.insert(label.to_owned()),
                "Unrecognized or repeated Munsell color chip",
            )?;
            let value = number(
                &lightness
                    .captures(label)
                    .ok_or_else(|| invalid("Missing Munsell nominal value"))?[1],
            )?;
            let id = format!("chip_{page}_{}", index + 1);
            let signal = row
                .chunks_exact(4)
                .map(|sample| f64::from(f32::from_le_bytes(sample.try_into().unwrap())))
                .collect();
            block.push(
                signal,
                vec![id.clone(), id, page.into(), label.into(), value.to_string()],
            );
        }
    }
    check(labels.len() == 443, "Missing Munsell color chip")?;
    Ok(vec![block.finish(
        "endmembers",
        &[
            "observation_id",
            "sample_id",
            "page",
            "chart_label",
            "munsell_value",
        ],
        Some("munsell_value"),
    )?])
}
