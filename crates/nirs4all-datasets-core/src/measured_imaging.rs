// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Source image projections with explicitly declared regions and companion keys.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Cursor, Read, Seek};
use std::path::{Component, Path};

use nirs4all_formats::{
    CubeWindow, EnviByteOrder, EnviInterleave, EnviLayoutExpectation, EnviScene, EnviSceneOptions,
};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use serde_json::Value;
use zip::ZipArchive;

use crate::browser::BrowserFile;
use crate::measured_series::stem;
use crate::measured_simple::{fields, file, invalid, require, strings, table, Projection};
use crate::Result;

const PAPAYA_REFERENCE: &str = "hsi32_dataset_example files directory.csv";
const PAPAYA_ARCHIVE: &str = "tsbzfk5wzt-v1.zip";

pub(crate) fn supports(id: &str) -> bool {
    matches!(
        id,
        "papaya_snapscan_patch_means" | "marine_flights" | "cocoa_scenes"
    )
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    match id {
        "papaya_snapscan_patch_means" => {
            let csv = file(files, PAPAYA_REFERENCE)?;
            let raw = file(files, PAPAYA_ARCHIVE)?;
            let mut zip = ZipArchive::new(Cursor::new(raw.bytes.as_slice())).map_err(invalid)?;
            project_papaya_zip(&mut zip, &csv.bytes, descriptor)
        }
        "marine_flights" => marine(files, descriptor),
        "cocoa_scenes" => {
            let archive = file(files, "dataset.zip")?;
            let mut zip =
                ZipArchive::new(Cursor::new(archive.bytes.as_slice())).map_err(invalid)?;
            project_cocoa_zip(&mut zip, descriptor, None)
        }
        _ => Err(invalid("Unknown image projection")),
    }
}

fn inventory<R: Read + Seek>(zip: &mut ZipArchive<R>) -> Result<BTreeMap<String, usize>> {
    let mut names = BTreeMap::new();
    for index in 0..zip.len() {
        let member = zip.by_index(index).map_err(invalid)?;
        if member.is_dir() {
            continue;
        }
        let name = member.name().map_err(invalid)?.into_owned();
        require(
            member.is_file()
                && !member.is_symlink()
                && !name.contains(['\\', ':'])
                && Path::new(&name)
                    .components()
                    .all(|part| matches!(part, Component::Normal(_))),
            "Invalid image archive member",
        )?;
        require(
            names.insert(name, index).is_none(),
            "Duplicate image archive member",
        )?;
    }
    Ok(names)
}

fn member<R: Read + Seek>(zip: &mut ZipArchive<R>, index: usize, limit: u64) -> Result<Vec<u8>> {
    let mut entry = zip.by_index(index).map_err(invalid)?;
    let size = entry.size();
    require(size <= limit, "Unexpected image member size")?;
    let mut bytes = Vec::with_capacity(size as usize);
    (&mut entry)
        .take(size + 1)
        .read_to_end(&mut bytes)
        .map_err(invalid)?;
    require(
        bytes.len() as u64 == size,
        "Image archive member length mismatch",
    )?;
    Ok(bytes)
}

fn envi_options(interleave: EnviInterleave) -> EnviSceneOptions {
    EnviSceneOptions {
        expected_layout: Some(EnviLayoutExpectation {
            interleave,
            data_type: 4,
            byte_order: EnviByteOrder::Little,
            header_offset: 0,
            exact_length: true,
        }),
        ..EnviSceneOptions::default()
    }
}

/// Read one patch at a time from the seekable original ZIP64 container.
pub(crate) fn project_papaya_zip<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    csv: &[u8],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let rows = read_delimited_records(csv, ',', true, None).map_err(invalid)?;
    let (header, references) = table(&rows)?;
    let columns = fields(
        header,
        &[
            "Subregions",
            "Sample_ID",
            "Subregions_Img",
            "Label_6Class",
            "Header_Cropped",
        ],
    )?;
    let [subregion, sample, image, maturity, parent] = columns[..] else {
        return Err(invalid("Unexpected papaya reference schema"));
    };
    let mut refs = HashMap::new();
    for row in references {
        require(
            refs.insert(stem(&row[subregion])?, row).is_none(),
            "Duplicate papaya reference key",
        )?;
    }

    let names = inventory(zip)?;
    let mut images: HashSet<_> = names.keys().filter(|name| name.ends_with(".img")).collect();
    let options = envi_options(EnviInterleave::Bip);
    // The historical view declares a band index on this ENVI product.
    let axis = (1..=150).map(|band| band.to_string()).collect::<Vec<_>>();
    let mut projection = Projection::new(
        descriptor,
        strings(&["sample_id", "fruit_code", "parent_header"]),
    )?;
    projection.add(
        descriptor,
        "Patch means",
        &axis,
        "",
        names.iter().filter(|(name, _)| name.ends_with(".hdr")),
        |(name, &index)| {
            let key = stem(name)?;
            let data_name = format!("{}img", name.strip_suffix("hdr").unwrap());
            require(images.remove(&data_name), "Missing paired papaya image")?;
            let hdr = member(zip, index, 1 << 20)?;
            let bytes = member(zip, names[&data_name], 32 * 32 * 150 * 4)?;
            let mut scene = EnviScene::new_with_options(
                Path::new(name),
                &hdr,
                Path::new(&data_name),
                Cursor::new(bytes),
                &options,
            )
            .map_err(invalid)?;
            require(
                scene.shape() == [32, 32, 150],
                "Unexpected papaya patch dimensions",
            )?;
            let raw = scene
                .read_window(CubeWindow::new(0, None, 0, None))
                .map_err(invalid)?;
            let values = raw
                .signals
                .into_values()
                .next()
                .ok_or_else(|| invalid("Missing papaya patch signal"))?
                .values;
            require(values.len() == 32 * 32 * 150, "Incomplete papaya patch")?;
            let mut means = [0.0; 150];
            for pixel in values.chunks_exact(150) {
                for (sum, &value) in means.iter_mut().zip(pixel) {
                    *sum += value;
                }
            }
            let values = means.iter().map(|sum| (sum / 1024.0).to_string()).collect();
            let code = key
                .split('-')
                .nth(1)
                .filter(|code| !code.is_empty())
                .ok_or_else(|| invalid("Missing papaya fruit code"))?;
            let (class, source) = if let Some(row) = refs.remove(key) {
                require(
                    row[sample] == code && row[image] == format!("{key}.img"),
                    "Papaya reference and native specimen keys disagree",
                )?;
                (row[maturity].clone(), row[parent].clone())
            } else {
                (String::new(), String::new())
            };
            Ok((
                key.into(),
                values,
                vec![format!("code_{code}"), code.into(), source, class],
            ))
        },
    )?;
    require(
        refs.is_empty() && images.len() == 1,
        "Unexpected papaya reference or companion coverage",
    )?;
    projection.finish()
}

fn grayscale(bytes: &[u8]) -> Result<((u32, u32), Vec<u8>)> {
    let raster = nirs4all_formats::read_gray8_raster(bytes).map_err(invalid)?;
    Ok(((raster.width, raster.height), raster.pixels))
}

fn marine(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let axis: Vec<_> = (940..=1700).step_by(10).collect();
    let grid = axis.iter().map(u32::to_string).collect::<Vec<_>>();
    let mut projection = Projection::new(
        descriptor,
        strings(&["sample_id", "mask_pixels", "overlap_removed"]),
    )?;
    for campaign in ["Apr22", "7Feb24", "21Feb24"] {
        let mask_file = file(files, &format!("masks_{campaign}.zip"))?;
        let cube_file = file(files, &format!("cube_{campaign}.zip"))?;
        let mut masks =
            ZipArchive::new(Cursor::new(mask_file.bytes.as_slice())).map_err(invalid)?;
        let mut cube = ZipArchive::new(Cursor::new(cube_file.bytes.as_slice())).map_err(invalid)?;
        let mut geometry = None;
        let mut index_masks = Vec::new();
        let mut membership = Vec::<u8>::new();
        for (name, index) in inventory(&mut masks)? {
            if !matches!(
                name.as_bytes().get(..3),
                Some(b"01_" | b"02_" | b"03_" | b"05_" | b"06_")
            ) {
                continue;
            }
            let (size, values) = grayscale(&member(&mut masks, index, 256 << 20)?)?;
            let area = (size.0 as usize)
                .checked_mul(size.1 as usize)
                .ok_or_else(|| invalid("Flight mask geometry overflow"))?;
            require(
                geometry.is_none_or(|shape| shape == size) && area == values.len(),
                "Flight mask geometry differs",
            )?;
            geometry = Some(size);
            if membership.is_empty() {
                membership.resize(area, 0);
            }
            let indices = values
                .iter()
                .enumerate()
                .filter(|(_, value)| **value == 255)
                .map(|(i, _)| {
                    membership[i] = membership[i].saturating_add(1);
                    i
                })
                .collect::<Vec<_>>();
            require(!indices.is_empty(), "Empty flight mask")?;
            index_masks.push((stem(&name)?[3..].to_owned(), indices, 0));
        }
        require(index_masks.len() == 5, "Incomplete flight masks")?;
        for (_, indices, overlap) in &mut index_masks {
            let n = indices.len();
            indices.retain(|&i| membership[i] == 1);
            require(!indices.is_empty(), "Empty exclusive flight mask")?;
            *overlap = n - indices.len();
        }
        drop(membership);

        let mut channels = BTreeMap::new();
        for (name, index) in inventory(&mut cube)? {
            let basename = stem(&name)?;
            let wave = basename
                .get(basename.len().saturating_sub(4)..)
                .ok_or_else(|| invalid("Missing flight wavelength suffix"))?
                .parse::<u32>()
                .map_err(invalid)?;
            if wave < 940 {
                continue;
            }
            let (size, band) = grayscale(&member(&mut cube, index, 256 << 20)?)?;
            require(
                Some(size) == geometry
                    && (size.0 as usize).checked_mul(size.1 as usize) == Some(band.len()),
                "Flight cube and mask geometries differ",
            )?;
            let means = index_masks
                .iter()
                .map(|(_, indices, _)| {
                    let sum: u64 = indices.iter().map(|&i| u64::from(band[i])).sum();
                    (sum as f64 / indices.len() as f64).to_string()
                })
                .collect::<Vec<_>>();
            require(
                channels.insert(wave, means).is_none(),
                "Duplicate flight wavelength",
            )?;
        }
        require(
            channels.keys().copied().eq(axis.iter().copied()),
            "Incomplete flight axis",
        )?;
        projection.add(
            descriptor,
            &format!("flight_{campaign}"),
            &grid,
            "",
            index_masks.into_iter().enumerate(),
            |(row, (polymer, indices, overlap))| {
                let values = channels.values().map(|band| band[row].clone()).collect();
                Ok((
                    format!("{campaign}_{polymer}"),
                    values,
                    vec![
                        campaign.into(),
                        indices.len().to_string(),
                        overlap.to_string(),
                        polymer,
                    ],
                ))
            },
        )?;
    }
    projection.finish()
}

fn cocoa_bytes<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    names: &BTreeMap<String, usize>,
    path: &str,
    limit: u64,
) -> Result<Vec<u8>> {
    let index = names
        .get(path)
        .ok_or_else(|| invalid(format!("Missing cocoa member {path:?}")))?;
    member(zip, *index, limit)
}

#[derive(Clone, Copy)]
struct CocoaRegion {
    top: usize,
    bottom: usize,
    left: usize,
    right: usize,
}

impl CocoaRegion {
    fn count(self) -> usize {
        (self.bottom - self.top) * (self.right - self.left)
    }

    fn from_box(coords: &[f64], height: usize, width: usize) -> Result<Self> {
        let [x, y, w, h] = coords else {
            return Err(invalid("Expected a cocoa box with four coordinates"));
        };
        require(
            (0.0..=1.0).contains(x)
                && (0.0..=1.0).contains(y)
                && (0.0..=1.0).contains(w)
                && *w > 0.0
                && (0.0..=1.0).contains(h)
                && *h > 0.0,
            "Invalid cocoa box coordinates",
        )?;
        let (height, width) = (height as f64, width as f64);
        let region = Self {
            top: ((*y - *h / 4.0) * height).max(0.0) as usize,
            bottom: ((*y + *h / 4.0) * height).min(height) as usize,
            left: ((*x - *w / 4.0) * width).max(0.0) as usize,
            right: ((*x + *w / 4.0) * width).min(width) as usize,
        };
        require(
            region.top < region.bottom && region.left < region.right,
            "Empty cocoa box region",
        )?;
        Ok(region)
    }
}

fn cocoa_mean(
    windows: &[CocoaRegion],
    bands: usize,
    mut reduce: impl FnMut(CocoaRegion, &mut [f64]) -> Result<()>,
) -> Result<Vec<String>> {
    let mut scene = vec![0.0; bands];
    let mut window = vec![0.0; bands];
    require(!windows.is_empty(), "Missing cocoa box annotations")?;
    for &region in windows {
        window.fill(0.0);
        reduce(region, &mut window)?;
        for (total, &sum) in scene.iter_mut().zip(&window) {
            *total += sum / region.count() as f64;
        }
    }
    Ok(scene
        .iter()
        .map(|value| (value / windows.len() as f64).to_string())
        .collect())
}

fn cocoa_contiguous_means<T: Copy + Into<f64>>(
    values: &[T],
    shape: [usize; 3],
    windows: &[CocoaRegion],
) -> Result<Vec<String>> {
    let [height, width, bands] = shape;
    require(
        values.len() == height * width * bands,
        "Unexpected cocoa raster extent",
    )?;
    cocoa_mean(windows, bands, |window, sum| {
        for row in window.top..window.bottom {
            let start = (row * width + window.left) * bands;
            let end = (row * width + window.right) * bands;
            for pixel in values[start..end].chunks_exact(bands) {
                for (value, &sample) in sum.iter_mut().zip(pixel) {
                    *value += sample.into();
                }
            }
        }
        Ok(())
    })
}

fn cocoa_pixel_means<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    names: &BTreeMap<String, usize>,
    base: &str,
    camera: &str,
    shape: [usize; 3],
    axis: &[f64],
    windows: &[CocoaRegion],
) -> Result<Vec<String>> {
    let [height, width, bands] = shape;
    match camera {
        "specim_iq" => {
            let header_name = format!("{base}.hdr");
            let data_name = format!("{base}.dat");
            let header = cocoa_bytes(zip, names, &header_name, 16_000)?;
            let bytes = cocoa_bytes(zip, names, &data_name, (height * width * bands * 4) as u64)?;
            let mut scene = EnviScene::new_with_options(
                Path::new(&header_name),
                &header,
                Path::new(&data_name),
                Cursor::new(bytes),
                &EnviSceneOptions {
                    allow_bil_envi_alias: true,
                    ..envi_options(EnviInterleave::Bil)
                },
            )
            .map_err(invalid)?;
            require(
                scene.shape() == shape
                    && scene.calibration().map_err(invalid)?.wavelength.as_deref() == Some(axis),
                "Cocoa ENVI dimensions or wavelengths differ",
            )?;
            cocoa_mean(windows, bands, |window, sum| {
                let region = scene
                    .read_window(CubeWindow::new(
                        window.top,
                        Some(window.bottom),
                        window.left,
                        Some(window.right),
                    ))
                    .map_err(invalid)?;
                let signal = region
                    .signals
                    .into_values()
                    .next()
                    .ok_or_else(|| invalid("Missing cocoa ENVI signal"))?;
                require(
                    signal.values.len() == window.count() * bands,
                    "Unexpected cocoa ENVI window extent",
                )?;
                for pixel in signal.values.chunks_exact(bands) {
                    for (total, &sample) in sum.iter_mut().zip(pixel) {
                        *total += sample;
                    }
                }
                Ok(())
            })
        }
        "toucan" => {
            let name = format!("{base}.npy");
            let bytes = cocoa_bytes(
                zip,
                names,
                &name,
                (height * width * bands * 4) as u64 + 4096,
            )?;
            let arrays = nirs4all_formats::read_arrays(
                Path::new(&name),
                &bytes,
                (height * width * bands * 8) as u64,
            )
            .map_err(invalid)?;
            let [cube] = arrays.arrays.as_slice() else {
                return Err(invalid("Expected one Toucan array"));
            };
            let nirs4all_formats::ArrayValues::Numbers(samples) =
                cube.values.as_ref().map_err(invalid)?
            else {
                return Err(invalid("Expected a numeric Toucan cube"));
            };
            require(
                cube.shape == shape
                    && samples.kind == nirs4all_formats::NumberKind::Float
                    && samples.item_size == Some(4),
                "Unexpected Toucan dimensions or sample type",
            )?;
            cocoa_contiguous_means(&samples.values, shape, windows)
        }
        "ultris_sr5" => {
            let bytes = cocoa_bytes(zip, names, &format!("{base}.tiff"), 10_000_000)?;
            let image = nirs4all_formats::read_cubert_tiff(&bytes).map_err(invalid)?;
            require(
                image.width == width && image.height == height && image.wavelength_nm == axis,
                "Cocoa Cubert dimensions or wavelengths differ",
            )?;
            cocoa_contiguous_means(&image.pixels, shape, windows)
        }
        _ => Err(invalid("Unknown cocoa camera")),
    }
}

/// Read one cocoa cube at a time from the seekable original ZIP64 container.
pub(crate) fn project_cocoa_zip<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    descriptor: &Value,
    source: Option<&str>,
) -> Result<Vec<BrowserFile>> {
    use crate::measured_simple::number;

    let names = inventory(zip)?;
    let campaign: Value = serde_json::from_slice(&cocoa_bytes(
        zip,
        &names,
        "resources/metadata/campaign_metadata.json",
        1 << 20,
    )?)
    .map_err(invalid)?;
    let cameras: Vec<Value> = serde_json::from_slice(&cocoa_bytes(
        zip,
        &names,
        "resources/metadata/cameras.json",
        1 << 20,
    )?)
    .map_err(invalid)?;
    let scenes = campaign["scenes"]
        .as_array()
        .ok_or_else(|| invalid("Missing cocoa campaign scenes"))?
        .iter()
        .map(|row| {
            row.as_u64()
                .ok_or_else(|| invalid("Invalid cocoa scene key"))
        })
        .collect::<Result<Vec<_>>>()?;
    let camera_codes: HashSet<_> = campaign["cameras"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let expected = [
        ("specim_iq", [512, 512, 204]),
        ("toucan", [2048, 2048, 10]),
        ("ultris_sr5", [275, 290, 51]),
    ];
    require(
        camera_codes.len() == expected.len() + 1
            && camera_codes.contains("eos_m50")
            && cameras.len() == camera_codes.len()
            && expected.iter().all(|(name, _)| camera_codes.contains(name)),
        "Unexpected cocoa camera inventory",
    )?;
    let targets = descriptor["variables"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|field| field["role"] == "target")
        .filter_map(|field| field["name"].as_str())
        .collect::<Vec<_>>();
    let refs = read_delimited_records(
        &cocoa_bytes(zip, &names, "resources/physicochemical.csv", 1 << 20)?,
        ',',
        true,
        None,
    )
    .map_err(invalid)?;
    let (header, references) = table(&refs)?;
    let scene_column = fields(header, &["scenes"])?[0];
    let target_columns = fields(header, &targets)?;
    let mut by_scene = HashMap::new();
    for row in references {
        let key = row[scene_column].parse::<u64>().map_err(invalid)?;
        require(
            by_scene.insert(key, row).is_none(),
            "Duplicate cocoa reference scene",
        )?;
    }
    require(
        scenes.len() == by_scene.len()
            && scenes.iter().copied().collect::<HashSet<_>>().len() == scenes.len()
            && scenes.iter().all(|scene| by_scene.contains_key(scene)),
        "Cocoa campaign and physicochemical scene keys differ",
    )?;
    let mut projection = Projection::new(
        descriptor,
        strings(&[
            "sample_id",
            "state",
            "annotation_member",
            "annotation_sha256",
            "box_count",
            "pixel_visits",
            "label_0_count",
            "label_1_count",
            "label_2_count",
        ]),
    )?;
    let selected = source
        .map(|key| {
            descriptor["sources"]
                .as_array()
                .unwrap()
                .iter()
                .find(|block| block["source_id"] == key)
                .and_then(|block| block["name"].as_str())
                .ok_or_else(|| invalid("Unknown cocoa source"))
        })
        .transpose()?;
    for (camera, shape) in expected {
        let metadata = cameras
            .iter()
            .find(|row| row["name"] == camera && row["type"] == "hyperspectral")
            .ok_or_else(|| invalid("Missing cocoa camera metadata"))?;
        require(
            metadata["image_shape"] == serde_json::json!(shape),
            "Unexpected cocoa camera dimensions",
        )?;
        let axis_name = format!("resources/wavelengths/{camera}.csv");
        let axis_rows = read_delimited_records(
            &cocoa_bytes(zip, &names, &axis_name, 16_000)?,
            ',',
            true,
            None,
        )
        .map_err(invalid)?;
        let (_, bands) = table(&axis_rows)?;
        let axis = bands
            .iter()
            .map(|row| {
                require(row.len() == 1, "Expected one wavelength per row")?;
                number(&row[0])
            })
            .collect::<Result<Vec<_>>>()?;
        require(axis.len() == shape[2], "Unexpected cocoa wavelength count")?;
        let labels = axis.iter().map(f64::to_string).collect::<Vec<_>>();
        for state in ["closed", "open"] {
            if selected.is_some_and(|name| name != format!("{camera}_{state}")) {
                continue;
            }
            projection.add(
                descriptor,
                &format!("{camera}_{state}"),
                &labels,
                "",
                &scenes,
                |&scene| {
                    let sample = format!("scene_{scene:02}");
                    let root = format!("scenes/{sample}/{camera}");
                    let annotation = format!("{root}/annotations_{state}.txt");
                    let raw = cocoa_bytes(zip, &names, &annotation, 100_000)?;
                    let text = std::str::from_utf8(&raw).map_err(invalid)?;
                    let mut windows = Vec::new();
                    let mut counts = [0usize; 3];
                    for line in text.lines().filter(|line| !line.trim().is_empty()) {
                        let values = line
                            .split_whitespace()
                            .map(number)
                            .collect::<Result<Vec<_>>>()?;
                        let (class, coords) = values
                            .split_first()
                            .ok_or_else(|| invalid("Empty cocoa box annotation"))?;
                        require(matches!(*class, 0.0 | 1.0 | 2.0), "Invalid cocoa box label")?;
                        counts[*class as usize] += 1;
                        windows.push(CocoaRegion::from_box(coords, shape[0], shape[1])?);
                    }
                    let means = cocoa_pixel_means(
                        zip,
                        &names,
                        &format!("{root}/hsi_{state}"),
                        camera,
                        shape,
                        &axis,
                        &windows,
                    )?;
                    let record = by_scene[&scene];
                    let mut fields = vec![
                        sample.clone(),
                        state.into(),
                        annotation,
                        crate::hash::sha256_hex_bytes(&raw),
                        windows.len().to_string(),
                        windows
                            .iter()
                            .map(|roi| roi.count())
                            .sum::<usize>()
                            .to_string(),
                    ];
                    fields.extend(counts.iter().map(usize::to_string));
                    fields.extend(target_columns.iter().map(|&i| record[i].clone()));
                    Ok((format!("{camera}_{state}_{sample}"), means, fields))
                },
            )?;
        }
    }
    projection.finish()
}
