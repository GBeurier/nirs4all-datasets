// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Project pinned measurements and source-declared mixture labels.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Cursor;

use nirs4all_formats::{decode_xlsx_cells, open_bytes, XlsxCellValue, XlsxDecodeLimits};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use nirs4all_io_core::spec::enums::Cardinality;
use regex::Regex;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::measured_series::{archive, member, members};
use crate::measured_simple::{
    fields, file, invalid, join_reference, number, require, sheet, strings, table, Projection,
};
use crate::Result;

type Row = Vec<String>;
type SpectralRow = (String, Row, Row);

pub(crate) fn supports(id: &str) -> bool {
    matches!(
        id,
        "charcoal_furnace"
            | "bosentan_mill"
            | "straw_atr"
            | "pill_atr"
            | "weathered_wpc"
            | "coffee_husk"
            | "textile_ma"
            | "rap_binders"
            | "polymer_pellets_atr"
            | "pvdf_phases_ftir"
            | "beta_glucan_extracts_atr"
            | "evoo_ageing_raman"
            | "milk_water_levels_nir"
    )
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    match id {
        "charcoal_furnace" => charcoal(files, descriptor),
        "bosentan_mill" => bosentan(files, descriptor),
        "straw_atr" | "pill_atr" => manap(id, files, descriptor),
        "weathered_wpc" => weather(files, descriptor),
        "coffee_husk" => husk(files, descriptor),
        "textile_ma" => textile(files, descriptor),
        "rap_binders" => binders(files, descriptor),
        "polymer_pellets_atr" | "pvdf_phases_ftir" => vertical(id, files, descriptor),
        "beta_glucan_extracts_atr" => glucan(files, descriptor),
        "evoo_ageing_raman" => olive(files, descriptor),
        "milk_water_levels_nir" => milk(files, descriptor),
        _ => Err(invalid(format!("Missing mixture recipe for {id}"))),
    }
}

fn column(rows: &[Row], index: usize) -> Row {
    rows.iter().map(|row| row[index].clone()).collect()
}

fn export(
    projection: &mut Projection,
    descriptor: &Value,
    source: &str,
    axis: &[String],
    rows: Vec<SpectralRow>,
) -> Result<()> {
    projection.add(descriptor, source, axis, "", rows, Ok)
}

fn single(
    descriptor: &Value,
    source: &str,
    axis: &[String],
    metadata: &[&str],
    rows: Vec<SpectralRow>,
) -> Result<Vec<BrowserFile>> {
    let mut projection = Projection::new(descriptor, strings(metadata))?;
    export(&mut projection, descriptor, source, axis, rows)?;
    projection.finish()
}

fn delimited(bytes: &[u8], delimiter: char) -> Result<Vec<Row>> {
    read_delimited_records(bytes, delimiter, true, None).map_err(invalid)
}

fn finite_bits(row: &[String]) -> Result<Vec<u64>> {
    row.iter().map(|v| number(v).map(f64::to_bits)).collect()
}

fn charcoal(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let file = file(files, "Purghagoolah_FTIR_reference_spectra.txt")?;
    let data = delimited(&file.bytes, '\t')?;
    let (header, data) = data
        .split_first()
        .ok_or_else(|| invalid("Missing charcoal header"))?;
    require(
        header.len() > 4
            && header[..4].iter().map(String::as_str).eq([
                "Event",
                "Sample label",
                "Temperature [deg C]",
                "Species",
            ])
            && data.iter().all(|row| row.len() == header.len()),
        "Unexpected charcoal columns",
    )?;
    let axis = header[4..]
        .iter()
        .map(|label| {
            let token = label
                .strip_suffix(" [1/cm]")
                .ok_or_else(|| invalid("Missing charcoal wavenumber unit"))?;
            token.parse::<u32>().map_err(invalid)
        })
        .collect::<Result<Vec<_>>>()?;
    require(
        axis.windows(2).all(|pair| pair[0] <= pair[1]),
        "Unexpected charcoal axis order",
    )?;
    let mut projection = Projection::new(descriptor, strings(&["sample_id", "event", "taxon"]))?;
    for (name, repeated) in [("first", false), ("second", true)] {
        let columns = (0..axis.len())
            .filter(|&i| (i > 0 && axis[i] == axis[i - 1]) == repeated)
            .collect::<Vec<_>>();
        let bands = columns
            .iter()
            .map(|&i| axis[i].to_string())
            .collect::<Vec<_>>();
        let rows = data
            .iter()
            .map(|row| {
                let temperature = number(&row[2])?;
                require(
                    [200., 300., 400., 500., 600., 700.].contains(&temperature),
                    "Unknown charcoal treatment temperature",
                )?;
                let values = columns.iter().map(|&i| row[4 + i].clone()).collect();
                let fields = vec![
                    format!("{}|{temperature}", row[3]),
                    row[0].clone(),
                    row[3].clone(),
                    temperature.to_string(),
                ];
                Ok((row[1].clone(), values, fields))
            })
            .collect::<Result<_>>()?;
        export(&mut projection, descriptor, name, &bands, rows)?;
    }
    projection.finish()
}

fn bosentan(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let file = file(files, "ATR_IR_Bosentan_copovidone_ball_milled.txt")?;
    let text = std::str::from_utf8(&file.bytes).map_err(invalid)?;
    let mut lines = text.lines();
    lines.next();
    require(
        lines.next().is_some_and(|s| s.trim() == "cm-1"),
        "Missing original bosentan wavenumber unit",
    )?;
    let labels: Vec<_> = lines
        .next()
        .unwrap_or_default()
        .split_whitespace()
        .collect();
    require(labels.len() == 4, "Missing original bosentan labels")?;
    let data: Vec<Row> = lines
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split_whitespace().map(str::to_owned).collect())
        .collect();
    require(
        data.iter().all(|row| row.len() == 5),
        "Unexpected bosentan matrix width",
    )?;
    let rows = labels
        .iter()
        .enumerate()
        .map(|(i, label)| {
            let id = format!("column_{}", i + 2);
            (id.clone(), column(&data, i + 1), vec![id, (*label).into()])
        })
        .collect();
    single(
        descriptor,
        "atr",
        &column(&data, 0),
        &["sample_id", "label_hint"],
        rows,
    )
}

fn manap(id: &str, files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let layouts: &[(&str, &str, &str)] = if id == "straw_atr" {
        &[("plastic straw.dx", "straw", "straw")]
    } else {
        &[
            ("MRM_pink pill IR spectrum 1.dx", "pill_1", "pill"),
            ("MRM_pink pill IR spectrum 2.dx", "pill_2", "pill"),
            ("MRM_pink pill IR spectrum 3.dx", "pill_3", "pill"),
            ("Caffeine anhydrous.dx", "caffeine", "caffeine"),
        ]
    };
    let mut projection = Projection::new(descriptor, strings(&["sample_id"]))?;
    for &(filename, name, sample) in layouts {
        let original = file(files, filename)?;
        let mut records = open_bytes(&original.name, &original.bytes).map_err(invalid)?;
        require(records.len() == 1, "Expected one original JCAMP spectrum")?;
        let signal = records
            .remove(0)
            .signals
            .remove("signal")
            .ok_or_else(|| invalid("Missing JCAMP signal"))?;
        require(
            signal.axis.unit == "cm-1" && signal.dims == ["x"],
            "Unexpected JCAMP spectral axis",
        )?;
        let axis = signal
            .axis
            .values
            .iter()
            .map(f64::to_string)
            .collect::<Row>();
        export(
            &mut projection,
            descriptor,
            name,
            &axis,
            vec![(
                name.into(),
                signal.values.iter().map(f64::to_string).collect(),
                vec![sample.into()],
            )],
        )?;
    }
    projection.finish()
}

fn textile(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let grid = sheet(file(files, "FTIR.xlsx")?, Some("Sheet1"), None)?;
    require(
        grid.len() > 2 && grid[0].len() >= 10,
        "Missing original textile columns",
    )?;
    let mut projection = Projection::new(descriptor, strings(&["sample_id"]))?;
    for col in (0..10).step_by(2) {
        let data: Vec<_> = grid[2..grid.len().min(7003)]
            .iter()
            .filter(|row| !row[col].is_empty())
            .collect();
        let axis = data.iter().map(|row| row[col].clone()).collect::<Row>();
        let spectrum = data.iter().map(|row| row[col + 1].clone()).collect();
        let key = &grid[0][col];
        export(
            &mut projection,
            descriptor,
            &format!("pair_{}", col / 2 + 1),
            &axis,
            vec![(key.clone(), spectrum, vec![key.clone()])],
        )?;
    }
    projection.finish()
}

fn husk(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut projection = Projection::new(descriptor, strings(&["sample_id"]))?;
    for (archive_name, name) in [
        ("FTIR spectroscopy of coffee husks.rar", "husk"),
        ("FTIR spectroscopy of lignin microparticles.rar", "lignin"),
    ] {
        let input = file(files, archive_name)?;
        let mut rar = rar_reader::Archive::new(Cursor::new(&input.bytes)).map_err(invalid)?;
        let selected = rar
            .entries()
            .iter()
            .enumerate()
            .filter(|(_, entry)| entry.is_file())
            .map(|(index, entry)| Ok((index, entry.sanitized_path().map_err(invalid)?)))
            .collect::<Result<Vec<_>>>()?;
        let found: Vec<_> = selected
            .iter()
            .filter(|(_, path)| path.ends_with("/Data.xlsx") || path == "Data.xlsx")
            .collect();
        let [(index, path)] = found.as_slice() else {
            return Err(invalid("Missing original coffee FTIR workbook"));
        };
        let book = BrowserFile {
            name: path.clone(),
            bytes: rar.extract_to_vec(*index).map_err(invalid)?,
        };
        let grid = sheet(&book, Some("Sheet1"), None)?;
        let (header, data) = table(&grid)?;
        let columns = fields(header, &["Wavenumber (cm-1)", "Transmittance (%)"])?;
        export(
            &mut projection,
            descriptor,
            name,
            &column(data, columns[0]),
            vec![(name.into(), column(data, columns[1]), vec![name.into()])],
        )?;
    }
    projection.finish()
}

fn vertical(id: &str, files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let pvdf = id == "pvdf_phases_ftir";
    let mut axis = Row::new();
    let mut rows = Vec::new();
    for file in files {
        let label = if pvdf {
            file.name
                .strip_prefix("1micron_")
                .and_then(|name| name.strip_suffix("-PVDF_FTIR_at_160C.xlsx"))
                .filter(|name| matches!(*name, "amorphous" | "alpha" | "beta" | "gamma"))
                .ok_or_else(|| invalid("Unknown original PVDF phase"))?
        } else {
            match file.name.as_str() {
                "PA12.txt" => "PA12",
                "PA6.txt" => "PA6",
                "PMMA1.txt" => "PMMA",
                "HDPE2.txt" => "HDPE",
                "LDPE2.txt" => "LDPE",
                "PU.txt" => "PU",
                "SBS2.txt" => "SBS",
                "PLA WHITE3.txt" => "PLA",
                "OSMOR3.txt" => "",
                _ => return Err(invalid("Unknown original pellet label")),
            }
        };
        let (grid, spectrum) = if pvdf {
            let book = sheet(file, None, None)?;
            let (header, data) = table(&book)?;
            require(
                header
                    .iter()
                    .map(String::as_str)
                    .eq(["Wavenumber (cm-1)", "Absorbance"]),
                "Unexpected PVDF workbook headers",
            )?;
            (column(data, 0), column(data, 1))
        } else {
            pellet(file)?
        };
        if axis.is_empty() {
            axis = grid;
        } else {
            require(
                finite_bits(&axis)? == finite_bits(&grid)?,
                "Original library spectra use different axes",
            )?;
        }
        rows.push((
            file.name.clone(),
            spectrum,
            vec![file.name.clone(), label.into()],
        ));
    }
    single(descriptor, "Infrared", &axis, &["specimen_file"], rows)
}

fn pellet(file: &BrowserFile) -> Result<(Row, Row)> {
    let text = std::str::from_utf8(&file.bytes)
        .map_err(invalid)?
        .trim_start_matches('\u{feff}');
    let data = if text.starts_with("##") {
        require(
            text.contains("##YUNITS=%T") && text.contains("##XUNITS=1/CM"),
            "Unexpected pellet units",
        )?;
        text.lines()
            .skip(4)
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.split_whitespace().map(str::to_owned).collect())
            .collect::<Vec<Row>>()
    } else {
        let body = text
            .split_once('\n')
            .ok_or_else(|| invalid("Missing pellet table"))?
            .1;
        let mut data = delimited(body.as_bytes(), ',')?;
        require(
            data.first().is_some_and(|head| {
                head.iter()
                    .map(String::as_str)
                    .eq(["INFRARED SPECTRUM 1/CM", "T%"])
            }),
            "Unexpected pellet table heading",
        )?;
        data.remove(0);
        data
    };
    require(
        !data.is_empty() && data.iter().all(|row| row.len() == 2),
        "Expected original pellet XY pairs",
    )?;
    Ok((column(&data, 0), column(&data, 1)))
}

fn olive(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let original = file(files, "Journal Data.zip")?;
    let mut zip = archive(&original.bytes)?;
    let selection = members(&mut zip, |name| name.ends_with(".csv"))?;
    require(
        selection.len() == 32,
        "Unexpected olive acquisition inventory",
    )?;
    let re = Regex::new(
        r"^Journal Data/Oil_([A-E])/([A-E])-(\d+)d (2022 December 0[56] \d\d_\d\d_\d\d)\.csv$",
    )
    .map_err(invalid)?;
    let mut axis = Row::new();
    let mut controls = Vec::new();
    let mut schedule = HashSet::new();
    let mut rows = Vec::new();
    for (name, index) in selection {
        let grid = delimited(&member(&mut zip, index)?, ',')?;
        let (head, data) = table(&grid)?;
        require(
            head.iter()
                .map(String::as_str)
                .eq(["Wavelength", "Intensity"])
                && data.len() == 1024,
            "Unexpected olive instrument export",
        )?;
        let native = column(data, 0);
        if let Some(labels) = re.captures(&name) {
            let oil = &labels[1];
            let day = &labels[3];
            require(
                oil == &labels[2]
                    && ["0", "4", "9", "18", "27", "53"].contains(&day)
                    && schedule.insert(format!("{oil}-{day}d")),
                "Unexpected olive ageing row",
            )?;
            if axis.is_empty() {
                axis = native;
            } else {
                require(
                    finite_bits(&axis)? == finite_bits(&native)?,
                    "Olive wavelength grids differ",
                )?;
            }
            let id = format!("{oil}-{day}d");
            rows.push((
                id.clone(),
                column(data, 1),
                vec![id.clone(), oil.into(), labels[4].into(), id, day.into()],
            ));
        } else {
            require(
                matches!(
                    name.as_str(),
                    "Journal Data/Sensor Signal 2022 November 29 09_53_24.csv"
                        | "Journal Data/TransmittanceData_CWL525_Grating1200_Slit25_Frames15.csv"
                ),
                "Unexpected olive control spectrum",
            )?;
            controls.push(native);
        }
    }
    require(
        controls.len() == 2 && schedule.len() == 30,
        "Incomplete olive ageing schedule",
    )?;
    for control in controls {
        for (a, b) in axis.iter().zip(control) {
            require(
                (number(a)? - number(&b)?).abs() <= 5.1e-8,
                "Olive control wavelength differs",
            )?;
        }
    }
    single(
        descriptor,
        "Olive oil Raman",
        &axis,
        &["sample_id", "oil_code", "file_timestamp", "reading"],
        rows,
    )
}

fn glucan(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut zip = archive(&file(files, "4fp4rnds5f-v1.zip")?.bytes)?;
    let selection = members(&mut zip, |name| name == "FTIR_data_alex_k_030721.xlsm")?;
    let index = selection
        .values()
        .next()
        .ok_or_else(|| invalid("Missing glucan workbook"))?;
    let workbook = BrowserFile {
        name: "FTIR_data_alex_k_030721.xlsm".into(),
        bytes: member(&mut zip, *index)?,
    };
    let mut book = decode_xlsx_cells(
        &workbook.bytes,
        &workbook.name,
        XlsxDecodeLimits::unlimited(),
    )
    .map_err(invalid)?;
    let transpose = worksheet(&mut book, "Transpose")?;
    let original = worksheet(&mut book, "FTIR_excel_data")?;
    let normalized = worksheet(&mut book, "Normalised_data")?;
    require(
        transpose.len() >= 54
            && transpose[2].len() >= 3580
            && transpose[2][2] == "Frequency"
            && original.len() >= 3577
            && original[0].len() >= 52
            && normalized[0].len() >= 52,
        "Unexpected glucan workbook layout",
    )?;
    let axis = &transpose[2][3..3580];
    require(
        finite_bits(axis)? == finite_bits(&column(&original[..3577], 0))?,
        "Glucan primary and transposed axes differ",
    )?;
    let pattern = Regex::new(r"^(.+) scan ([123])\.(\d+)$").map_err(invalid)?;
    let mut rows = Vec::new();
    let mut groups = HashMap::<_, HashSet<String>>::new();
    let mut cereals = 0;
    for (index, row) in transpose[3..54].iter().enumerate() {
        let key = &row[2];
        require(
            key == &normalized[0][index + 1]
                && finite_bits(&row[3..3580])?
                    == finite_bits(&column(&original[..3577], index + 1))?,
            "Glucan label or primary spectra disagree",
        )?;
        let labels = pattern
            .captures(key)
            .ok_or_else(|| invalid("Unexpected original glucan label"))?;
        let extract = &labels[1];
        let group = if extract == "Amanita caesara" {
            "Amanita caesarea"
        } else {
            extract
        };
        groups
            .entry(group.to_owned())
            .or_default()
            .insert(labels[2].into());
        let cereal = [" wheat", " oat", " barley"]
            .iter()
            .any(|suffix| extract.ends_with(suffix));
        cereals += usize::from(cereal);
        rows.push((
            key.clone(),
            row[3..3580].to_vec(),
            vec![
                key.clone(),
                extract.into(),
                labels[2].into(),
                labels[3].into(),
                group.into(),
                if cereal { "hot water" } else { "alkaline" }.into(),
                if cereal { "cereal" } else { "mushroom" }.into(),
            ],
        ));
    }
    require(
        cereals == 27 && groups.values().all(|scans| scans.len() == 3),
        "Unexpected glucan triplicates",
    )?;
    single(
        descriptor,
        "Glucan extracts",
        axis,
        &[
            "native_label",
            "extract_label",
            "scan",
            "suffix",
            "extract_group",
            "extraction",
        ],
        rows,
    )
}

fn worksheet(book: &mut nirs4all_formats::DecodedWorkbook, name: &str) -> Result<Vec<Row>> {
    let idx = book
        .sheets
        .iter()
        .position(|sheet| sheet.name == name)
        .ok_or_else(|| invalid(format!("Missing worksheet {name}")))?;
    let mut sheet = book.sheets.remove(idx);
    // Exclude the derived formula regions outside the referenced glucan cells.
    let (height, width) = match name {
        "Transpose" => (54, 3580),
        "FTIR_excel_data" => (3577, 52),
        "Normalised_data" => (1, 52),
        _ => return Err(invalid("Unexpected glucan sheet")),
    };
    sheet
        .cells
        .retain(|c| c.position.0 < height && c.position.1 < width);
    sheet_rows(sheet)
}

fn sheet_rows(sheet: nirs4all_formats::DecodedSheet) -> Result<Vec<Row>> {
    let extent = sheet
        .used_extent
        .ok_or_else(|| invalid("Missing worksheet data"))?;
    let mut rows = vec![vec![String::new(); extent.width as usize]; extent.height as usize];
    for cell in sheet.cells {
        let value = match cell.value {
            XlsxCellValue::Empty => continue,
            XlsxCellValue::Text(v)
            | XlsxCellValue::IntegerLexeme { token: v }
            | XlsxCellValue::Float64 { token: v, .. } => v,
            _ => return Err(invalid("Unexpected mixture worksheet cell type")),
        };
        let (r, c) = cell.position;
        rows[r as usize][c as usize] = value;
    }
    Ok(rows)
}

fn milk(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let data = sheet(file(files, "NONE.xlsx")?, None, Some((160, 902)))?;
    let discriminant = sheet(
        file(files, "Qualitative Discriminant.xlsx")?,
        None,
        Some((187, 902)),
    )?;
    let mut refr = HashMap::new();
    for row in discriminant {
        let code = number(&row[901])?;
        require(
            matches!(code, 0.0 | 1.0) && refr.insert(finite_bits(&row[..901])?, code).is_none(),
            "Ambiguous milk discriminant reference",
        )?;
    }
    let mut seen = HashSet::new();
    let mut counts = HashMap::<u64, usize>::new();
    let mut codes = [0, 0];
    let mut rows = Vec::new();
    for (index, row) in data.into_iter().enumerate() {
        let level = number(&row[901])?;
        require(
            [86.9, 87.9, 88.9, 89.9, 90.9, 91.9, 92.9, 93.9].contains(&level),
            "Unknown published milk water level",
        )?;
        *counts.entry(level.to_bits()).or_default() += 1;
        let bits = finite_bits(&row[..901])?;
        require(
            seen.insert(bits.clone()),
            "Ambiguous original milk spectrum",
        )?;
        let status = usize::from(level != 86.9);
        let label = match refr.get(&bits) {
            Some(code) => {
                require(
                    *code == status as f64,
                    "Milk water level disagrees with source class",
                )?;
                codes[status] += 1;
                code.to_string()
            }
            None => {
                require(
                    matches!(index, 18 | 19),
                    "Unexpected unmatched milk spectrum",
                )?;
                String::new()
            }
        };
        rows.push((
            format!("row_{}", index + 1),
            row[..901].to_vec(),
            vec![
                label,
                level.to_string(),
                if status == 0 {
                    "control"
                } else {
                    "water added"
                }
                .into(),
            ],
        ));
    }
    require(
        counts.len() == 8 && counts.values().all(|count| *count == 20) && codes == [18, 140],
        "Unexpected milk reference coverage",
    )?;
    let axis = (1..=901).map(|point| point.to_string()).collect::<Row>();
    single(
        descriptor,
        "Unprocessed",
        &axis,
        &["discriminant_code"],
        rows,
    )
}

fn weather(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let file = file(files, "ATR_FTIR.xlsx")?;
    let workbook = decode_xlsx_cells(&file.bytes, &file.name, XlsxDecodeLimits::unlimited())
        .map_err(invalid)?;
    let mut groups = Vec::<(Row, Vec<u64>, Vec<SpectralRow>)>::new();
    let mut seen = HashSet::new();
    for sheet in workbook.sheets {
        let name = sheet.name.clone();
        let fields = name.split_whitespace().collect::<Vec<_>>();
        let [material, years, _] = fields.as_slice() else {
            return Err(invalid("Unexpected weathering worksheet name"));
        };
        let grid = sheet_rows(sheet)?;
        require(
            grid.len() > 2 && grid[1].len() > 1,
            "Missing weathering table",
        )?;
        let native = column(&grid[2..], 0);
        let bits = finite_bits(&native)?;
        let group = groups
            .iter()
            .position(|(_, axis, _)| *axis == bits)
            .unwrap_or_else(|| {
                groups.push((native, bits, Vec::new()));
                groups.len() - 1
            });
        for (col, side) in grid[1].iter().enumerate().skip(1) {
            let values = column(&grid[2..], col);
            let token = ((*material).to_owned(), side.clone(), finite_bits(&values)?);
            if !seen.insert(token) && side == "Initial" {
                continue;
            }
            groups[group].2.push((
                format!("{name}|{side}"),
                values,
                vec![
                    (*material).into(),
                    side.clone(),
                    if side == "Initial" { "0" } else { years }.to_string(),
                ],
            ));
        }
    }
    let mut projection = Projection::new(descriptor, strings(&["sample_id", "side"]))?;
    for (index, (axis, _, rows)) in groups.into_iter().enumerate() {
        export(
            &mut projection,
            descriptor,
            &format!("grid_{}", index + 1),
            &axis,
            rows,
        )?;
    }
    projection.finish()
}

fn binders(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let spec = delimited(&file(files, "FTIR_Spectro.csv")?.bytes, ';')?;
    let cross = delimited(&file(files, "FTIR_Index.csv")?.bytes, ';')?;
    let reference = delimited(&file(files, "PEN-PIK do R.csv")?.bytes, ';')?;
    let (head, data) = table(&spec)?;
    let (cross_head, cross) = table(&cross)?;
    let (ref_head, reference) = table(&reference)?;
    let columns = fields(head, &["Lepiszcze", "Sample", "wavenumber", "absorbance"])?;
    let mut by_sample = BTreeMap::<(u32, u32), Vec<(f64, String)>>::new();
    for row in data {
        let key = (
            row[columns[0]].parse().map_err(invalid)?,
            row[columns[1]].parse().map_err(invalid)?,
        );
        by_sample.entry(key).or_default().push((
            number(&row[columns[2]].replace(',', "."))?,
            row[columns[3]].replace(',', "."),
        ));
    }
    require(
        by_sample.len() == cross.len() && ref_head.len() > 2,
        "Unexpected binder crosswalk cardinality",
    )?;
    let keys = vec!["Lepiszcze", "Sample"];
    let measured_keys = by_sample
        .keys()
        .map(|(binder, sample)| vec![binder.to_string(), sample.to_string()])
        .collect::<Vec<_>>();
    let first = join_reference(
        &keys,
        &ref_head[1..ref_head.len() - 2],
        &strings(&keys),
        &measured_keys,
        cross_head,
        cross,
        Cardinality::OneToOne,
    )?;
    let ref_keys = ref_head[..ref_head.len() - 2]
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>();
    let cross_columns = ref_keys[1..]
        .iter()
        .map(|name| first.str_column(name))
        .collect::<Vec<_>>();
    require(
        cross_columns
            .iter()
            .all(|column| column.len() == measured_keys.len()),
        "Missing original binder crosswalk fields",
    )?;
    let cross_rows = measured_keys
        .iter()
        .enumerate()
        .map(|(index, keys)| {
            let mut row = keys.clone();
            row.extend(cross_columns.iter().map(|column| column[index].clone()));
            row
        })
        .collect::<Vec<_>>();
    let mut joined_head = strings(&keys);
    joined_head.extend(ref_head[1..ref_head.len() - 2].iter().cloned());
    // The assay sheet also lists binders 15 and 16, which have no spectra.
    let measured = measured_keys.iter().map(|k| &k[0]).collect::<HashSet<_>>();
    let assays = reference
        .iter()
        .filter(|r| measured.contains(&r[0]))
        .cloned()
        .collect::<Vec<_>>();
    let joined = join_reference(
        &ref_keys,
        &strings(&["Pen", "PiK"]),
        &joined_head,
        &cross_rows,
        ref_head,
        &assays,
        Cardinality::ManyToOne,
    )?;
    let fields = strings(&[
        "Lepiszcze",
        "Sample",
        "Destrukt2",
        "RAP_typ",
        "RAP_Lepiszcze",
        "Czas",
        "T_zag",
        "Label",
        "Destrukt",
    ]);
    let columns = fields
        .iter()
        .map(|field| first.str_column(field))
        .collect::<Vec<_>>();
    let pen = joined.str_column("Pen");
    let pik = joined.str_column("PiK");
    require(
        columns
            .iter()
            .chain([&pen, &pik])
            .all(|column| column.len() == by_sample.len()),
        "Missing original binder metadata or assays",
    )?;
    let mut axis = Row::new();
    let mut rows = Vec::new();
    for (index, ((binder, sample), mut points)) in by_sample.into_iter().enumerate() {
        points.sort_by(|a, b| a.0.total_cmp(&b.0));
        let native = points
            .iter()
            .map(|(value, _)| value.to_string())
            .collect::<Row>();
        if axis.is_empty() {
            axis = native;
        } else {
            require(axis == native, "Binder spectra use different native axes")?;
        }
        let mut meta = vec![binder.to_string()];
        meta.extend(columns.iter().map(|values| values[index].clone()));
        meta.extend([pen[index].replace(',', "."), pik[index].replace(',', ".")]);
        rows.push((
            format!("{binder}|{sample}"),
            points.into_iter().map(|(_, value)| value).collect(),
            meta,
        ));
    }
    let mut metadata = vec!["sample_id"];
    metadata.extend(fields.iter().map(String::as_str));
    single(descriptor, "ftir", &axis, &metadata, rows)
}
