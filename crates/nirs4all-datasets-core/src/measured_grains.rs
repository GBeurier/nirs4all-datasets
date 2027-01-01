// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Original worksheet projections whose sources require a streaming XLSX visitor.

use std::collections::{BTreeMap, HashMap, HashSet};

use csv::{ByteRecord, Writer, WriterBuilder};
use nirs4all_formats::{
    visit_xlsx_cells_with_fill, XlsxCellValue, XlsxDecodeError, XlsxDecodeLimits, XlsxFill,
};
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::measured_simple::{fields, file, invalid, number, require};
use crate::{Error, Result};

type Row = Vec<String>;
type Csv = Writer<Vec<u8>>;

const WHEAT: &str = "wheat_don_nir";
const BSSL: &str = "bssl_v002";
const ATTRIBUTES: &str = "BSSL_Soil_Attributes_Dataset";
const VISNIR: &str = "Vis_NIR_SWIR_Dataset";
const MIR: &str = "BSSL_MIR_Dataset";

pub(crate) fn supports(id: &str) -> bool {
    matches!(id, WHEAT | BSSL)
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    match id {
        WHEAT => wheat(files, descriptor),
        BSSL => bssl(files, descriptor),
        _ => Err(Error::UnknownDataset(id.to_owned())),
    }
}

fn writer() -> Csv {
    WriterBuilder::new().delimiter(b';').from_writer(Vec::new())
}

fn output(writer: Csv, name: impl Into<String>) -> Result<BrowserFile> {
    Ok(BrowserFile {
        name: name.into(),
        bytes: writer.into_inner().map_err(invalid)?,
    })
}

fn target_names(descriptor: &Value) -> Result<Vec<&str>> {
    descriptor["variables"]
        .as_array()
        .ok_or_else(|| invalid("Missing declared reference variables"))?
        .iter()
        .filter(|v| v["role"] == "target")
        .map(|v| {
            v["name"]
                .as_str()
                .ok_or_else(|| invalid("Missing reference name"))
        })
        .collect()
}

fn lexical(cell: &XlsxCellValue) -> Result<&str> {
    match cell {
        XlsxCellValue::Empty => Ok(""),
        XlsxCellValue::Text(text)
        | XlsxCellValue::IntegerLexeme { token: text }
        | XlsxCellValue::Float64 { token: text, .. }
        | XlsxCellValue::Date {
            rendered: Some(text),
            ..
        } => Ok(text),
        _ => Err(invalid("Unsupported original workbook cell")),
    }
}

fn numeric(cell: &XlsxCellValue) -> Result<(&str, f64)> {
    match cell {
        XlsxCellValue::Float64 { token, bits } => {
            let value = f64::from_bits(*bits);
            require(value.is_finite(), "Nonfinite original worksheet number")?;
            Ok((token, value))
        }
        XlsxCellValue::IntegerLexeme { token } => Ok((token, number(token)?)),
        _ => Err(invalid("Expected an original numeric worksheet cell")),
    }
}

fn attribute_id(cell: &XlsxCellValue) -> Result<String> {
    let (_, value) = numeric(cell)?;
    require(
        value >= 0.0 && value.fract() == 0.0 && value < (1u64 << 53) as f64,
        "Expected an exact integer original soil key",
    )?;
    Ok((value as u64).to_string())
}

#[derive(Default)]
struct WorkbookRow {
    sheet: String,
    index: u32,
    cells: Vec<XlsxCellValue>,
    first_cell_fill: XlsxFill,
}

impl WorkbookRow {
    fn is_empty(&self) -> bool {
        self.cells
            .iter()
            .all(|cell| matches!(cell, XlsxCellValue::Empty))
    }
}

fn visit_rows(
    file: &BrowserFile,
    width: impl Fn(&str) -> Option<(usize, bool)>,
    mut visit: impl FnMut(&WorkbookRow) -> Result<()>,
) -> Result<()> {
    let mut row = WorkbookRow::default();
    let decode_error = |error: Error| XlsxDecodeError::Decode(error.to_string());
    visit_xlsx_cells_with_fill(
        &file.bytes,
        XlsxDecodeLimits::unlimited(),
        |sheet, cell, fill| {
            let Some((columns, permit_extra)) = width(sheet) else {
                return Ok(());
            };
            let (index, column) = cell.position;
            let column = column as usize;
            if row.sheet != sheet || row.index != index {
                if !row.is_empty() {
                    visit(&row).map_err(decode_error)?;
                }
                row.sheet.clear();
                row.sheet.push_str(sheet);
                row.index = index;
                row.cells.clear();
                row.first_cell_fill = XlsxFill::NoFill;
            }
            if column >= columns {
                return if permit_extra || matches!(cell.value, XlsxCellValue::Empty) {
                    Ok(())
                } else {
                    Err(XlsxDecodeError::Decode(
                        "Unexpected data past the declared worksheet columns".into(),
                    ))
                };
            }
            if column == 0 {
                row.first_cell_fill = fill.clone();
            }
            row.cells.resize_with(column + 1, || XlsxCellValue::Empty);
            row.cells[column] = cell.value;
            Ok(())
        },
    )
    .map_err(invalid)?;
    if !row.is_empty() {
        visit(&row)?;
    }
    Ok(())
}

fn axis_header(output: &mut Csv, cells: &[XlsxCellValue]) -> Result<()> {
    let labels = cells
        .iter()
        .map(|cell| {
            let label = lexical(cell)?;
            Ok((label, number(label)?))
        })
        .collect::<Result<Vec<_>>>()?;
    let ascending = labels.windows(2).all(|pair| pair[0].1 < pair[1].1);
    let descending = labels.windows(2).all(|pair| pair[0].1 > pair[1].1);
    require(
        !labels.is_empty() && (ascending || descending),
        "Invalid native worksheet axis",
    )?;
    output
        .write_record(
            std::iter::once("observation_id").chain(labels.iter().map(|(label, _)| *label)),
        )
        .map_err(invalid)?;
    Ok(())
}

fn spectral_row(
    output: &mut Csv,
    id: &str,
    cells: &[XlsxCellValue],
    ordinate: &mut ByteRecord,
    pad_to: Option<usize>,
) -> Result<()> {
    ordinate.clear();
    ordinate.push_field(id.as_bytes());
    for cell in cells {
        let value = if pad_to.is_some() && matches!(cell, XlsxCellValue::Empty) {
            ""
        } else {
            numeric(cell)?.0
        };
        ordinate.push_field(value.as_bytes());
    }
    if let Some(width) = pad_to {
        for _ in cells.len()..width {
            ordinate.push_field(b"");
        }
    }
    output.write_byte_record(ordinate).map_err(invalid)
}

fn source_id<'a>(descriptor: &'a Value, name: &str, rows: u64, cols: u64) -> Result<&'a str> {
    let source = descriptor["sources"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|source| source["name"] == name)
        .ok_or_else(|| invalid(format!("Missing declared source {name:?}")))?;
    require(
        source["n_observations"] == rows && source["n_variables"] == cols,
        "Worksheet dimensions differ from the declared source",
    )?;
    source["source_id"]
        .as_str()
        .ok_or_else(|| invalid("Missing declared source ID"))
}

fn wheat(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let targets = target_names(descriptor)?;
    require(
        targets == ["don", "total_don"],
        "Unexpected declared DON targets",
    )?;
    let mut metadata = writer();
    let mut y = writer();
    metadata
        .write_record([
            "observation_id",
            "lot",
            "year",
            "country",
            "don_raw",
            "total_don_raw",
            "source_outlier",
            "don_censored",
            "total_don_censored",
            "sample_id",
        ])
        .map_err(invalid)?;
    y.write_record(["observation_id", "don", "total_don"])
        .map_err(invalid)?;

    let mut reference = BTreeMap::new();
    let mut sources = Vec::new();
    for (position, name, filename) in [
        (0, "intact", "nirs_intact.xlsx"),
        (1, "milled", "nirs_milled.xlsx"),
    ] {
        let source_id = source_id(descriptor, name, 408, 4200)?;
        let mut x = writer();
        let mut seen = HashSet::new();
        let mut header_seen = false;
        let mut ordinate = ByteRecord::new();
        visit_rows(
            file(files, filename)?,
            |_| Some((4205, false)),
            |row| {
                require(
                    row.sheet == "Sheet1"
                        && row.cells.len() >= 5
                        && (row.index != 0 || row.cells.len() == 4205),
                    "Unexpected DON sheet or row width",
                )?;
                if row.index == 0 {
                    axis_header(&mut x, &row.cells[5..])?;
                    header_seen = true;
                    return Ok(());
                }
                require(header_seen, "Missing original DON header")?;
                let values = row.cells[..5]
                    .iter()
                    .map(lexical)
                    .collect::<Result<Vec<_>>>()?;
                let key = values[0];
                require(
                    !key.trim().is_empty() && seen.insert(key.to_owned()),
                    "Duplicate or missing DON lot key",
                )?;
                let don_censored = values[3] == "<3.9";
                let total_censored = values[4] == "<3.9";
                let red_fill = match &row.first_cell_fill {
                    XlsxFill::SolidRgb(rgb) => rgb.eq_ignore_ascii_case("FFFF0000"),
                    XlsxFill::NoFill | XlsxFill::NonSolid => false,
                    fill => {
                        return Err(invalid(format!(
                            "Unresolved solid fill for DON lot {key:?} in {filename}: {fill:?}"
                        )))
                    }
                };
                let as_censored = |value| if value { "True" } else { "False" };
                let current = [
                    values[1],
                    values[2],
                    values[3],
                    values[4],
                    as_censored(red_fill),
                    as_censored(don_censored),
                    as_censored(total_censored),
                ];
                if position == 0 {
                    reference.insert(key.to_owned(), current.map(str::to_owned));
                    let don = if don_censored {
                        ""
                    } else {
                        number(values[3])?;
                        values[3]
                    };
                    let total = if total_censored {
                        ""
                    } else {
                        number(values[4])?;
                        values[4]
                    };
                    metadata
                        .write_record([key, key].into_iter().chain(current).chain([key]))
                        .map_err(invalid)?;
                    y.write_record([key, don, total]).map_err(invalid)?;
                } else {
                    require(
                        reference
                            .get(key)
                            .is_some_and(|known| known.iter().map(String::as_str).eq(current)),
                        "DON references, censor markers or outlier flags differ across views",
                    )?;
                }
                spectral_row(&mut x, key, &row.cells[5..], &mut ordinate, Some(4200))
            },
        )?;
        require(
            header_seen && seen.len() == 408,
            "Incomplete original DON lot coverage",
        )?;
        sources.push(output(x, format!("{source_id}.csv"))?);
    }
    sources.extend([output(metadata, "M.csv")?, output(y, "Y.csv")?]);
    Ok(sources)
}

struct SoilAttributes {
    id: usize,
    owner: usize,
    availability: [usize; 2],
    metadata: Vec<usize>,
    targets: Vec<usize>,
}

struct SoilSource {
    name: &'static str,
    source_id: String,
    width: usize,
    expected_rows: usize,
    writer: Csv,
    header: bool,
    rows: HashSet<String>,
}

impl SoilSource {
    fn new(descriptor: &Value, name: &'static str, width: usize, rows: usize) -> Result<Self> {
        Ok(Self {
            name,
            source_id: source_id(descriptor, name, rows as u64, width as u64)?.to_owned(),
            width,
            expected_rows: rows,
            writer: writer(),
            header: false,
            rows: HashSet::new(),
        })
    }
}

fn bssl(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let source = file(files, "BSSL_DB_V002.xlsx")?;
    let targets = target_names(descriptor)?;
    let mut m = writer();
    let mut y = writer();
    y.write_record(std::iter::once("observation_id").chain(targets.iter().copied()))
        .map_err(invalid)?;
    let mut columns = None;
    let mut attributes = HashMap::<String, Row>::new();
    let mut sources = [
        SoilSource::new(descriptor, "visnir", 2151, 16_084)?,
        SoilSource::new(descriptor, "mir", 681, 1783)?,
    ];
    let mut ordinate = ByteRecord::new();
    visit_rows(
        source,
        |sheet| match sheet {
            ATTRIBUTES => Some((22, true)),
            VISNIR => Some((2153, false)),
            MIR => Some((683, false)),
            _ => None,
        },
        |row| {
            if row.sheet == ATTRIBUTES {
                if row.index == 0 {
                    require(
                        row.cells.len() == 22,
                        "Unexpected BSSL attribute header width",
                    )?;
                    let header = row
                        .cells
                        .iter()
                        .map(|cell| lexical(cell).map(str::to_owned))
                        .collect::<Result<Row>>()?;
                    require(
                        header.iter().collect::<HashSet<_>>().len() == header.len()
                            && header.iter().all(|name| !name.trim().is_empty()),
                        "Invalid BSSL attribute names",
                    )?;
                    let keys = fields(
                        &header,
                        &[
                            "ID_Unique",
                            "Owner_code",
                            "Vis_NIR_SWIR_availability",
                            "MIR_availability",
                        ],
                    )?;
                    let target_columns = fields(&header, &targets)?;
                    let metadata = (0..header.len())
                        .filter(|index| !target_columns.contains(index))
                        .collect::<Vec<_>>();
                    m.write_record(
                        std::iter::once("observation_id")
                            .chain(metadata.iter().map(|&index| header[index].as_str()))
                            .chain(std::iter::once("sample_id")),
                    )
                    .map_err(invalid)?;
                    columns = Some(SoilAttributes {
                        id: keys[0],
                        owner: keys[1],
                        availability: [keys[2], keys[3]],
                        metadata,
                        targets: target_columns,
                    });
                } else {
                    let schema = columns
                        .as_ref()
                        .ok_or_else(|| invalid("Missing original BSSL attribute header"))?;
                    require(
                        row.cells.len() > schema.id,
                        "Missing original BSSL attribute key",
                    )?;
                    let id = attribute_id(&row.cells[schema.id])?;
                    let mut values = row
                        .cells
                        .iter()
                        .map(|cell| lexical(cell).map(str::to_owned))
                        .collect::<Result<Row>>()?;
                    values.resize(22, String::new());
                    values[schema.id].clone_from(&id);
                    require(
                        attributes.insert(id, values).is_none(),
                        "Duplicate original BSSL attribute key",
                    )?;
                }
                return Ok(());
            }
            let source_index = usize::from(row.sheet == MIR);
            let source = &mut sources[source_index];
            require(
                row.cells.len() == source.width + 2,
                "Sparse or oversized native BSSL spectral row",
            )?;
            if row.index == 0 {
                axis_header(&mut source.writer, &row.cells[2..])?;
                source.header = true;
                return Ok(());
            }
            require(source.header, "Missing BSSL native spectral header")?;
            let schema = columns
                .as_ref()
                .ok_or_else(|| invalid("Missing original BSSL attribute schema"))?;
            let id = attribute_id(&row.cells[0])?;
            let record = attributes
                .get(&id)
                .ok_or_else(|| invalid("Unmatched original BSSL soil identifier"))?;
            let XlsxCellValue::Text(owner) = &row.cells[1] else {
                return Err(invalid("Missing original BSSL spectral row owner"));
            };
            require(
                !owner.trim().is_empty()
                    && owner == &record[schema.owner]
                    && record[schema.availability[source_index]] == "YES"
                    && source.rows.insert(id.clone()),
                "BSSL owner, availability or original spectral identity differs",
            )?;
            let observation = format!("{}-{id}", source.name);
            spectral_row(
                &mut source.writer,
                &observation,
                &row.cells[2..],
                &mut ordinate,
                None,
            )?;
            m.write_record(
                std::iter::once(observation.as_str())
                    .chain(schema.metadata.iter().map(|&index| record[index].as_str()))
                    .chain(std::iter::once(id.as_str())),
            )
            .map_err(invalid)?;
            y.write_record(
                std::iter::once(observation.as_str())
                    .chain(schema.targets.iter().map(|&index| record[index].as_str())),
            )
            .map_err(invalid)?;
            Ok(())
        },
    )?;
    let schema = columns.ok_or_else(|| invalid("Missing original BSSL attribute sheet"))?;
    let mut files = Vec::new();
    for (index, source) in sources.into_iter().enumerate() {
        let expected = attributes
            .values()
            .filter(|row| row[schema.availability[index]] == "YES")
            .count();
        require(
            source.header
                && source.rows.len() == source.expected_rows
                && source.rows.len() == expected,
            "BSSL spectrum counts disagree with original availability",
        )?;
        files.push(output(source.writer, format!("{}.csv", source.source_id))?);
    }
    files.extend([output(m, "M.csv")?, output(y, "Y.csv")?]);
    Ok(files)
}
