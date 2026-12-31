// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Central ROI observations from the two original MATLAB HDF5 archives.

use std::collections::{HashMap, HashSet};
use std::ops::Add;

use hdf5_reader::{
    reference::read_object_references, Dataset, Datatype, ReferenceType, SliceInfo, SliceInfoElem,
};

use super::{invalid, Block, BrowserFile, Column, Result};

const ID: &str = "s0046";
const BANDS: u64 = 288;
const ROI_PIXELS: usize = 281 * 301;
const COLUMNS: [&str; 9] = [
    "observation_id",
    "sample_id",
    "source_id",
    "file",
    "group_id",
    "position",
    "finite",
    "nonpositive",
    "suffix",
];

pub(super) fn supports(id: &str) -> bool {
    id.eq_ignore_ascii_case(ID) || id == "new_dec26_s0046"
}

struct Sample {
    fungus: String,
    tube: String,
    position: String,
    mass_loss: String,
}

fn targets(file: &BrowserFile) -> Result<HashMap<String, Sample>> {
    let mut csv = csv::ReaderBuilder::new()
        .delimiter(b';')
        .from_reader(file.bytes.as_slice());
    let headers = csv.headers().map_err(invalid)?;
    let fields = ["Sample ID", "Fungus", "Tube", "Position", "Mass loss (%)"]
        .map(|column| {
            headers
                .iter()
                .position(|label| label == column)
                .ok_or_else(|| invalid(format!("Missing wood field {column}")))
        })
        .into_iter()
        .collect::<Result<Vec<_>>>()?;
    let mut samples = HashMap::new();
    let mut negatives = 0;
    for record in csv.records() {
        let record = record.map_err(invalid)?;
        let mass_loss = &record[fields[4]];
        let mass = mass_loss.parse::<f64>().map_err(invalid)?;
        if !mass.is_finite() {
            return Err(invalid("Non-finite wood mass loss"));
        }
        negatives += usize::from(mass < 0.);
        let sample = Sample {
            fungus: record[fields[1]].replace('.', ""),
            tube: record[fields[2]].into(),
            position: record[fields[3]].into(),
            mass_loss: mass_loss.into(),
        };
        if samples.insert(record[fields[0]].into(), sample).is_some() {
            return Err(invalid("Repeated wood reference sample"));
        }
    }
    if samples.len() != 70 || negatives != 14 {
        return Err(invalid("Unexpected wood reference population"));
    }
    Ok(samples)
}

fn source_label(dataset: &Dataset) -> Result<String> {
    let bytes = match dataset.dtype() {
        Datatype::FixedPoint {
            size: 1,
            signed: false,
            ..
        } => dataset
            .read_array::<u8>()
            .map_err(invalid)?
            .iter()
            .copied()
            .collect(),
        Datatype::FixedPoint {
            size: 2,
            signed: false,
            ..
        } => dataset
            .read_array::<u16>()
            .map_err(invalid)?
            .iter()
            .map(|&code| u8::try_from(code).map_err(invalid))
            .collect::<Result<Vec<_>>>()?,
        _ => return Err(invalid("Unexpected MATLAB specimen label type")),
    };
    String::from_utf8(bytes).map_err(invalid)
}

struct Region {
    means: Vec<f64>,
    finite: usize,
    nonpositive: usize,
    integer: bool,
}

// Match the historical floating accumulator grouping within each contiguous
// spectral plane, including single-precision accumulation for f32 pixels.
fn pairwise<T: Copy + Add<Output = T>>(values: &[T], zero: T) -> T {
    match values.len() {
        0..=7 => values.iter().copied().fold(zero, Add::add),
        8..=128 => {
            let mut chunks = values.chunks_exact(8);
            let mut lane = [zero; 8];
            lane.copy_from_slice(chunks.next().expect("at least one tile"));
            for chunk in chunks.by_ref() {
                for (sum, &value) in lane.iter_mut().zip(chunk) {
                    *sum = *sum + value;
                }
            }
            let sum = ((lane[0] + lane[1]) + (lane[2] + lane[3]))
                + ((lane[4] + lane[5]) + (lane[6] + lane[7]));
            chunks.remainder().iter().copied().fold(sum, Add::add)
        }
        n => {
            let middle = (n / 2) / 8 * 8;
            pairwise(&values[..middle], zero) + pairwise(&values[middle..], zero)
        }
    }
}

fn region(dataset: &Dataset) -> Result<Region> {
    if dataset.shape() != [BANDS, 384, 551] {
        return Err(invalid("Unexpected wood hyperspectral cube extent"));
    }
    let mut output = Region {
        means: Vec::with_capacity(BANDS as usize),
        finite: 0,
        nonpositive: 0,
        integer: true,
    };
    let chunk = dataset
        .chunks()
        .and_then(|shape| shape.first().copied())
        .unwrap_or(16);
    let stride = chunk.clamp(1, 32) as usize;
    for start in (0..BANDS).step_by(stride) {
        let selection = SliceInfo {
            selections: vec![
                SliceInfoElem::Slice {
                    start,
                    end: (start + stride as u64).min(BANDS),
                    step: 1,
                },
                SliceInfoElem::Slice {
                    start: 51,
                    end: 332,
                    step: 1,
                },
                SliceInfoElem::Slice {
                    start: 125,
                    end: 426,
                    step: 1,
                },
            ],
        };
        macro_rules! read_pixels {
            ($type:ty, $accumulator:ty) => {{
                let data = dataset.read_slice::<$type>(&selection).map_err(invalid)?;
                let values = data
                    .as_slice()
                    .ok_or_else(|| invalid("Unexpected wood ROI memory layout"))?;
                let mut adjusted = Vec::<$accumulator>::with_capacity(ROI_PIXELS);
                for band in values.chunks_exact(ROI_PIXELS) {
                    adjusted.clear();
                    let mut count = 0;
                    for &value in band {
                        let value = value as $accumulator;
                        output.finite += usize::from(value.is_finite());
                        output.nonpositive += usize::from(value <= 0.);
                        output.integer &= value.fract() == 0.;
                        count += usize::from(!value.is_nan());
                        adjusted.push(if value.is_nan() { 0. } else { value });
                    }
                    let average = pairwise(&adjusted, -0.) / count as $accumulator;
                    let average: f64 = average.into();
                    if !average.is_finite() {
                        return Err(invalid("Non-finite wood ROI plane mean"));
                    }
                    output.means.push(average);
                }
            }};
        }
        match dataset.dtype() {
            Datatype::FloatingPoint { size: 4, .. } => read_pixels!(f32, f32),
            Datatype::FloatingPoint { size: 8, .. } => read_pixels!(f64, f64),
            Datatype::FixedPoint {
                size: 1,
                signed: false,
                ..
            } => read_pixels!(u8, f64),
            Datatype::FixedPoint {
                size: 1,
                signed: true,
                ..
            } => read_pixels!(i8, f64),
            Datatype::FixedPoint {
                size: 2,
                signed: false,
                ..
            } => read_pixels!(u16, f64),
            Datatype::FixedPoint {
                size: 2,
                signed: true,
                ..
            } => read_pixels!(i16, f64),
            Datatype::FixedPoint {
                size: 4,
                signed: false,
                ..
            } => read_pixels!(u32, f64),
            Datatype::FixedPoint {
                size: 4,
                signed: true,
                ..
            } => read_pixels!(i32, f64),
            _ => return Err(invalid("Unsupported source wood pixel type")),
        }
    }
    if output.means.len() != BANDS as usize {
        return Err(invalid("Incomplete wood hyperspectral cube"));
    }
    Ok(output)
}

pub(super) fn project_source(files: &[BrowserFile], index: usize) -> Result<Block> {
    let [reference, first, second] = files else {
        return Err(invalid(
            "Expected the wood reference and both MATLAB originals",
        ));
    };
    if first.name != "C puteana.mat" || second.name != "R placenta.mat" {
        return Err(invalid("Unexpected wood MATLAB resource order"));
    }
    let samples = targets(reference)?;
    let mut seen = HashSet::new();
    let mut groups = HashSet::new();
    let name = ["reflectance", "unscaled"][index];
    let mut block = Block {
        name: format!("S0046/{name}"),
        axis: (0..BANDS).map(|value| value as f64).collect(),
        x: Vec::new(),
        metadata: COLUMNS
            .into_iter()
            .chain(["scale"])
            .map(|name| (name.into(), Vec::new()))
            .collect::<Vec<Column>>(),
        targets: vec![("mass_loss_percent".into(), Vec::new())],
    };
    let mut counts = [0usize; 2];
    for file in [first, second] {
        let fungus = file.name.trim_end_matches(".mat");
        let archive = nirs4all_formats::open_hdf5_bytes(&file.bytes).map_err(invalid)?;
        let original = archive.dataset("dataset").map_err(invalid)?;
        let [2, width] = original.shape() else {
            return Err(invalid("Incorrect MATLAB cell array shape"));
        };
        let width = usize::try_from(*width).map_err(invalid)?;
        let Datatype::Reference {
            ref_type: ReferenceType::Object,
            size,
        } = original.dtype()
        else {
            return Err(invalid(
                "Expected MATLAB hardware-label and cube object references",
            ));
        };
        let reference_size = *size;
        let refs =
            read_object_references(&original.read_raw_bytes().map_err(invalid)?, reference_size)
                .map_err(invalid)?;
        if refs.len() != width * 2 {
            return Err(invalid("Incorrect MATLAB source references"));
        }
        let datasets: HashMap<_, _> = archive
            .group("#refs#")
            .map_err(invalid)?
            .datasets()
            .map_err(invalid)?
            .into_iter()
            .map(|dataset| (dataset.address(), dataset))
            .collect();
        for (&source, &cube) in refs[..width].iter().zip(&refs[width..]) {
            let source = datasets
                .get(&source)
                .ok_or_else(|| invalid("Missing referenced wood label"))?;
            let raw = source_label(source)?;
            let id = raw.trim_end_matches("_1").replace("CP0", "CP");
            let sample = samples
                .get(&id)
                .ok_or_else(|| invalid("Missing paired mass loss"))?;
            if sample.fungus != fungus || !seen.insert(id.clone()) {
                return Err(invalid("Unexpected wood observation pairing"));
            }
            let group = format!(
                "{}_{}",
                id.get(..5)
                    .ok_or_else(|| invalid("Short wood specimen code"))?,
                sample.tube
            );
            groups.insert(group.clone());
            let cube = datasets
                .get(&cube)
                .ok_or_else(|| invalid("Missing referenced wood cube"))?;
            let unscaled = id
                .strip_prefix("HF_CP")
                .and_then(|value| value.parse::<u8>().ok())
                .is_some_and(|value| (78..=84).contains(&value));
            counts[usize::from(unscaled)] += 1;
            if usize::from(unscaled) != index {
                continue;
            }
            let data = region(cube)?;
            if (unscaled && !data.integer)
                || (!unscaled && !data.means.iter().all(|&value| value > 0. && value < 2.))
            {
                return Err(invalid(
                    "Wood signal does not match the reviewed calibration partition",
                ));
            }
            let fields = [
                format!("X{}:{id}", index + 1),
                id,
                raw.clone(),
                file.name.clone(),
                group,
                sample.position.clone(),
                data.finite.to_string(),
                data.nonpositive.to_string(),
                u8::from(raw.ends_with("_1")).to_string(),
                if unscaled {
                    "unscaled_counts".into()
                } else {
                    "reflectance".into()
                },
            ];
            block.x.push(data.means);
            for ((_, column), value) in block.metadata.iter_mut().zip(fields) {
                column.push(value);
            }
            block.targets[0].1.push(sample.mass_loss.clone());
        }
    }
    if seen.len() != 70 || groups.len() != 10 || counts != [63, 7] {
        return Err(invalid("Unexpected wood calibration partition"));
    }
    Ok(block)
}
