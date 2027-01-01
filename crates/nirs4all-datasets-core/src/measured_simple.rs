// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Source projections for measured food and vegetation tables.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Cursor, Read};
use std::path::{Component, Path};

use csv::{Writer, WriterBuilder};
use nirs4all_formats::{decode_xlsx_cells, XlsxCellValue, XlsxDecodeLimits};
use nirs4all_io_core::materialize::frame::{Column, Frame};
use nirs4all_io_core::materialize::join::join_tables;
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use nirs4all_io_core::spec::enums::{Cardinality, Coverage};
use regex::Regex;
use serde_json::Value;
use zip::ZipArchive;

use crate::browser::BrowserFile;
use crate::{Error, Result};

type Row = Vec<String>;
type Rows = Vec<Row>;

#[derive(Clone, Copy)]
enum Recipe {
    Beverage,
    Cheese,
    Chickpea,
    Coffee,
    Formula,
    SaltSpirit,
    Viikki,
    Finland,
    Understory { finnish: bool },
}

impl Recipe {
    fn for_id(id: &str) -> Option<Self> {
        Some(match id {
            "beverage_stains" => Self::Beverage,
            "cheese_sticks_raman" => Self::Cheese,
            "chickpea_salt_channels" => Self::Chickpea,
            "coffee_defects_atr" => Self::Coffee,
            "formula_retail_raman" => Self::Formula,
            "salt_spirit_raman" => Self::SaltSpirit,
            "viikki_leaf_optics" => Self::Viikki,
            "finland_branch_optics" => Self::Finland,
            "hemiboreal_understory" => Self::Understory { finnish: false },
            "hyytiala_understory" => Self::Understory { finnish: true },
            _ => return None,
        })
    }
}

pub(crate) fn supports(id: &str) -> bool {
    Recipe::for_id(id).is_some()
}

pub(crate) fn invalid(error: impl std::fmt::Display) -> Error {
    Error::NotFetchable(format!("Measured original: {error}"))
}

pub(crate) fn require(condition: bool, reason: &str) -> Result<()> {
    if !condition {
        return Err(invalid(reason));
    }
    Ok(())
}

pub(crate) fn file<'a>(files: &'a [BrowserFile], name: &str) -> Result<&'a BrowserFile> {
    files
        .iter()
        .find(|f| f.name == name)
        .ok_or_else(|| invalid(format!("Missing {name:?}")))
}

fn records(file: &BrowserFile, preamble: usize) -> Result<Rows> {
    let text = std::str::from_utf8(&file.bytes).map_err(invalid)?;
    let mut text = text.trim_start_matches('\u{feff}');
    for _ in 0..preamble {
        text = text
            .split_once('\n')
            .ok_or_else(|| invalid("Missing original preamble"))?
            .1;
    }
    read_delimited_records(text.as_bytes(), ',', true, None).map_err(invalid)
}

pub(crate) fn sheet(
    file: &BrowserFile,
    name: Option<&str>,
    dimensions: Option<(u64, u64)>,
) -> Result<Rows> {
    let book = decode_xlsx_cells(&file.bytes, &file.name, XlsxDecodeLimits::unlimited())
        .map_err(invalid)?;
    let sheet = book
        .sheets
        .iter()
        .find(|s| name.is_none_or(|name| s.name == name))
        .ok_or_else(|| invalid("Missing declared worksheet"))?;
    let extent = sheet
        .used_extent
        .ok_or_else(|| invalid("Empty worksheet"))?;
    require(
        dimensions.is_none_or(|(rows, cols)| extent.height == rows && extent.width == cols),
        "Worksheet dimensions differ from the declared original",
    )?;
    let mut values = vec![vec![String::new(); extent.width as usize]; extent.height as usize];
    for cell in &sheet.cells {
        let (row, col) = cell.position;
        values[row as usize][col as usize] = match &cell.value {
            XlsxCellValue::Empty => continue,
            XlsxCellValue::IntegerLexeme { token }
            | XlsxCellValue::Float64 { token, .. }
            | XlsxCellValue::Text(token)
            | XlsxCellValue::Date {
                rendered: Some(token),
                ..
            } => token.clone(),
            XlsxCellValue::Error(error)
                if sheet.name == "insert your data here" && error == "#N/A" && col < 5 =>
            {
                continue
            }
            _ => return Err(invalid("Unsupported original worksheet cell")),
        };
    }
    Ok(values)
}

pub(crate) fn fields(header: &[String], names: &[&str]) -> Result<Vec<usize>> {
    names
        .iter()
        .map(|&name| {
            header
                .iter()
                .position(|field| field == name)
                .ok_or_else(|| invalid(format!("Missing original header {name:?}")))
        })
        .collect()
}

pub(crate) fn table(rows: &Rows) -> Result<(&Row, &[Row])> {
    let (header, data) = rows.split_first().ok_or_else(|| invalid("Missing table"))?;
    require(
        !header.is_empty()
            && !data.is_empty()
            && header.iter().collect::<HashSet<_>>().len() == header.len()
            && data.iter().all(|row| row.len() == header.len()),
        "Invalid original table shape or duplicate headers",
    )?;
    Ok((header, data))
}

pub(crate) fn number(text: &str) -> Result<f64> {
    let value = text
        .trim()
        .parse::<f64>()
        .map_err(|e| invalid(format!("Invalid source number {text:?}: {e}")))?;
    require(value.is_finite(), "Expected a finite source number")?;
    Ok(value)
}

fn writer() -> Writer<Vec<u8>> {
    WriterBuilder::new().delimiter(b';').from_writer(Vec::new())
}

fn output(writer: Writer<Vec<u8>>, name: impl Into<String>) -> Result<BrowserFile> {
    Ok(BrowserFile {
        name: name.into(),
        bytes: writer.into_inner().map_err(invalid)?,
    })
}

pub(crate) struct Projection {
    spectra: Vec<BrowserFile>,
    labels: BTreeMap<String, Row>,
    metadata: Row,
    targets: Vec<String>,
}

impl Projection {
    /// Use when records append responses in a fixed order instead of looking
    /// up each source column by the corresponding descriptor target name.
    pub(crate) fn positional(
        descriptor: &Value,
        metadata: Row,
        target_order: &[&str],
    ) -> Result<Self> {
        let projection = Self::new(descriptor, metadata)?;
        if !projection
            .targets
            .iter()
            .map(String::as_str)
            .eq(target_order.iter().copied())
        {
            return Err(invalid(format!(
                "Target order mismatch for {}: loader emits {target_order:?}, descriptor declares {:?}",
                descriptor["id"], projection.targets
            )));
        }
        Ok(projection)
    }

    pub(crate) fn new(descriptor: &Value, metadata: Row) -> Result<Self> {
        let variables = descriptor["variables"]
            .as_array()
            .ok_or_else(|| invalid("Missing variable declarations"))?;
        let targets = variables
            .iter()
            .filter(|v| v["role"] == "target")
            .map(|v| {
                v["name"]
                    .as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| invalid("Missing target name"))
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            spectra: Vec::new(),
            labels: BTreeMap::new(),
            metadata,
            targets,
        })
    }

    pub(crate) fn add<I: IntoIterator>(
        &mut self,
        descriptor: &Value,
        source_name: &str,
        axis_labels: &[String],
        prefix: &str,
        spectra: I,
        mut record: impl FnMut(I::Item) -> Result<(String, Row, Row)>,
    ) -> Result<()> {
        let source = descriptor["sources"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|source| source["name"] == source_name)
            .ok_or_else(|| invalid(format!("Missing declaration for {source_name:?}")))?;
        let coordinates = axis_labels
            .iter()
            .map(|label| {
                let text = label
                    .strip_prefix(prefix)
                    .ok_or_else(|| invalid(format!("Invalid axis header {label:?}")))?;
                number(&text.replace(',', "."))
            })
            .collect::<Result<Vec<_>>>()?;
        require(
            source["n_variables"].as_u64() == Some(coordinates.len() as u64)
                && (coordinates.windows(2).all(|pair| pair[0] < pair[1])
                    || coordinates.windows(2).all(|pair| pair[0] > pair[1])),
            "Original axis width or coordinate order differs from its declaration",
        )?;
        let mut x = writer();
        x.write_record(
            std::iter::once("observation_id".into()).chain(coordinates.iter().map(f64::to_string)),
        )
        .map_err(invalid)?;
        let mut ids = HashSet::new();
        for row in spectra {
            let (id, values, fields) = record(row)?;
            require(
                !id.trim().is_empty()
                    && ids.insert(id.clone())
                    && values.len() == coordinates.len()
                    && fields.len() == self.metadata.len() + self.targets.len(),
                "Invalid identity or projected record width",
            )?;
            for value in &values {
                if !value.is_empty() {
                    number(value)?;
                }
            }
            if let Some(previous) = self.labels.insert(id.clone(), fields.clone()) {
                require(
                    previous == fields,
                    "Conflicting metadata for a shared observation",
                )?;
            }
            x.write_record(std::iter::once(id).chain(values))
                .map_err(invalid)?;
        }
        require(
            source["n_observations"].as_u64() == Some(ids.len() as u64),
            "Original observation count differs from the declared source",
        )?;
        let source_id = source["source_id"]
            .as_str()
            .ok_or_else(|| invalid("Missing source ID"))?;
        self.spectra.push(output(x, format!("{source_id}.csv"))?);
        Ok(())
    }

    pub(crate) fn finish(mut self) -> Result<Vec<BrowserFile>> {
        let mut m = writer();
        let mut y = writer();
        m.write_record(
            std::iter::once("observation_id").chain(self.metadata.iter().map(String::as_str)),
        )
        .map_err(invalid)?;
        y.write_record(
            std::iter::once("observation_id").chain(self.targets.iter().map(String::as_str)),
        )
        .map_err(invalid)?;
        for (id, fields) in self.labels {
            let (meta, targets) = fields.split_at(self.metadata.len());
            m.write_record(std::iter::once(id.as_str()).chain(meta.iter().map(String::as_str)))
                .map_err(invalid)?;
            y.write_record(std::iter::once(id.as_str()).chain(targets.iter().map(String::as_str)))
                .map_err(invalid)?;
        }
        self.spectra
            .extend([output(m, "M.csv")?, output(y, "Y.csv")?]);
        Ok(self.spectra)
    }
}

/// Check, without original data, that a positional reader accepts the declared
/// target order and refuses every adjacent swap before decoding its input.
#[cfg(test)]
pub(crate) fn assert_target_order_is_checked(
    descriptor: &Value,
    project: impl Fn(&Value) -> Result<Vec<BrowserFile>>,
) {
    let id = &descriptor["id"];
    let error = project(descriptor).unwrap_err().to_string();
    assert!(!error.contains("Target order mismatch"), "{id}: {error}");
    let positions = descriptor["variables"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .filter(|(_, variable)| variable["role"] == "target")
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    assert!(positions.len() > 1, "{id}: expected several targets");
    for pair in positions.windows(2) {
        let mut swapped = descriptor.clone();
        swapped["variables"]
            .as_array_mut()
            .unwrap()
            .swap(pair[0], pair[1]);
        let error = project(&swapped).unwrap_err().to_string();
        assert!(error.contains("Target order mismatch"), "{id}: {error}");
    }
}

pub(crate) fn strings(names: &[&str]) -> Row {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn workbook(recipe: Recipe, files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let [file] = files else {
        return Err(invalid("Expected one original workbook"));
    };
    let (name, sheet_name, rows, cols) = match recipe {
        Recipe::Cheese => ("Cheese", Some("Sheet1"), 193, 1752),
        Recipe::Chickpea => ("Channels", None, 201, 10),
        Recipe::Coffee => ("Raw", None, 101, 907),
        _ => return Err(invalid("Unknown workbook recipe")),
    };
    let data = sheet(file, sheet_name, Some((rows, cols)))?;
    let (header, data) = table(&data)?;
    let (axis, metadata, target_sources) = match recipe {
        Recipe::Cheese => (&header[..1751], strings(&["reading"]), strings(&["Class"])),
        Recipe::Chickpea => (
            &header[1..],
            strings(&["record", "Category"]),
            strings(&["Category"]),
        ),
        Recipe::Coffee => (
            &header[7..],
            header[..7].to_vec(),
            strings(&["Defect category", "Defect status", "Processing stage"]),
        ),
        _ => unreachable!(),
    };
    let names = match recipe {
        Recipe::Coffee => [
            ("defect_category", "Defect category"),
            ("defect_status", "Defect status"),
            ("processing_stage", "Processing stage"),
        ]
        .as_slice(),
        Recipe::Cheese => [("Class", "Class")].as_slice(),
        Recipe::Chickpea => [("nacl_treatment", "Category")].as_slice(),
        _ => unreachable!(),
    };
    let source_positions = fields(
        header,
        &target_sources
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
    )?;
    let mut projection = Projection::new(descriptor, metadata)?;
    let positions = projection
        .targets
        .iter()
        .map(|target| {
            let position = names
                .iter()
                .position(|(output, _)| output == target)
                .ok_or_else(|| invalid(format!("Unknown declared target {target:?}")))?;
            Ok(source_positions[position])
        })
        .collect::<Result<Vec<_>>>()?;
    let metadata_positions = if matches!(recipe, Recipe::Coffee) {
        fields(
            header,
            &projection
                .metadata
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
        )?
    } else {
        Vec::new()
    };
    if matches!(recipe, Recipe::Coffee) {
        projection.metadata.push("reading".into());
    }
    let coffee_columns = if matches!(recipe, Recipe::Coffee) {
        Some(fields(
            header,
            &[
                "Coffee Lot ID",
                "Processing stage",
                "Defect category",
                "Defect status",
            ],
        )?)
    } else {
        None
    };
    let mut codes = HashSet::new();
    let mut lots = HashMap::new();
    projection.add(
        descriptor,
        name,
        axis,
        "",
        data.iter().enumerate(),
        |(idx, row)| {
            let mut annotation = metadata_positions
                .iter()
                .map(|&index| row[index].clone())
                .collect::<Row>();
            let (id, values) = match recipe {
                Recipe::Cheese => {
                    let id = format!("row:{}", idx + 2);
                    codes.insert(row[1751].as_str());
                    annotation.push(id.clone());
                    (id, row[..1751].to_vec())
                }
                Recipe::Chickpea => {
                    let id = (idx + 2).to_string();
                    codes.insert(row[0].as_str());
                    annotation.extend([id.clone(), row[0].clone()]);
                    (id, row[1..].to_vec())
                }
                Recipe::Coffee => {
                    let columns = coffee_columns.as_ref().unwrap();
                    let lot = row[columns[0]].parse::<u64>().map_err(invalid)?;
                    let stage = &row[columns[1]];
                    require(
                        (row[columns[2]] == "Defect-free") == (row[columns[3]] == "Defect-free")
                            && !stage.is_empty(),
                        "Conflicting coffee defect classes or missing stage",
                    )?;
                    lots.entry(lot)
                        .or_insert_with(HashSet::new)
                        .insert(stage.as_str());
                    let id = format!("LOT_{lot:03}_{stage}");
                    annotation.push(id.clone());
                    (id, row[7..].to_vec())
                }
                _ => unreachable!(),
            };
            annotation.extend(positions.iter().map(|&index| row[index].clone()));
            Ok((id, values, annotation))
        },
    )?;
    match recipe {
        Recipe::Cheese => require(codes == HashSet::from(["0", "1"]), "Invalid cheese classes")?,
        Recipe::Chickpea => require(
            codes == HashSet::from(["Control", "20 mM", "40 mM", "60 mM"]),
            "Invalid chickpea salt treatment classes",
        )?,
        Recipe::Coffee => require(
            lots.len() == 50 && lots.values().all(|stages| stages.len() == 2),
            "Expected two original records for each coffee lot",
        )?,
        _ => unreachable!(),
    }
    projection.finish()
}

fn formula(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let source = file(files, "Raman spectra.csv")?;
    let labels = file(files, "Raman spectra labels.txt")?;
    let pattern = Regex::new(r"(?m)^(([ABNQ])-([123])-(OFF|ON) LINE)[ \t]+([0-9]+)[ \t]*\r?$")
        .map_err(invalid)?;
    let text = std::str::from_utf8(&labels.bytes).map_err(invalid)?;
    let mut dictionary = HashMap::new();
    let mut products = HashSet::new();
    for entry in pattern.captures_iter(text.trim_start_matches('\u{feff}')) {
        let (_, [code, brand, stage, channel, label]) = entry.extract();
        require(
            products.insert(code)
                && dictionary
                    .insert(label, (code, brand, stage, channel))
                    .is_none(),
            "Duplicate published formula dictionary key",
        )?;
    }
    require(
        dictionary.len() == 24
            && (0..24).all(|code| dictionary.contains_key(code.to_string().as_str())),
        "Incomplete published formula dictionary",
    )?;
    let data = records(source, 0)?;
    let (header, data) = table(&data)?;
    require(header[0] == "Label", "Missing original formula class code")?;
    let mut projection = Projection::new(
        descriptor,
        strings(&[
            "Label",
            "product_code",
            "brand_code",
            "formula_stage",
            "product",
            "reading",
        ]),
    )?;
    require(
        projection.targets == ["sales_channel"],
        "Unknown formula target contract",
    )?;
    let mut observed = HashSet::new();
    projection.add(
        descriptor,
        "Formula",
        &header[1..],
        "",
        data.iter().enumerate(),
        |(idx, row)| {
            let label = row[0].as_str();
            let &(code, brand, stage, channel) = dictionary
                .get(label)
                .ok_or_else(|| invalid("Unknown native formula class code"))?;
            observed.insert(label);
            let id = format!("row:{}", idx + 2);
            let mut metadata = strings(&[label, code, brand, stage]);
            metadata.extend([
                format!("{brand}-{stage}"),
                id.clone(),
                format!("{}line", channel.to_lowercase()),
            ]);
            Ok((id, row[1..].to_vec(), metadata))
        },
    )?;
    require(
        observed.len() == dictionary.len(),
        "Incomplete formula class coverage",
    )?;
    projection.finish()
}

pub(crate) fn join_reference(
    keys: &[&str],
    annotations: &[String],
    obs_header: &[String],
    observations: &[Row],
    ref_header: &[String],
    references: &[Row],
    cardinality: Cardinality,
) -> Result<Frame> {
    let table = |header: &[String], rows: &[Row], names: &[&str]| -> Result<Frame> {
        let positions = fields(header, names)?;
        Ok(Frame::from_columns(
            names
                .iter()
                .zip(positions)
                .map(|(&name, idx)| {
                    Column::text(
                        name,
                        rows.iter().map(move |row| {
                            (!row[idx].trim().is_empty()).then(|| row[idx].clone())
                        }),
                    )
                })
                .collect(),
            "Measured original",
        ))
    };
    let left = table(obs_header, observations, keys)?;
    let names = keys
        .iter()
        .copied()
        .chain(annotations.iter().map(String::as_str))
        .collect::<Vec<_>>();
    let right = table(ref_header, references, &names)?;
    let keys = strings(keys);
    require(
        left.join_key_tuples(&keys)
            .into_iter()
            .flatten()
            .collect::<HashSet<_>>()
            .len()
            == right.n_rows,
        "Original spectra and reference key sets differ",
    )?;
    let (joined, _) = join_tables(
        &left,
        &right,
        &keys,
        &keys,
        cardinality,
        Coverage::Complete,
        "original spectra",
        "original reference table",
    )
    .map_err(invalid)?;
    Ok(joined)
}

fn viikki(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut descriptions = records(file(files, "description.csv")?, 2)?;
    let mut projection = Projection::new(descriptor, strings(&["leaf", "bush_ID", "sample_id"]))?;
    require(projection.targets == ["species"], "Unknown Viikki targets")?;
    let (header, references) = table(&descriptions)?;
    let columns = fields(header, &["sample_ID", "bush_ID", "species"])?;
    let mut dictionary = HashSet::new();
    for row in references {
        let leaf = &row[columns[0]];
        let bush = &row[columns[1]];
        let species = &row[columns[2]];
        require(
            dictionary.insert(leaf)
                && leaf
                    .split_once('_')
                    .is_some_and(|(first, _)| first == species)
                && leaf
                    .rsplit_once('_')
                    .is_some_and(|(parent, _)| parent == bush),
            "Contradictory Viikki sample, bush or species code",
        )?;
    }
    for row in descriptions.iter_mut().skip(1) {
        row[columns[2]] = match row[columns[2]].as_str() {
            "C" => "Corylus avellana",
            "F" => "Frangula alnus",
            "L" => "Lonicera xylosteum",
            _ => return Err(invalid("Unknown Viikki species code")),
        }
        .to_owned();
    }
    let (header, references) = table(&descriptions)?;
    let annotation_columns = strings(&["bush_ID", "species"]);
    for name in [
        "spectra_R_adaxial",
        "spectra_T_adaxial",
        "spectra_T_abaxial",
        "spectra_R_abaxial",
    ] {
        let data = records(file(files, &format!("{name}.csv"))?, 2)?;
        let (raw, observations) = table(&data)?;
        require(raw[0] == "sample_ID", "Missing native Viikki leaf key")?;
        let joined = join_reference(
            &["sample_ID"],
            &annotation_columns,
            raw,
            observations,
            header,
            references,
            Cardinality::OneToOne,
        )?;
        let bushes = joined.str_column("bush_ID");
        let species = joined.str_column("species");
        projection.add(
            descriptor,
            name,
            &raw[1..],
            "wl",
            observations.iter().enumerate(),
            |(idx, row)| {
                let leaf = &row[0];
                Ok((
                    leaf.clone(),
                    row[1..].to_vec(),
                    strings(&[leaf, &bushes[idx], leaf, &species[idx]]),
                ))
            },
        )?;
    }
    projection.finish()
}

fn finland(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let trees = records(file(files, "sampled_tree_descriptions.csv")?, 0)?;
    let (header, references) = table(&trees)?;
    let mut projection = Projection::new(
        descriptor,
        strings(&["tree_ID", "segment", "measurement_ID", "measurement_key"]),
    )?;
    let annotations = projection
        .targets
        .iter()
        .filter(|name| *name != "tree_species")
        .cloned()
        .collect::<Vec<_>>();
    let tree_columns = fields(
        header,
        &annotations.iter().map(String::as_str).collect::<Vec<_>>(),
    )?;
    let tree_id = fields(header, &["tree_ID"])?[0];
    require(
        references.len() == 21
            && references
                .iter()
                .map(|row| &row[tree_id])
                .collect::<HashSet<_>>()
                .len()
                == 21,
        "Invalid Finland tree reference identities",
    )?;
    for row in references {
        for &idx in &tree_columns {
            number(&row[idx])?;
        }
    }
    for name in [
        "integrating_sphere_spectral_measurements",
        "contact_probe_spectral_measurements",
    ] {
        let data = records(file(files, &format!("{name}.csv"))?, 0)?;
        let (raw, observations) = table(&data)?;
        let positions = fields(
            raw,
            &["tree_ID", "sample_ID", "measurement_ID", "tree_species"],
        )?;
        require(
            positions.iter().all(|position| *position < 4),
            "Unexpected Finland observation headers",
        )?;
        let joined = join_reference(
            &["tree_ID", "tree_species"],
            &annotations,
            raw,
            observations,
            header,
            references,
            Cardinality::ManyToOne,
        )?;
        let targets = projection
            .targets
            .iter()
            .map(|name| joined.str_column(name))
            .collect::<Vec<_>>();
        projection.add(
            descriptor,
            name,
            &raw[4..],
            "wl",
            observations.iter().enumerate(),
            |(idx, row)| {
                let tree = &row[positions[0]];
                let segment = &row[positions[1]];
                let measure = &row[positions[2]];
                require(
                    [tree, segment, measure]
                        .iter()
                        .all(|field| !field.trim().is_empty()),
                    "Missing Finland measurement identity",
                )?;
                let id = format!("{name}:{tree}:{segment}:{measure}");
                let mut metadata = strings(&[tree, segment, measure, &id]);
                metadata.extend(targets.iter().map(|column| column[idx].clone()));
                Ok((id, row[4..].to_vec(), metadata))
            },
        )?;
    }
    projection.finish()
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    match Recipe::for_id(id).ok_or_else(|| Error::UnknownDataset(id.into()))? {
        recipe @ (Recipe::Cheese | Recipe::Chickpea | Recipe::Coffee) => {
            workbook(recipe, files, descriptor)
        }
        Recipe::Beverage => beverage(files, descriptor),
        Recipe::Formula => formula(files, descriptor),
        Recipe::SaltSpirit => salt_spirit(files, descriptor),
        Recipe::Viikki => viikki(files, descriptor),
        Recipe::Finland => finland(files, descriptor),
        Recipe::Understory { finnish } => understory(files, descriptor, finnish),
    }
}

fn understory(
    files: &[BrowserFile],
    descriptor: &Value,
    finnish: bool,
) -> Result<Vec<BrowserFile>> {
    let [file] = files else {
        return Err(invalid("Expected one understory workbook"));
    };
    let mut spectra = sheet(file, Some("Spectra"), None)?;
    let mut stands = sheet(file, Some("Stand_characteristics"), None)?;
    require(stands.len() >= 3, "Missing stand metadata header or rows")?;
    stands.remove(0);
    for row in &mut stands {
        require(row.len() >= 16, "Missing native stand metadata fields")?;
        row.truncate(16);
    }
    for table in [&mut spectra, &mut stands] {
        table.retain(|row| row.iter().any(|cell| !cell.trim().is_empty()));
    }

    let (header, _) = table(&stands)?;
    let stand_ref = fields(header, &["Stand nr"])?[0];
    let mut projection = Projection::new(
        descriptor,
        strings(&["Stand nr", "Position", "sample_id", "position_key"]),
    )?;
    let extra: Row = header
        .iter()
        .filter(|field| field.as_str() != "Stand nr" && !projection.targets.contains(field))
        .cloned()
        .collect();
    projection.metadata.extend(extra.iter().cloned());
    let annotations = [extra, projection.targets.clone()].concat();

    let (headers, _) = table(&spectra)?;
    require(
        headers
            .get(0..2)
            .is_some_and(|fields| fields == ["Stand nr", "Position"]),
        "Invalid understory spectral keys",
    )?;
    let key = |cell: &str| -> Result<String> {
        let value = number(cell)?;
        require(
            value.fract() == 0.0,
            "Invalid native stand or position number",
        )?;
        Ok(value.to_string())
    };
    for row in spectra.iter_mut().skip(1) {
        row[0] = key(&row[0])?;
        row[1] = key(&row[1])?;
        if finnish {
            for value in &mut row[2..] {
                if value == "NaN" {
                    value.clear();
                }
            }
        }
    }
    for row in stands.iter_mut().skip(1) {
        row[stand_ref] = key(&row[stand_ref])?;
    }
    let (header, observations) = table(&spectra)?;
    let (stand_header, references) = table(&stands)?;
    let coverage_names = [
        "Vascular plant",
        "Non-vascular plant",
        "Intact plant litter",
        "Decomposed plant litter",
        "Lichen",
    ];
    let coverage = fields(stand_header, &coverage_names)?;
    let all_targets = fields(
        stand_header,
        &projection
            .targets
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
    )?;
    for row in references {
        for &idx in &all_targets {
            number(&row[idx])?;
        }
        let sum = coverage
            .iter()
            .map(|&idx| number(&row[idx]))
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .sum::<f64>();
        require(
            (sum - 1.0).abs() <= 1.001e-5 && (!finnish || number(&row[coverage[3]])? == 0.0),
            "Invalid declared understory cover",
        )?;
    }

    let joined = join_reference(
        &["Stand nr"],
        &annotations,
        header,
        observations,
        stand_header,
        references,
        Cardinality::ManyToOne,
    )?;
    let labels = annotations
        .iter()
        .map(|column| joined.str_column(column))
        .collect::<Vec<_>>();
    let mut positions = HashMap::new();
    projection.add(
        descriptor,
        "Understory",
        &header[2..],
        "WL",
        observations.iter().enumerate(),
        |(idx, row)| {
            positions
                .entry(row[0].as_str())
                .or_insert_with(HashSet::new)
                .insert(row[1].as_str());
            let id = format!("{}:{}", row[0], row[1]);
            let mut annotation = strings(&[&row[0], &row[1], &id, &id]);
            annotation.extend(labels.iter().map(|col| col[idx].clone()));
            Ok((id, row[2..].to_vec(), annotation))
        },
    )?;
    require(
        positions.values().all(|points| points.len() == 15),
        "Incomplete understory transects",
    )?;
    projection.finish()
}

fn salt_spirit(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let [file] = files else {
        return Err(invalid("Expected one native Raman release archive"));
    };
    let mut archive = ZipArchive::new(Cursor::new(&file.bytes)).map_err(invalid)?;
    let mut projection = Projection::new(descriptor, strings(&["Label", "material", "reading"]))?;
    require(
        projection
            .targets
            .iter()
            .map(String::as_str)
            .collect::<HashSet<_>>()
            == HashSet::from(["salt_class", "spirit_vintage"]),
        "Invalid declared Raman product targets",
    )?;
    let salt = projection
        .targets
        .iter()
        .position(|target| target == "salt_class")
        .unwrap();
    let spirit = projection
        .targets
        .iter()
        .position(|target| target == "spirit_vintage")
        .unwrap();

    let mut kinds = HashSet::new();
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(invalid)?;
        let name = entry.name().map_err(invalid)?.into_owned();
        if !name.ends_with(".csv") {
            continue;
        }
        let path = Path::new(&name);
        require(
            entry.is_file()
                && !entry.is_symlink()
                && !name.contains(['\\', ':'])
                && path
                    .components()
                    .all(|part| matches!(part, Component::Normal(_))),
            "Invalid Raman archive member",
        )?;
        let label = if name.contains("salt") {
            "Salt"
        } else {
            "Spirit"
        };
        require(kinds.insert(label), "Duplicate Raman product block")?;
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).map_err(invalid)?;
        let data = records(&BrowserFile { name, bytes }, 0)?;
        let (header, data) = table(&data)?;
        require(header[0] == "Label", "Invalid Raman product code header")?;
        let mut classes = HashSet::new();
        projection.add(
            descriptor,
            label,
            &header[1..],
            "",
            data.iter().enumerate(),
            |(idx, row)| {
                let code = row[0].as_str();
                classes.insert(code);
                let id = format!("{label}:{}", idx + 2);
                let mut annotation = strings(&[code, label, &id]);
                let (idx, value) = match (label, code) {
                    ("Salt", "0") => (salt, "Salt 0"),
                    ("Salt", "1") => (salt, "Salt 1"),
                    ("Spirit", "0") => (spirit, "5-year"),
                    ("Spirit", "1") => (spirit, "26-year"),
                    _ => return Err(invalid("Invalid Raman product code")),
                };
                annotation.resize(5, String::new());
                annotation[3 + idx] = value.into();
                Ok((id, row[1..].to_vec(), annotation))
            },
        )?;
        require(classes.len() == 2, "Incomplete Raman product classes")?;
    }
    require(kinds.len() == 2, "Missing Raman product block")?;
    projection.finish()
}

/// The author export contains pixels with exactly the same signal under multiple
/// labels. Keep their shared sample ID and clear only the conflicting responses.
fn beverage(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let [file] = files else {
        return Err(invalid("Expected one beverage pixel table"));
    };
    let mut grid = records(file, 0)?;
    let (header, data) = table(&grid)?;
    let width = 204;
    require(
        header.len() == width + 2
            && header[width..] == ["class label", "Time"]
            && header[..width]
                .iter()
                .enumerate()
                .all(|(i, h)| h == &format!("Band_{}", i + 1)),
        "Unexpected beverage pixel layout",
    )?;
    let mut projection = Projection::new(descriptor, strings(&["sample_id"]))?;
    let order = fields(
        &strings(&["beverage_code", "time_code"]),
        &projection
            .targets
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
    )?;
    let mut first = HashMap::new();
    let mut keys = Vec::with_capacity(data.len());
    let mut shared: HashMap<usize, [bool; 2]> = HashMap::new();
    for (index, row) in data.iter().enumerate() {
        let bits = row[..width]
            .iter()
            .map(|value| {
                if value.is_empty() {
                    Ok(f64::NAN.to_bits())
                } else {
                    number(value).map(f64::to_bits)
                }
            })
            .collect::<Result<Vec<_>>>()?;
        let key = *first.entry(bits).or_insert(index);
        keys.push(key);
        if key != index {
            let conflict = shared.entry(key).or_default();
            for (j, mask) in conflict.iter_mut().enumerate() {
                *mask |= row[width + j] != data[key][width + j];
            }
        }
    }
    drop(first);
    let axis = std::mem::take(&mut grid[0]);
    projection.add(
        descriptor,
        "pixels",
        &axis[..width],
        "Band_",
        grid.into_iter().skip(1).enumerate(),
        |(index, mut row)| {
            let key = keys[index];
            let sample = if shared.contains_key(&key) {
                format!("shared_{}", key + 2)
            } else {
                format!("class_{}_time_{}", row[width], row[width + 1])
            };
            let mut labels = vec![sample];
            for &j in &order {
                labels.push(if shared.get(&key).is_some_and(|mask| mask[j]) {
                    String::new()
                } else {
                    row[width + j].clone()
                });
            }
            row.truncate(width);
            Ok((format!("row_{}", index + 2), row, labels))
        },
    )?;
    projection.finish()
}
