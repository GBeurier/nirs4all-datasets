// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
use super::*;
use hdf5_reader::{Dataset, Datatype, SliceInfo, SliceInfoElem};

fn numeric_hdf5(dataset: &Dataset, slice: Option<&SliceInfo>) -> Result<Vec<f64>> {
    macro_rules! read {
        ($dtype:ty, $convert:expr) => {{
            let values = match slice {
                Some(selection) => dataset.read_slice::<$dtype>(selection),
                None => dataset.read_array::<$dtype>(),
            }
            .map_err(invalid)?;
            Ok(values.iter().copied().map($convert).collect())
        }};
    }
    match dataset.dtype() {
        Datatype::FloatingPoint { size: 8, .. } => read!(f64, |value| value),
        Datatype::FloatingPoint { size: 4, .. } => read!(f32, f64::from),
        Datatype::FixedPoint {
            size: 1,
            signed: false,
            ..
        } => read!(u8, f64::from),
        Datatype::FixedPoint {
            size: 2,
            signed: false,
            ..
        } => read!(u16, f64::from),
        Datatype::FixedPoint {
            size: 2,
            signed: true,
            ..
        } => read!(i16, f64::from),
        Datatype::FixedPoint {
            size: 4,
            signed: true,
            ..
        } => read!(i32, f64::from),
        Datatype::FixedPoint {
            size: 4,
            signed: false,
            ..
        } => read!(u32, f64::from),
        _ => Err(invalid("Unexpected HDF5 numerical data type")),
    }
}

fn leading_slice(index: u64, shape: &[u64]) -> SliceInfo {
    let mut selections = vec![SliceInfoElem::Index(index)];
    selections.extend(shape.iter().map(|&end| SliceInfoElem::Slice {
        start: 0,
        end,
        step: 1,
    }));
    SliceInfo { selections }
}

pub(super) fn tighza(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 5)?;
    let mut grids = Grids::default();
    for (file, duration) in files.iter().zip([100, 10, 25, 50, 5]) {
        let source = nirs4all_formats::open_hdf5_bytes(&file.bytes).map_err(invalid)?;
        let raw = source.dataset("raw_spectra").map_err(invalid)?;
        let wav = source.dataset("raman_shift").map_err(invalid)?;
        check(
            raw.shape() == [200, 320, 800] && wav.shape() == [800],
            "Unexpected Tighza raster dimensions",
        )?;
        let axis = numeric_hdf5(&wav, None)?;
        for row in 0..200 {
            let section = numeric_hdf5(&raw, Some(&leading_slice(row, &[320, 800])))?;
            check(finite(&section), "Nonfinite Tighza Raman pixel")?;
            let averages = band_mean(
                section
                    .as_chunks::<800>()
                    .0
                    .iter()
                    .map(|pixel| pixel.as_slice()),
                800,
            )?
            .0;
            grids.push(
                &axis,
                averages,
                vec![
                    format!("map_{duration}ms_row_{row}"),
                    "tighza".into(),
                    row.to_string(),
                    "320".into(),
                    duration.to_string(),
                ],
            );
        }
    }
    grids.finish(
        "raman_row_means",
        false,
        &[
            "observation_id",
            "sample_id",
            "source_row_zero_based",
            "averaged_pixels",
            "integration_ms",
        ],
        Some("integration_ms"),
    )
}

fn band_mean<'a>(
    pixels: impl Iterator<Item = &'a [f64]>,
    bands: usize,
) -> Result<(Vec<f64>, usize)> {
    let mut sum = vec![0.0; bands];
    let mut count = 0;
    for pixel in pixels {
        check(pixel.len() == bands, "Incomplete raster pixel")?;
        for (sum, &value) in sum.iter_mut().zip(pixel) {
            *sum += value;
        }
        count += 1;
    }
    if count > 0 {
        for value in &mut sum {
            *value /= count as f64;
        }
    }
    Ok((sum, count))
}

#[cfg(feature = "net")]
pub(super) fn cryptogams(files: &[BrowserFile]) -> Result<Vec<Block>> {
    use std::io::Write;
    count(files, 1)?;
    let mut archive = zip(&files[0])?;
    let mut member = archive
        .by_name("Cryptogams_NIR_HSI_Dataset.h5")
        .map_err(invalid)?;
    check(
        member.size() == 7_824_298_869,
        "Unexpected cryptogam HDF5 edition",
    )?;
    // Stream the member to seekable storage, then read one masked cube at a time.
    let mut temp = tempfile::NamedTempFile::new().map_err(invalid)?;
    let copied = std::io::copy(&mut member, &mut temp).map_err(invalid)?;
    check(
        copied == member.size(),
        "Truncated cryptogam HDF5 archive member",
    )?;
    temp.flush().map_err(invalid)?;
    let source = hdf5_reader::Hdf5File::open(temp.path()).map_err(invalid)?;
    let classes = [
        (1.0, "Chlorolichen"),
        (2.0, "Cyanolichen"),
        (3.0, "Bryophyte"),
        (4.0, "Bark"),
    ];
    let root = source.root_group().map_err(invalid)?;
    let labels = root
        .attribute("mask_classes")
        .and_then(|value| value.read_string())
        .map_err(invalid)?;
    check(
        classes
            .iter()
            .all(|(code, label)| labels.contains(&format!("{code}: {label}"))),
        "Unexpected cryptogam mask classes",
    )?;
    let cubes = source.dataset("Raw_Cubes").map_err(invalid)?;
    let masks = source.dataset("FinalMasks").map_err(invalid)?;
    let axis = source.dataset("wavelength").map_err(invalid)?;
    check(
        cubes.shape() == [39, 370, 520, 224]
            && masks.shape() == [39, 370, 520]
            && axis.shape() == [224],
        "Unexpected cryptogam cube layout",
    )?;
    let mut block = Spectra::new(numeric_hdf5(&axis, None)?);
    let mut groups = 0;
    for index in 0..39 {
        let mask = numeric_hdf5(&masks, Some(&leading_slice(index, &[370, 520])))?;
        check(
            mask.iter()
                .all(|code| matches!(code, 0.0 | 1.0 | 2.0 | 3.0 | 4.0 | 255.0)),
            "Unknown cryptogam mask value",
        )?;
        if !mask.iter().any(|&code| code != 0.0 && code != 255.0) {
            continue;
        }
        groups += 1;
        let cube = numeric_hdf5(&cubes, Some(&leading_slice(index, &[370, 520, 224])))?;
        let key = format!("cube_{index:02}");
        for (code, label) in classes {
            let pixels = cube
                .as_chunks::<224>()
                .0
                .iter()
                .zip(&mask)
                .filter(|(_, observed)| **observed == code)
                .map(|(pixel, _)| pixel.as_slice());
            let (mean, count) = band_mean(pixels, 224)?;
            if count > 0 {
                block.push(
                    mean,
                    vec![
                        format!("roi_{:03}", block.x.len() + 1),
                        key.clone(),
                        index.to_string(),
                        count.to_string(),
                        label.into(),
                    ],
                );
            }
        }
    }
    check(
        block.x.len() == 47 && groups == 29,
        "Invalid cryptogam mask support",
    )?;
    Ok(vec![block.finish(
        "roi",
        &[
            "observation_id",
            "sample_id",
            "cube_index",
            "roi_pixels",
            "cover_class",
        ],
        Some("cover_class"),
    )?])
}

#[cfg(not(feature = "net"))]
pub(super) fn cryptogams(_: &[BrowserFile]) -> Result<Vec<Block>> {
    Err(invalid(
        "The cryptogam archive requires native seekable temporary storage",
    ))
}

const SNOW_DIGESTS: [&str; 8] = [
    "719f2b59dca7620aa0a37834bc28c7a52d2192ef3f4d46be606eb7d08f43d6b6",
    "32faefa4b173d1ecdcb75d4fa4a5c56db1985fc74d192d3df5f04d49a467dccc",
    "166f3997aaece2ed7cebaa3519e5bbbe434b98c296fb730b1e50702301073013",
    "a6c4421cfe73c0a2bbe6ee5e29d1b9c0d89d25fbbfac39b744a380aba2888c65",
    "9677ac1e5e27c44054e1a465344d6b87df4383f4d61f42c17d0ac64fccd0b00e",
    "b3aca8df43d87d272487e83e80262460186ad3f96be1d57ce17d228c8f5772ff",
    "568e2b07807d840a43c453eb5423150ef35395ead687ce280bf9ae88895bb7c3",
    "5b4c72e4c1ec7cef19ee8b5a41fb46125dee26590739deb6dae6b63ee1f73960",
];
const TIFF_WIDTH: usize = 1201;
const TIFF_HEIGHT: usize = 901;

pub(super) fn snow(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 8)?;
    check(
        files
            .iter()
            .map(|file| digest(&file.bytes))
            .eq(SNOW_DIGESTS.map(str::to_owned)),
        "Snow rasters out of order or unknown edition",
    )?;
    let mut baseline = None;
    let mut block = Spectra::new(vec![555.0, 645.0, 858.5, 1640.0]);
    for (date, offset, expected) in [("20100318", 0, 57458), ("20100321", 4, 51280)] {
        let mut bands = Vec::new();
        for index in [1, 2, 3, 0] {
            let (image, grid) = snow_band(&files[offset + index].bytes)?;
            check(
                baseline.get_or_insert_with(|| grid.clone()) == &grid,
                "Incompatible snow raster geolocation",
            )?;
            bands.push(image);
        }
        let start = block.x.len();
        for row in 0..TIFF_HEIGHT {
            for col in 0..TIFF_WIDTH {
                let index = row * TIFF_WIDTH + col;
                let pixels = [
                    bands[0][index],
                    bands[1][index],
                    bands[2][index],
                    bands[3][index],
                ];
                let covered = pixels.iter().filter(|&&value| value != 0.0).count();
                if covered == 0 {
                    continue;
                }
                check(covered == 4, "Inconsistent snow raster coverage")?;
                let id = format!("r{row}_c{col}");
                block.push(
                    pixels.to_vec(),
                    vec![
                        format!("{date}_{id}"),
                        id,
                        row.to_string(),
                        col.to_string(),
                        date.into(),
                    ],
                );
            }
        }
        check(
            block.x.len() - start == expected,
            "Changed snow raster coverage",
        )?;
    }
    Ok(vec![block.finish(
        "airborne",
        &["observation_id", "sample_id", "row", "column", "flight_day"],
        None,
    )?])
}

#[derive(Clone, PartialEq)]
struct Geolocation {
    scale: Vec<f64>,
    tiepoints: Vec<f64>,
    keys: Vec<u32>,
}

fn snow_band(data: &[u8]) -> Result<(Vec<f64>, Geolocation)> {
    use tiff::decoder::{Decoder, DecodingResult};
    use tiff::tags::Tag;

    check(
        data.starts_with(b"II*\0"),
        "Unexpected snow TIFF byte order",
    )?;
    let mut image = Decoder::new(Cursor::new(data)).map_err(invalid)?;
    check(
        image.dimensions().map_err(invalid)? == (TIFF_WIDTH as u32, TIFF_HEIGHT as u32),
        "Unexpected snow TIFF raster dimensions",
    )?;
    for (tag, value) in [
        (Tag::BitsPerSample, 64),
        (Tag::SamplesPerPixel, 1),
        (Tag::TileWidth, 512),
        (Tag::TileLength, 512),
        (Tag::SampleFormat, 3),
    ] {
        check(
            image.get_tag_u32_vec(tag).map_err(invalid)? == [value],
            "Unexpected snow TIFF sample format or tile dimensions",
        )?;
    }
    let compression = image.get_tag_u32_vec(Tag::Compression).map_err(invalid)?;
    check(
        (compression == [1] || compression == [32773])
            && image
                .get_tag_u32_vec(Tag::TileOffsets)
                .map_err(invalid)?
                .len()
                == 6
            && image
                .get_tag_u32_vec(Tag::TileByteCounts)
                .map_err(invalid)?
                .len()
                == 6,
        "Unexpected snow TIFF tile encoding",
    )?;
    let grid = Geolocation {
        scale: image
            .get_tag_f64_vec(Tag::ModelPixelScaleTag)
            .map_err(invalid)?,
        tiepoints: image
            .get_tag_f64_vec(Tag::ModelTiepointTag)
            .map_err(invalid)?,
        keys: image
            .get_tag_u32_vec(Tag::GeoKeyDirectoryTag)
            .map_err(invalid)?,
    };
    check(
        grid.scale.len() >= 2
            && grid.scale[..2]
                .iter()
                .all(|value| (value - 10.0).abs() <= 0.00010001)
            && grid.keys.contains(&32635),
        "Unexpected snow TIFF geotransform",
    )?;
    match image.read_image().map_err(invalid)? {
        DecodingResult::F64(pixels) => Ok((pixels, grid)),
        _ => Err(invalid("Unexpected snow TIFF decoded data type")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_means_accumulate_by_band() {
        let pixels = [[1.0, 5.0], [3.0, 2.0], [2.0, 2.0]];
        let (mean, count) = band_mean(pixels.iter().map(|pixel| pixel.as_slice()), 2).unwrap();
        assert_eq!(mean, [2.0, 3.0]);
        assert_eq!(count, 3);
    }
}
