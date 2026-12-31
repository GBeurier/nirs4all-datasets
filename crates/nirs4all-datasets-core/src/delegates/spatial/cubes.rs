// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use std::path::Path;

use nirs4all_formats::{read_arrays, ArrayValues, CubeWindow, EnviScene, FileArray};
use regex::Regex;

use super::*;

struct Cube<'a> {
    scene: EnviScene<Cursor<&'a [u8]>>,
    axis: Vec<f64>,
    shape: [usize; 3],
}

impl<'a> Cube<'a> {
    fn new(
        header: &[u8],
        binary: &'a [u8],
        name: &str,
        interleave: &str,
        data_type: &str,
    ) -> Result<Self> {
        let header_text = String::from_utf8_lossy(header);
        let fields: HashMap<_, _> = header_text
            .lines()
            .filter_map(|line| {
                let (key, value) = line.split_once('=')?;
                Some((
                    key.trim().to_ascii_lowercase(),
                    value.trim().to_ascii_lowercase(),
                ))
            })
            .collect();
        let correct =
            |name: &str, value: &str| fields.get(name).is_some_and(|field| field == value);
        validate(
            correct("interleave", interleave)
                && correct("data type", data_type)
                && correct("header offset", "0")
                && fields.get("byte order").is_none_or(|value| value == "0"),
            "Unexpected ENVI cube layout",
        )?;
        // Venere labels this otherwise standard BIL layout simply "ENVI".
        // Admit the reviewed alias before handing the cube to the Formats decoder.
        let normalized;
        let header = if name == "venere.raw" && correct("file type", "envi") {
            normalized = header_text
                .lines()
                .map(|line| {
                    if line
                        .split_once('=')
                        .is_some_and(|(key, _)| key.trim().eq_ignore_ascii_case("file type"))
                    {
                        "file type = ENVI Standard"
                    } else {
                        line
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            normalized.as_bytes()
        } else {
            header
        };
        let scene = EnviScene::new(
            Path::new(&format!("{name}.hdr")),
            header,
            Path::new(name),
            Cursor::new(binary),
        )
        .map_err(invalid)?;
        let axis = scene
            .calibration()
            .map_err(invalid)?
            .wavelength
            .clone()
            .ok_or_else(|| invalid("Missing ENVI wavelength axis"))?;
        let shape = scene.shape();
        let expected = shape.iter().try_fold(
            if data_type == "12" { 2_usize } else { 4 },
            |size, value| size.checked_mul(*value),
        );
        validate(
            expected == Some(binary.len()) && axis.len() == shape[2],
            "Incorrect ENVI binary extent",
        )?;
        Ok(Self { scene, axis, shape })
    }

    fn windows(&mut self, mut take: impl FnMut(usize, &[f64]) -> Result<()>) -> Result<()> {
        let [rows, cols, bands] = self.shape;
        for start in (0..rows).step_by(16) {
            let end = (start + 16).min(rows);
            let record = self
                .scene
                .read_window(CubeWindow::new(start, Some(end), 0, None))
                .map_err(invalid)?;
            let signal = record
                .signals
                .into_values()
                .next()
                .ok_or_else(|| invalid("Missing ENVI signal"))?;
            let stride = cols * bands;
            validate(
                signal.values.len() == (end - start) * stride,
                "Unexpected ENVI window extent",
            )?;
            for (index, line) in signal.values.chunks_exact(stride).enumerate() {
                validate(
                    line.iter().all(|value| value.is_finite()),
                    "Non-finite ENVI raw sample",
                )?;
                take(start + index, line)?;
            }
        }
        Ok(())
    }
}

fn line_means(line: &[f64], bands: usize) -> Vec<f64> {
    let count = line.len() / bands;
    let mut means = vec![0.; bands];
    for pixel in line.chunks_exact(bands) {
        for (total, value) in means.iter_mut().zip(pixel) {
            *total += value;
        }
    }
    for value in &mut means {
        *value /= count as f64;
    }
    means
}

fn panel(header: &[u8], data: &[u8], name: &str, device: &str) -> Result<Block> {
    let mut cube = Cube::new(header, data, name, "bil", "12")?;
    let bands = cube.shape[2];
    let mut rows = Vec::new();
    cube.windows(|line, raw| {
        let ordinal = line + 1;
        rows.push(Row {
            x: line_means(raw, bands),
            fields: vec![
                format!("{device}-{ordinal}"),
                ordinal.to_string(),
                device.into(),
            ],
        });
        Ok(())
    })?;
    make_block(
        device,
        cube.axis,
        rows,
        &["observation_id", "scan_line", "sample_id"],
        &[],
    )
}

pub(super) fn beehive(files: &[BrowserFile]) -> Result<Vec<Block>> {
    files
        .iter()
        .zip(["fx10", "fx17", "mwir", "swir"])
        .map(|(file, device)| {
            let mut zip = archive(&file.bytes)?;
            let names = member_names(&zip)?
                .into_iter()
                .filter(|name| name.ends_with(".raw"))
                .collect::<Vec<_>>();
            let mut chosen = names.iter().filter(|name| !name.contains("REF_"));
            let raw = chosen
                .next()
                .ok_or_else(|| invalid("Missing beehive panel recording"))?;
            validate(
                names.len() == 3 && chosen.next().is_none(),
                "Unexpected beehive panel references",
            )?;
            let header = member(&mut zip, &format!("{}.hdr", &raw[..raw.len() - 4]))?;
            let data = member(&mut zip, raw)?;
            panel(&header, &data, raw, device)
        })
        .collect()
}

pub(super) fn venere(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let raw = files
        .iter()
        .find(|file| file.name == "venere.raw")
        .ok_or_else(|| invalid("Missing Venere raw recording"))?;
    let hdr = files
        .iter()
        .find(|file| file.name == "venere.hdr")
        .ok_or_else(|| invalid("Missing Venere header"))?;
    Ok(vec![panel(&hdr.bytes, &raw.bytes, &raw.name, "venere")?])
}

pub(super) fn micro(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut zip = archive(&files[0].bytes)?;
    let header = member(&mut zip, "microplastic.hdr")?;
    let raw = member(&mut zip, "microplastic.dat")?;
    let mut cube = Cube::new(&header, &raw, "microplastic.dat", "bsq", "4")?;
    let [rows, columns, bands] = cube.shape;
    validate(
        (rows, columns) == (276, 295),
        "Unexpected microplastic scene geometry",
    )?;
    let mut rows = Vec::new();
    cube.windows(|line, raw| {
        rows.push(Row {
            x: line_means(raw, bands),
            fields: vec![format!("line-{line:03}"), "scene-1".into()],
        });
        Ok(())
    })?;
    Ok(vec![make_block(
        "ftir",
        cube.axis,
        rows,
        &["observation_id", "sample_id"],
        &[],
    )?])
}

fn array(file: &str, bytes: &[u8]) -> Result<Vec<FileArray>> {
    Ok(read_arrays(Path::new(file), bytes, u64::MAX)
        .map_err(invalid)?
        .arrays)
}

fn numbers(value: ArrayValues) -> Result<Vec<f64>> {
    match value {
        ArrayValues::Numbers(values) => Ok(values.values),
        _ => Err(invalid("Expected a numeric acquisition array")),
    }
}

pub(super) fn masks(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut zip = archive(&files[0].bytes)?;
    let mut names = member_names(&zip)?
        .into_iter()
        .filter(|name| name.ends_with(".npy") && !name.contains("__MACOSX"))
        .collect::<Vec<_>>();
    names.sort();
    validate(names.len() == 13, "Unexpected plastic mask scene count")?;
    let mut maps = Vec::new();
    let lookup = ["", "Styrene", "PA", "PC", "PP"];
    for name in names {
        let scene = name
            .rsplit('/')
            .nth(2)
            .ok_or_else(|| invalid("Missing plastic mask scene"))?;
        if scene == "mix" {
            continue;
        }
        let mut matrices = array(&name, &member(&mut zip, &name)?)?;
        validate(matrices.len() == 1, "Expected one NumPy mask array")?;
        let matrix = matrices.remove(0);
        validate(
            matrix.shape.len() == 2 && matrix.shape[0] == 640,
            "Unexpected mask geometry",
        )?;
        let mut count = 0;
        let code = lookup
            .iter()
            .position(|label| *label == scene && !label.is_empty())
            .ok_or_else(|| invalid("Unknown mask polymer"))?;
        let mask = numbers(matrix.values.map_err(invalid)?)?
            .into_iter()
            .map(|value| {
                validate(
                    value == 0. || value == code as f64,
                    "Unexpected polymer mask code",
                )?;
                count += usize::from(value != 0.);
                Ok(value != 0.)
            })
            .collect::<Result<Vec<_>>>()?;
        validate(count > 0, "Empty polymer mask")?;
        let root = name
            .rsplit_once('/')
            .ok_or_else(|| invalid("Missing masked scene path"))?
            .0
            .to_string();
        maps.push((root, matrix.shape, mask, code, count));
    }
    ["FX50", "FENIX"]
        .into_iter()
        .map(|device| {
            let mut axis = Vec::new();
            let mut rows = Vec::new();
            for (scene, (root, shape, mask, code, count)) in maps.iter().enumerate() {
                let name = format!("{root}/{device}");
                let header = member(&mut zip, &format!("{name}.hdr"))?;
                let binaries = [format!("{name}.dat"), format!("{name}.img")];
                let mut selected = binaries
                    .iter()
                    .filter(|name| zip.index_for_name(name).is_some());
                let raw = selected
                    .next()
                    .ok_or_else(|| invalid("Missing polymer scene cube"))?;
                validate(selected.next().is_none(), "Multiple polymer scene cubes")?;
                let data = member(&mut zip, raw)?;
                let mut cube = Cube::new(&header, &data, raw, "bsq", "12")?;
                let [height, width, bands] = cube.shape;
                validate(
                    shape == &[height, width],
                    "Polymer mask and cube are not registered",
                )?;
                if axis.is_empty() {
                    axis = cube.axis.clone();
                } else {
                    validate(axis == cube.axis, "Inconsistent polymer cube grid")?;
                }
                let mut x = vec![0.; bands];
                cube.windows(|line, values| {
                    let pixels = &mask[line * width..(line + 1) * width];
                    for (pixel, &include) in values.chunks_exact(bands).zip(pixels) {
                        if include {
                            for (sum, &value) in x.iter_mut().zip(pixel) {
                                *sum += value;
                            }
                        }
                    }
                    Ok(())
                })?;
                for value in &mut x {
                    *value /= *count as f64;
                }
                let sample = format!("scene-{:02}", scene + 1);
                rows.push(Row {
                    x,
                    fields: vec![
                        format!("{sample}-mask-{code}"),
                        sample,
                        count.to_string(),
                        lookup[*code].into(),
                    ],
                });
            }
            make_block(
                device,
                axis,
                rows,
                &["observation_id", "sample_id", "pixel_count"],
                &["polymer"],
            )
        })
        .collect()
}

pub(super) fn ingots(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut zip = archive(&files[0].bytes)?;
    let name = (0..zip.len())
        .find_map(|index| {
            let member = zip.by_index_raw(index).ok()?;
            let name = member.name().ok()?;
            name.ends_with("label header included.txt")
                .then(|| name.into_owned())
        })
        .ok_or_else(|| invalid("Missing independent ingot pixel export"))?;
    let text = member(&mut zip, &name)?;
    let text = std::str::from_utf8(&text).map_err(invalid)?;
    let mut lines = text.lines();
    let header = lines
        .next()
        .ok_or_else(|| invalid("Missing ingot pixel coordinate labels"))?;
    let positions = Regex::new(r"Pos:(\d+), (\d+)").expect("ingot position");
    let pixels = positions
        .captures_iter(header)
        .map(|p| {
            Ok((
                p[1].parse::<usize>().map_err(invalid)?,
                p[2].parse::<usize>().map_err(invalid)?,
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    let exported = lines
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            line.split_ascii_whitespace()
                .map(finite)
                .collect::<Result<Vec<_>>>()
        })
        .collect::<Result<Vec<_>>>()?;
    validate(
        pixels.len() == 7
            && pixels
                .iter()
                .all(|&(column, row)| column < 640 && row < 666)
            && exported.len() == 512
            && exported.iter().all(|line| line.len() == 14),
        "Unexpected independent ingot pixel export",
    )?;
    let mut axis = Vec::new();
    let mut rows = Vec::new();
    for ingot in ["A1", "A3", "B1", "B3"] {
        let root = format!("{ingot}/newrawfile");
        let header = member(&mut zip, &format!("{root}.hdr"))?;
        let raw_name = format!("{root}.raw");
        let raw = member(&mut zip, &raw_name)?;
        let mut cube = Cube::new(&header, &raw, &raw_name, "bil", "12")?;
        validate(
            cube.shape == [666, 640, 512]
                && cube
                    .scene
                    .calibration()
                    .map_err(invalid)?
                    .wavelength_units
                    .as_deref()
                    == Some("nm"),
            "Unexpected ingot cube geometry or units",
        )?;
        if axis.is_empty() {
            axis = cube.axis.clone();
        } else {
            validate(axis == cube.axis, "Different ingot wavelength grids")?;
        }
        cube.windows(|line, values| {
            if ingot == "B3" {
                for (index, &(column, row)) in pixels.iter().enumerate() {
                    if line == row {
                        validate(
                            axis.iter().enumerate().all(|(band, &coordinate)| {
                                (exported[band][2 * index] - coordinate).abs() <= 0.0001
                                    && exported[band][2 * index + 1] == values[column * 512 + band]
                            }),
                            "B3 spectra disagree with the independent export",
                        )?;
                    }
                }
            }
            rows.push(Row {
                x: line_means(values, 512),
                fields: vec![
                    format!("{ingot}_{line:03}"),
                    ingot[..1].into(),
                    ingot.into(),
                    line.to_string(),
                ],
            });
            Ok(())
        })?;
    }
    Ok(vec![make_block(
        "ingots",
        axis,
        rows,
        &["observation_id", "sample_id", "acquisition", "scan_line"],
        &[],
    )?])
}

pub(super) fn stones(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let pattern =
        Regex::new(r"(?i)^(B|E|M|N|OB|S)([1-6])_(?:sat_?)?(100|90|75|50|25|Dry)(?:_MMap)?\.mat$")
            .expect("stone filename");
    let mut zip = archive(&files[0].bytes)?;
    let mut images = Vec::new();
    let mut images_seen = HashSet::new();
    let mut maps = HashMap::new();
    for index in 0..zip.len() {
        let member = zip.by_index_raw(index).map_err(invalid)?;
        let name = member.name().map_err(invalid)?.into_owned();
        if !name.ends_with(".mat") || name.contains("GroundTruth/") {
            continue;
        }
        let (parent, base) = name
            .rsplit_once('/')
            .ok_or_else(|| invalid("Missing stone state directory"))?;
        let parent = parent.rsplit('/').next().unwrap_or(parent);
        let parts = pattern
            .captures(base)
            .ok_or_else(|| invalid("Unexpected stone filename"))?;
        let size = parent
            .rsplit('_')
            .next()
            .unwrap_or(parent)
            .to_ascii_lowercase();
        let state = parts[3].to_ascii_lowercase();
        validate(
            matches!(size.as_str(), "big" | "small")
                && parent
                    .to_ascii_lowercase()
                    .starts_with(&format!("{state}_")),
            "Inconsistent stone specimen state",
        )?;
        let key = (
            size,
            parts[1].to_ascii_uppercase(),
            parts[2].to_string(),
            if state == "dry" { "0".into() } else { state },
        );
        if name.ends_with("_MMap.mat") {
            validate(maps.insert(key, name).is_none(), "Repeated stone mask")?;
        } else {
            validate(
                images_seen.insert(key.clone()),
                "Repeated stone acquisition",
            )?;
            images.push((key, name));
        }
    }
    validate(
        images.len() == 432 && maps.len() == images.len(),
        "Incomplete stone map collection",
    )?;
    let mut rows = Vec::new();
    let mut axis = Vec::new();
    for (key, name) in images {
        let mask_name = maps
            .get(&key)
            .ok_or_else(|| invalid("Missing stone image map"))?;
        let (size, material, repetition, state) = key;
        let mut arrays = array(&name, &member(&mut zip, &name)?)?;
        let cube = arrays
            .iter()
            .position(|value| value.name == "data")
            .ok_or_else(|| invalid("Missing stone image array"))?;
        let cube = arrays.swap_remove(cube);
        let wavelength = arrays
            .into_iter()
            .find(|value| value.name == "lambda")
            .ok_or_else(|| invalid("Missing stone wavelengths"))?;
        let wavelength = numbers(wavelength.values.map_err(invalid)?)?;
        validate(
            cube.shape.len() == 3 && wavelength.len() == 100 && cube.shape[2] == 100,
            "Unexpected stone image shape",
        )?;
        if axis.is_empty() {
            axis = wavelength;
        } else {
            validate(axis == wavelength, "Inconsistent stone image wavelengths")?;
        }
        let masks = array(mask_name, &member(&mut zip, mask_name)?)?;
        validate(masks.len() == 1, "Expected one stone mask array")?;
        let map_shape = masks[0].shape == cube.shape[..2];
        let raw = numbers(cube.values.map_err(invalid)?)?;
        validate(
            raw.iter().all(|value| value.is_finite()),
            "Non-finite stone reflectance",
        )?;
        rows.push(Row {
            x: line_means(&raw, 100),
            fields: vec![
                format!("image_{:03}", rows.len() + 1),
                format!("{material}{repetition}"),
                size,
                material,
                repetition,
                cube.shape[0].to_string(),
                cube.shape[1].to_string(),
                map_shape.to_string(),
                state,
            ],
        });
    }
    Ok(vec![make_block(
        "stone",
        axis,
        rows,
        &[
            "observation_id",
            "sample_id",
            "specimen_size",
            "material",
            "replicate",
            "rows",
            "columns",
            "map_shape_match",
        ],
        &["nominal_saturation_pct"],
    )?])
}
