// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use image::DynamicImage;
use regex::Regex;
use tiff::decoder::{Decoder, DecodingResult, Limits};

use super::*;

fn axis() -> Vec<u16> {
    (940..1350)
        .step_by(10)
        .chain((1460..1680).step_by(10))
        .collect()
}

fn grayscale(archive: &mut Archive<'_>, name: &str) -> Result<([u32; 2], Vec<u8>)> {
    let bytes = member(archive, name)?;
    match image::load_from_memory(&bytes).map_err(invalid)? {
        DynamicImage::ImageLuma8(image) => Ok(([image.width(), image.height()], image.into_raw())),
        DynamicImage::ImageRgb8(image) => {
            let shape = [image.width(), image.height()];
            let raw = image.into_raw();
            validate(
                raw.as_chunks::<3>()
                    .0
                    .iter()
                    .all(|pixel| pixel[0] == pixel[1] && pixel[1] == pixel[2]),
                "Expected a grayscale RGB palette",
            )?;
            Ok((shape, raw.into_iter().step_by(3).collect()))
        }
        _ => Err(invalid("Expected an eight-bit grayscale image")),
    }
}

fn update_marks(mark: &mut [u8], mask: &[u8], code: u8, exclude: bool) {
    for (marked, &encoded) in mark.iter_mut().zip(mask) {
        if encoded == 255 {
            *marked = if *marked == 0 && !exclude { code } else { 255 };
        }
    }
}

fn counts(mark: &[u8]) -> [u64; 256] {
    let mut count = [0; 256];
    for &code in mark {
        count[usize::from(code)] += 1;
    }
    count
}

fn means(mark: &[u8], image: &[u8], count: &[u64; 256]) -> [f64; 256] {
    let mut sums = [0_u64; 256];
    for (&code, &value) in mark.iter().zip(image) {
        sums[usize::from(code)] += u64::from(value);
    }
    std::array::from_fn(|code| {
        if count[code] == 0 {
            f64::NAN
        } else {
            sums[code] as f64 / count[code] as f64
        }
    })
}

pub(super) fn drone(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut zip = archive(&files[0].bytes)?;
    let names = member_names(&zip)?;
    let wavelength = axis();
    let band_path = Regex::new(r"^drone_cube/[^/]+_(\d{4})\.(jpg|bmp)$").expect("drone cube path");
    let mask_path =
        Regex::new(r"^masks/0[12356]_(PET|PE|PVC|PP|PS)\.(jpg|bmp)$").expect("drone mask path");
    let mut rows = Vec::new();
    for scene in [
        "Jan20a", "Jan20b", "Mar20", "Apr22", "7Feb24a", "7Feb24b", "21Feb24a", "21Feb24b",
    ] {
        let root = format!("Mendeley/{scene}/");
        let mut bands = HashMap::new();
        let mut masks = Vec::new();
        let mut labels = HashSet::new();
        for path in &names {
            let Some(part) = path.strip_prefix(&root) else {
                continue;
            };
            if let Some(band) = band_path.captures(part) {
                validate(
                    bands
                        .insert(band[1].parse::<u16>().map_err(invalid)?, path.as_str())
                        .is_none(),
                    "Repeated drone cube band",
                )?;
            }
            if let Some(region) = mask_path.captures(part) {
                let label = region.get(1).expect("mask label").as_str();
                validate(labels.insert(label), "Repeated drone polymer mask")?;
                masks.push((label, path));
            }
        }
        validate(
            bands.len() == 81
                && (900..=1700)
                    .step_by(10)
                    .all(|band| bands.contains_key(&band))
                && !masks.is_empty(),
            "Incomplete drone stack",
        )?;
        let (shape, first) = grayscale(&mut zip, bands[&940])?;
        let mut mark = vec![0_u8; first.len()];
        for (index, (_, path)) in masks.iter().enumerate() {
            let (mask_shape, mask) = grayscale(&mut zip, path)?;
            validate(mask_shape == shape, "Unregistered polymer masks")?;
            update_marks(&mut mark, &mask, index as u8 + 1, false);
        }
        let count = counts(&mark);
        let mut regions = Vec::new();
        for (index, (polymer, _)) in masks.iter().enumerate() {
            let code = index + 1;
            if count[code] != 0 {
                regions.push((
                    code,
                    Row {
                        x: Vec::with_capacity(wavelength.len()),
                        fields: vec![
                            format!("region_{:02}", rows.len() + regions.len() + 1),
                            scene.trim_end_matches(['a', 'b']).into(),
                            scene.into(),
                            count[code].to_string(),
                            (*polymer).into(),
                        ],
                    },
                ));
            }
        }
        for band in &wavelength {
            let (band_shape, image) = grayscale(&mut zip, bands[band])?;
            validate(band_shape == shape, "Unregistered polymer image layer")?;
            let mean = means(&mark, &image, &count);
            for (code, row) in &mut regions {
                row.x.push(mean[*code]);
            }
        }
        rows.extend(regions.into_iter().map(|(_, row)| row));
    }
    Ok(vec![make_block(
        "drone",
        wavelength.into_iter().map(f64::from).collect(),
        rows,
        &["observation_id", "sample_id", "scene", "pixels"],
        &["polymer"],
    )?])
}

pub(super) fn context(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let wavelength = axis();
    let roles = [(4, "white"), (7, "mixed"), (8, "other"), (9, "background")];
    let mut release = archive(&files[0].bytes)?;
    let mut rows = Vec::new();
    let mut total_pixels = 0;
    for scene in ["Mar20", "Apr22", "7Feb24a", "21Feb24a", "21Feb24b"] {
        let suffix = if scene == "21Feb24b" {
            format!("{scene}.zip")
        } else {
            format!("_{scene}.zip")
        };
        let raw_masks = member(&mut release, &format!("masks{suffix}"))?;
        let mut masks = archive(&raw_masks)?;
        let names = member_names(&masks)?;
        let masks_by_code: HashMap<_, _> = names
            .iter()
            .filter_map(|name| {
                name.get(..2)?
                    .parse::<u8>()
                    .ok()
                    .map(|code| (code, name.as_str()))
            })
            .collect();
        validate(
            (1..=9)
                .chain([12])
                .all(|code| masks_by_code.contains_key(&code)),
            "Missing context masks",
        )?;
        let (shape, first) = grayscale(&mut masks, masks_by_code[&1])?;
        let mut mark = vec![0; first.len()];
        for code in [1, 2, 3, 5, 6, 12, 4, 7, 8, 9] {
            let (mask_shape, mask) = grayscale(&mut masks, masks_by_code[&code])?;
            validate(mask_shape == shape, "Unregistered context masks")?;
            update_marks(
                &mut mark,
                &mask,
                code,
                !roles.iter().any(|(role, _)| *role == code),
            );
        }
        let count = counts(&mark);
        let mut regions = Vec::new();
        for (code, role) in roles {
            let size = count[usize::from(code)];
            if size == 0 {
                continue;
            }
            total_pixels += size;
            regions.push((
                usize::from(code),
                Row {
                    x: Vec::with_capacity(wavelength.len()),
                    fields: vec![
                        format!("{scene}_context_{code:02}"),
                        scene.trim_end_matches(['a', 'b']).into(),
                        scene.into(),
                        masks_by_code[&code].into(),
                        size.to_string(),
                        role.into(),
                    ],
                },
            ));
        }
        let raw_cube = member(&mut release, &format!("cube{suffix}"))?;
        let mut cube = archive(&raw_cube)?;
        let mut bands = HashMap::new();
        let names = member_names(&cube)?;
        for name in &names {
            let key = stem(name);
            let band: u16 = key
                .get(key.len().saturating_sub(4)..)
                .unwrap_or_default()
                .parse()
                .map_err(invalid)?;
            validate(
                bands.insert(band, name.as_str()).is_none(),
                "Repeated context band",
            )?;
        }
        validate(
            bands.len() == 81
                && (900..=1700)
                    .step_by(10)
                    .all(|band| bands.contains_key(&band)),
            "Incomplete context cube",
        )?;
        for &band in wavelength.iter().chain(&[1680, 1690, 1700]) {
            let (band_shape, image) = grayscale(&mut cube, bands[&band])?;
            validate(band_shape == shape, "Unregistered context image layer")?;
            let means = means(&mark, &image, &count);
            if band < 1680 {
                for (code, row) in &mut regions {
                    row.x.push(means[*code]);
                }
            } else {
                let available = image.iter().any(|&value| value != 0);
                for (code, row) in &mut regions {
                    row.fields.push(if available {
                        means[*code].to_string()
                    } else {
                        String::new()
                    });
                }
            }
        }
        rows.extend(regions.into_iter().map(|(_, mut row)| {
            let role = row.fields.remove(5);
            row.fields.push(role);
            row
        }));
    }
    validate(
        rows.len() == 16 && total_pixels == 56773919,
        "Unexpected context region support",
    )?;
    Ok(vec![make_block(
        "context",
        wavelength.into_iter().map(f64::from).collect(),
        rows,
        &[
            "observation_id",
            "sample_id",
            "scene",
            "mask_file",
            "pixels",
            "edge_1680_nm_dn",
            "edge_1690_nm_dn",
            "edge_1700_nm_dn",
        ],
        &["mask_role"],
    )?])
}

const HYPERION_BANDS: usize = 176;

fn tiff_payload(decoder: &mut Decoder<Cursor<&[u8]>>) -> Result<DecodingResult> {
    let mut values = DecodingResult::U8(Vec::new());
    let layout = decoder.read_image_to_buffer(&mut values).map_err(invalid)?;
    validate(
        layout.planes == 1 && !decoder.more_images(),
        "Expected an interleaved HyRANK scene",
    )?;
    Ok(values)
}

fn hyperion_sums<T: Copy + Into<f64>>(
    values: &[T],
    codes: &[usize],
) -> Result<[[f64; HYPERION_BANDS]; 15]> {
    validate(
        values.len() == codes.len() * HYPERION_BANDS,
        "Unexpected HyRANK band coverage",
    )?;
    let mut sums = [[0.; HYPERION_BANDS]; 15];
    for (&code, pixel) in codes.iter().zip(values.as_chunks::<HYPERION_BANDS>().0) {
        for (total, &value) in sums[code].iter_mut().zip(pixel) {
            *total += value.into();
        }
    }
    Ok(sums)
}

pub(super) fn hyrank(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut zip = archive(&files[0].bytes)?;
    let mut rows = Vec::new();
    for scene in ["Dioni", "Loukia"] {
        let root = format!("HyRANK_satellite/TrainingSet/{scene}");
        let bytes = member(&mut zip, &format!("{root}_GT.tif"))?;
        let mut labels = Decoder::new(Cursor::new(bytes.as_slice()))
            .map_err(invalid)?
            .with_limits(Limits::unlimited());
        let shape = labels.dimensions().map_err(invalid)?;
        let codes: Vec<usize> = match tiff_payload(&mut labels)? {
            DecodingResult::U8(codes) => codes.into_iter().map(usize::from).collect(),
            DecodingResult::I8(codes) => codes
                .into_iter()
                .map(|value| usize::try_from(value).map_err(invalid))
                .collect::<Result<_>>()?,
            _ => return Err(invalid("Expected eight-bit HyRANK training labels")),
        };
        validate(
            codes.len() == shape.0 as usize * shape.1 as usize
                && codes.iter().all(|&value| value <= 14),
            "Incompatible HyRANK training labels",
        )?;
        let mut counts = [0; 15];
        for &code in &codes {
            counts[code] += 1;
        }
        let bytes = member(&mut zip, &format!("{root}.tif"))?;
        let mut image = Decoder::new(Cursor::new(bytes.as_slice()))
            .map_err(invalid)?
            .with_limits(Limits::unlimited());
        validate(
            image.dimensions().map_err(invalid)? == shape,
            "Incompatible HyRANK scene size",
        )?;
        let sums = match tiff_payload(&mut image)? {
            DecodingResult::U16(values) => hyperion_sums(&values, &codes)?,
            DecodingResult::I16(values) => hyperion_sums(&values, &codes)?,
            _ => return Err(invalid("Expected 16-bit HyRANK radiance values")),
        };
        for code in 1..15 {
            if counts[code] > 0 {
                rows.push(Row {
                    x: sums[code]
                        .iter()
                        .map(|value| value / f64::from(counts[code]))
                        .collect(),
                    fields: vec![
                        format!("area_{:02}", rows.len() + 1),
                        scene.into(),
                        counts[code].to_string(),
                        format!("class_{code:02}"),
                    ],
                });
            }
        }
    }
    Ok(vec![make_block(
        "hyperion",
        (1..=HYPERION_BANDS).map(|value| value as f64).collect(),
        rows,
        &["observation_id", "sample_id", "pixels"],
        &["land_cover_code"],
    )?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conflicting_pixels_and_partial_gray_are_excluded() {
        let mut mark = [0; 4];
        update_marks(&mut mark, &[255, 254, 255, 0], 4, false);
        update_marks(&mut mark, &[255, 255, 0, 255], 8, false);
        update_marks(&mut mark, &[0, 0, 0, 255], 12, true);
        assert_eq!(mark, [255, 8, 4, 255]);
        let means = means(&mark, &[1, 2, 3, 4], &counts(&mark));
        assert_eq!((means[4], means[8]), (3., 2.));
    }
}
