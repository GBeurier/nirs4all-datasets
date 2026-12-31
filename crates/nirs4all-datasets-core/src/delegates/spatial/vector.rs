// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Calibrate original report paths only where printed tick labels support it.

use lopdf::{content::Content, Document, Encoding, Object};
use quick_xml::{events::Event, Reader as XmlReader, XmlVersion};
use regex::Regex;
use sha2::{Digest, Sha256};

use super::*;

struct Fit {
    slope: f64,
    intercept: f64,
    residual: f64,
}

impl Fit {
    fn at(&self, x: f64) -> f64 {
        self.slope * x + self.intercept
    }
}

fn fit(position: &[f64], values: &[f64]) -> Result<Fit> {
    validate(
        position.len() == values.len() && values.len() >= 2,
        "Unpaired report ticks",
    )?;
    let count = values.len() as f64;
    let cx = position.iter().sum::<f64>() / count;
    let cy = values.iter().sum::<f64>() / count;
    let variance = position
        .iter()
        .map(|value| (value - cx).powi(2))
        .sum::<f64>();
    validate(
        variance.is_finite() && variance > 0.,
        "Degenerate report axis",
    )?;
    let covariance = position
        .iter()
        .zip(values)
        .map(|(&x, &y)| (x - cx) * (y - cy))
        .sum::<f64>();
    let slope = covariance / variance;
    let mut fit = Fit {
        slope,
        intercept: cy - slope * cx,
        residual: 0.,
    };
    fit.residual = position
        .iter()
        .zip(values)
        .map(|(&x, &y)| (fit.at(x) - y).abs())
        .fold(0., f64::max);
    Ok(fit)
}

fn interpolate(axis: &[f64], values: &[f64], point: f64) -> f64 {
    let after = axis.partition_point(|value| *value <= point);
    if after == 0 {
        return values[0];
    }
    let before = after - 1;
    if after == axis.len() || axis[before] == point {
        return values[before];
    }
    let slope = (values[after] - values[before]) / (axis[after] - axis[before]);
    values[before] + slope * (point - axis[before])
}

fn sample(axis: &[f64], x: &[f64], y: &[f64]) -> Result<Vec<f64>> {
    validate(
        !x.is_empty() && x.windows(2).all(|pair| pair[0] >= pair[1]),
        "Reversed report trace",
    )?;
    validate(
        x[x.len() - 1] <= axis[axis.len() - 1] && x[0] >= axis[0],
        "Report trace does not cover the output grid",
    )?;
    let mut coordinates = Vec::new();
    let mut values = Vec::new();
    let mut start = x.len();
    while start > 0 {
        let coordinate = x[start - 1];
        let mut low = y[start - 1];
        let mut high = low;
        start -= 1;
        while start > 0 && x[start - 1] == coordinate {
            start -= 1;
            low = low.min(y[start]);
            high = high.max(y[start]);
        }
        coordinates.push(coordinate);
        values.push((low + high) / 2.);
    }
    Ok(axis
        .iter()
        .map(|&point| interpolate(&coordinates, &values, point))
        .collect())
}

fn captures<const N: usize>(pattern: &str, data: &str) -> Result<Vec<[f64; N]>> {
    let regex = Regex::new(pattern).map_err(invalid)?;
    regex
        .captures_iter(data)
        .map(|capture| {
            let mut values = [0.; N];
            for (index, value) in values.iter_mut().enumerate() {
                *value = finite(
                    capture
                        .get(index + 1)
                        .ok_or_else(|| invalid("Missing report coordinate"))?
                        .as_str(),
                )?;
            }
            Ok(values)
        })
        .collect()
}

fn words(text: &str) -> Result<Vec<f64>> {
    text.split_ascii_whitespace().map(finite).collect()
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    (values[(values.len() - 1) / 2] + values[values.len() / 2]) / 2.
}

fn pdf_page(document: &Document, page: u32) -> Result<(String, String)> {
    let id = *document
        .get_pages()
        .get(&page)
        .ok_or_else(|| invalid("Missing report page"))?;
    let content = document
        .get_page_content_with_limit(id, usize::MAX)
        .map_err(invalid)?;
    let text = document
        .extract_text_with_limit(&[page], usize::MAX)
        .map_err(invalid)?;
    Ok((String::from_utf8_lossy(&content).into_owned(), text))
}

fn pdf_text(items: &[Object], encoding: &Encoding<'_>, output: &mut String) -> Result<()> {
    for item in items {
        match item {
            Object::String(bytes, _) => encoding.write_to_string(bytes, output).map_err(invalid)?,
            Object::Array(items) => pdf_text(items, encoding, output)?,
            Object::Integer(distance) if *distance < -100 => output.push(' '),
            _ => {}
        }
    }
    Ok(())
}

fn peak_table(document: &Document) -> Result<Vec<[f64; 3]>> {
    let page = *document
        .get_pages()
        .get(&2)
        .ok_or_else(|| invalid("Missing report peak table"))?;
    let content = document
        .get_page_content_with_limit(page, usize::MAX)
        .map_err(invalid)?;
    let content = Content::decode(&content).map_err(invalid)?;
    let fonts: HashMap<_, _> = document
        .get_page_fonts(page)
        .map_err(invalid)?
        .into_iter()
        .map(|(name, font)| {
            font.get_font_encoding(document)
                .map(|encoding| (name, encoding))
                .map_err(invalid)
        })
        .collect::<Result<_>>()?;
    let mut font = None;
    let mut position = None;
    let mut lines: Vec<(f64, Vec<String>)> = Vec::new();
    for operation in &content.operations {
        match (operation.operator.as_str(), operation.operands.as_slice()) {
            ("Tf", [name, ..]) => {
                font = fonts.get(name.as_name().map_err(invalid)?);
            }
            ("Tm", [_, orientation, _, _, x, y]) => {
                let upright = orientation.as_float_f64().map_err(invalid)? == 0.;
                position = Some(
                    if upright { y } else { x }
                        .as_float_f64()
                        .map_err(invalid)?,
                );
            }
            ("Tj" | "TJ", operands) => {
                let font = font.ok_or_else(|| invalid("Missing PDF peak table font"))?;
                let baseline =
                    position.ok_or_else(|| invalid("Missing PDF peak table position"))?;
                let mut text = String::new();
                pdf_text(operands, font, &mut text)?;
                let text = text.trim().replace(',', ".");
                if let Some((_, fields)) = lines
                    .last_mut()
                    .filter(|(row, _)| (*row - baseline).abs() < 0.02)
                {
                    fields.push(text);
                } else {
                    lines.push((baseline, vec![text]));
                }
            }
            _ => {}
        }
    }
    let table = lines
        .into_iter()
        .filter_map(|(_, fields)| {
            let [index, wave, height] = fields.as_slice() else {
                return None;
            };
            Some([
                index.parse::<u32>().ok()? as f64,
                finite(wave).ok()?,
                finite(height).ok()?,
            ])
        })
        .collect::<Vec<_>>();
    validate(
        table.len() >= 3
            && table
                .iter()
                .enumerate()
                .all(|(index, peak)| peak[0] == (index + 1) as f64),
        "Incomplete indexed report peak table",
    )?;
    Ok(table)
}

type Product = (Vec<f64>, Vec<f64>, bool, Vec<String>);

fn product(bytes: &[u8]) -> Result<Product> {
    let doc = Document::load_mem(bytes).map_err(invalid)?;
    validate(
        doc.get_pages().len() == 2,
        "Expected a report trace and peak table",
    )?;
    let (content, text) = pdf_page(&doc, 1)?;
    let content = content.replace('\r', "\n");
    validate(
        text.contains("%T") && text.contains("cm-1"),
        "Missing report trace units",
    )?;
    let labels = text
        .split_once("4000")
        .and_then(|(_, rest)| rest.split_once("cm-1"))
        .ok_or_else(|| invalid("Missing report tick labels"))?
        .0;
    // One print layout encodes the six inner abscissa labels in a single
    // text run with PDF positioning offsets and no literal separators.
    let labels = words(
        &labels
            .replace(',', ".")
            .replace("4503500", "450 3500")
            .replace("350030002500200015001000", "3500 3000 2500 2000 1500 1000"),
    )?;
    validate(
        labels.len() >= 11 && labels[..7] == [450., 3500., 3000., 2500., 2000., 1500., 1000.],
        "Unexpected report tick labels",
    )?;
    let inner = &labels[9..];
    let axes = content
        .split("0.719231 w")
        .next()
        .unwrap_or(&content)
        .split("5.976 w")
        .next()
        .unwrap_or(&content);
    let mut segments = captures::<4>(r"([0-9.]+) ([0-9.]+) m\n([0-9.]+) ([0-9.]+) l\nS", axes)?;
    let trace = content
        .split("\nS\n")
        .max_by_key(|part| part.len())
        .unwrap_or_default();
    let rotated = trace.contains("5.976 w");
    let section = trace
        .rsplit_once("ET")
        .ok_or_else(|| invalid("Missing report plot phase"))?
        .1;
    let mut points = captures::<2>(r"(?m)^([0-9.]+) ([0-9.]+) [ml]$", section)?;
    validate(
        points.len() > 1000 && !segments.is_empty(),
        "Missing report axes or trace",
    )?;
    if rotated {
        for segment in &mut segments {
            segment.swap(0, 1);
            segment.swap(2, 3);
        }
        for xy in &mut points {
            xy.swap(0, 1);
        }
    }
    let [left, base, right, _] = segments[0];
    let xticks = segments
        .iter()
        .filter_map(|&[a, b, c, _]| (a == c && b == base && a >= left && a <= right).then_some(a))
        .collect::<Vec<_>>();
    let yticks = segments
        .iter()
        .filter_map(|&[a, b, c, d]| (b == d && a < left && c >= left).then_some(b))
        .collect::<Vec<_>>();
    validate(
        xticks.starts_with(&[left, right]) && yticks.len() >= 4,
        "Unexpected report tick geometry",
    )?;
    let xfit = fit(
        &xticks[2..],
        &[4000., 3500., 3000., 2500., 2000., 1500., 1000., 500.],
    )?;
    let mut ymarks = &yticks[2..];
    if ymarks.len() == inner.len() + 1 {
        let mut steps = ymarks
            .windows(2)
            .map(|pair| pair[1] - pair[0])
            .collect::<Vec<_>>();
        let margin = median(&mut steps).abs() / 4.;
        if (ymarks[0] - yticks[1]).abs() < margin {
            ymarks = &ymarks[1..];
        } else if (ymarks[ymarks.len() - 1] - yticks[0]).abs() < margin {
            ymarks = &ymarks[..ymarks.len() - 1];
        }
    }
    let yfit = fit(ymarks, inner)?;
    let (x, y): (Vec<_>, Vec<_>) = points
        .into_iter()
        .map(|[a, b]| (xfit.at(a), yfit.at(b)))
        .unzip();
    let table = peak_table(&doc)?;
    let rx = x.iter().rev().copied().collect::<Vec<_>>();
    let ry = y.iter().rev().copied().collect::<Vec<_>>();
    let mut differences = Vec::new();
    for &[_, band, target] in &table {
        let low = x
            .iter()
            .zip(&y)
            .filter_map(|(&coordinate, &value)| ((coordinate - band).abs() <= 2.).then_some(value))
            .chain([
                interpolate(&rx, &ry, band - 2.),
                interpolate(&rx, &ry, band + 2.),
            ])
            .fold(f64::INFINITY, f64::min);
        differences.push((low - target).abs());
    }
    let max = differences.iter().copied().fold(0., f64::max);
    validate(
        xfit.residual < 0.65 && yfit.residual < 0.04 && max < 0.3,
        "Report peak or tick mismatch",
    )?;
    let fields = vec![
        if rotated { "90".into() } else { "0".into() },
        x.len().to_string(),
        xfit.residual.to_string(),
        yfit.residual.to_string(),
        table.len().to_string(),
        max.to_string(),
        median(&mut differences).to_string(),
        text.trim().lines().last().unwrap_or_default().trim().into(),
    ];
    Ok((x, y, rotated, fields))
}

pub(super) fn products(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut archive = archive(&files[0].bytes)?;
    let mut names = member_names(&archive)?;
    names.sort();
    let mut traces = Vec::new();
    let contact = [
        ("HDPE", b"1100".as_slice()),
        ("LDPE", b"1110"),
        ("PET", b"11110"),
        ("PLA", b"1101"),
        ("PP", b"11100"),
        ("PS", b"1111"),
        ("PUR", b"0000"),
        ("PVC", b"1000"),
    ];
    for name in names
        .into_iter()
        .filter(|name| name.starts_with("FTIR_data/") && name.ends_with(".pdf"))
    {
        let sample = stem(&name);
        let (polymer, number) = sample
            .split_once(' ')
            .ok_or_else(|| invalid("Invalid plastic product label"))?;
        let number = number.parse::<usize>().map_err(invalid)?;
        let contact = number
            .checked_sub(1)
            .and_then(|index| {
                contact
                    .iter()
                    .find(|(kind, _)| *kind == polymer)
                    .and_then(|(_, flags)| flags.get(index))
            })
            .ok_or_else(|| invalid("Unknown plastic product index"))?;
        let (x, y, rotated, mut fields) = product(&member(&mut archive, &name)?)?;
        let mut metadata = vec![
            sample.into(),
            sample.into(),
            name.clone(),
            polymer.into(),
            if *contact == b'1' {
                "yes".into()
            } else {
                "no".into()
            },
        ];
        metadata.append(&mut fields);
        traces.push((x, y, rotated, metadata));
    }
    validate(
        traces.len() == 34
            && traces
                .iter()
                .filter(|(_, _, _, fields)| fields[4] == "yes")
                .count()
                == 20,
        "Unexpected plastic product set",
    )?;
    [("ftir", false), ("ftir_rotated", true)]
        .into_iter()
        .map(|(name, rotated)| {
            let mut axis = traces
                .iter()
                .filter(|(_, _, angle, _)| *angle == rotated)
                .flat_map(|(x, _, _, _)| x.iter().copied())
                .collect::<Vec<_>>();
            axis.sort_by(|a, b| b.total_cmp(a));
            axis.dedup();
            validate(
                axis.len() == 2596 && axis.windows(2).all(|pair| pair[0] - pair[1] > 1.),
                "Unexpected printed FTIR grid",
            )?;
            let rows = traces
                .iter()
                .filter(|(_, _, angle, _)| *angle == rotated)
                .map(|(x, y, _, fields)| {
                    let signal = sample(&axis, x, y)?;
                    validate(
                        x.iter().zip(y).all(|(&coordinate, &value)| {
                            axis.binary_search_by(|probe| coordinate.total_cmp(probe))
                                .ok()
                                .is_some_and(|index| signal[index] == value)
                        }),
                        "Lost original printed FTIR vertex",
                    )?;
                    Ok(Row {
                        x: signal,
                        fields: fields.clone(),
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            make_block(
                name,
                axis,
                rows,
                &[
                    "observation_id",
                    "sample_id",
                    "report",
                    "polymer",
                    "food_contact",
                    "pdf_rotation",
                    "plot_vertices",
                    "x_tick_residual_cm1",
                    "y_tick_residual_pct",
                    "peak_count",
                    "peak_error_max_pct",
                    "peak_error_median_pct",
                    "spectrum_code",
                ],
                &[],
            )
        })
        .collect()
}

struct Report {
    points: Vec<[f64; 2]>,
    xm: Vec<f64>,
    xl: Vec<f64>,
    ym: Vec<f64>,
    yl: Vec<f64>,
    header: String,
    title: String,
    region: String,
    base: f64,
    top: f64,
}

fn xps(bytes: &[u8]) -> Result<Report> {
    let mut report = archive(bytes)?;
    let page = member(&mut report, "Documents/1/Pages/1.fpage")?;
    let mut xml = XmlReader::from_reader(page.as_slice());
    let mut points = Vec::new();
    let mut xm = Vec::new();
    let mut ym = Vec::new();
    let mut xl = Vec::new();
    let mut strings = Vec::new();
    let tick_path =
        Regex::new(r"^F1 M ([.\d]+),([.\d]+) L ([.\d]+),([.\d]+)$").expect("XPS tick segment");
    let mut depth = 0_usize;
    loop {
        let item = match xml.read_event().map_err(invalid)? {
            Event::Start(item) => {
                depth += 1;
                if depth != 2 {
                    continue;
                }
                item
            }
            Event::Empty(item) if depth == 1 => item,
            Event::End(_) => {
                depth = depth.saturating_sub(1);
                continue;
            }
            Event::Eof => break,
            _ => continue,
        };
        let mut attrs = HashMap::new();
        for attr in item.attributes() {
            let attr = attr.map_err(invalid)?;
            attrs.insert(
                attr.key.as_ref().to_string(),
                attr.normalized_value(XmlVersion::Implicit1_0)
                    .map_err(invalid)?
                    .into_owned(),
            );
        }
        match attrs.get("Stroke").map(String::as_str) {
            Some("#ffff0000") => {
                let path = attrs
                    .get("Data")
                    .and_then(|value| value.strip_prefix("F1 M "))
                    .ok_or_else(|| invalid("Malformed red XPS path"))?;
                validate(path.matches('L').count() == 1, "Multiple XPS path commands")?;
                let coordinates = words(&path.replace(['L', ','], " "))?;
                validate(
                    coordinates.len() % 2 == 0,
                    "Inconsistent XPS coordinate pairs",
                )?;
                let mut offset = [0., 0.];
                if let Some(transform) = attrs.get("RenderTransform") {
                    let affine = words(&transform.replace(',', " "))?;
                    validate(
                        affine.len() == 6 && affine[..4] == [1., 0., 0., 1.],
                        "Unexpected XPS transform",
                    )?;
                    offset.copy_from_slice(&affine[4..]);
                }
                points.extend(
                    coordinates
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|xy| [xy[0] + offset[0], xy[1] + offset[1]]),
                );
            }
            Some("#ff000000") => {
                if let Some(values) = attrs.get("Data").and_then(|path| tick_path.captures(path)) {
                    let [a, b, c, d] = [
                        finite(&values[1])?,
                        finite(&values[2])?,
                        finite(&values[3])?,
                        finite(&values[4])?,
                    ];
                    if b == d && b > 106. && b < 188.7 && a - c > 2.5 && a - c < 4. {
                        ym.push(b);
                    } else if a == c && b == 352. && d > 355. {
                        xm.push(a);
                    }
                }
            }
            _ => {
                if let Some(text) = attrs.get("UnicodeString").filter(|text| !text.is_empty()) {
                    if attrs.get("OriginY").is_some_and(|value| {
                        value
                            .parse::<f64>()
                            .is_ok_and(|value| value > 362. && value < 372.)
                    }) {
                        xl.push(finite(text)?);
                    }
                    strings.push(text.trim().to_string());
                }
            }
        }
    }
    let edge = strings
        .iter()
        .position(|label| label == "Absorbance")
        .ok_or_else(|| invalid("Missing XPS absorbance label"))?;
    validate(
        edge >= 5 && strings.iter().any(|label| label == "Wavenumbers (cm-1)"),
        "Missing XPS axes",
    )?;
    let yl = strings[5..edge]
        .iter()
        .map(|value| finite(value))
        .collect::<Result<_>>()?;
    Ok(Report {
        points,
        xm,
        xl,
        ym,
        yl,
        header: strings[0].clone(),
        title: strings[4].clone(),
        region: strings[3].clone(),
        base: 188.64,
        top: 106.72,
    })
}

fn omnic_pdf(bytes: &[u8]) -> Result<Report> {
    let doc = Document::load_mem(bytes).map_err(invalid)?;
    validate(doc.get_pages().len() == 1, "Expected one OMNIC report page")?;
    let (content, text) = pdf_page(&doc, 1)?;
    let text = text.split("Absorbance").collect::<Vec<_>>();
    validate(
        text.len() == 4 && content.matches("1 0 0 RG\n").count() == 1,
        "Unexpected OMNIC report panels",
    )?;
    let upper = text[0].trim().lines().map(str::trim).collect::<Vec<_>>();
    validate(upper.len() > 5, "Missing upper OMNIC plot labels")?;
    let red = content
        .split_once("1 0 0 RG\n")
        .expect("checked OMNIC red path")
        .1;
    let points = captures::<2>(
        r"(?m)^([0-9.]+) ([0-9.]+) [ml]$",
        red.split("\nq\n").next().unwrap_or(red),
    )?;
    let ym = captures::<1>(r"696 ([.\d]+) m\n669.602 [.\d]+ l", &content)?
        .into_iter()
        .map(|[value]| value)
        .filter(|&value| value > 4705. && value < 5320.)
        .collect();
    let xm = captures::<1>(r"([.\d]+) 3480 m\n[.\d]+ 3448.8 l", &content)?
        .into_iter()
        .map(|[value]| value)
        .collect();
    let yl = upper[5..]
        .iter()
        .map(|value| finite(value))
        .collect::<Result<_>>()?;
    let xl = words(
        text[3]
            .split_once("Wavenumbers (cm-1)")
            .ok_or_else(|| invalid("Missing OMNIC wavenumber axis"))?
            .0,
    )?;
    Ok(Report {
        points,
        xm,
        xl,
        ym,
        yl,
        header: upper[0].into(),
        title: upper[4].into(),
        region: upper[3].into(),
        base: 4705.2,
        top: 5319.6,
    })
}

struct Query {
    x: Vec<f64>,
    y: Vec<f64>,
    fields: Vec<String>,
    relative: bool,
}

fn query(mut report: Report) -> Result<Query> {
    let header = report
        .header
        .strip_prefix("Search results for:")
        .ok_or_else(|| invalid("Missing OMNIC search query"))?;
    let region = report
        .region
        .strip_prefix("Regions searched:")
        .ok_or_else(|| invalid("Missing OMNIC searched region"))?;
    validate(report.points.len() > 500, "Incomplete OMNIC plotted trace")?;
    if report.xm.len() == 7 && report.xl == [1000., 1500., 2000., 2500., 3000., 3500.] {
        report.xm.remove(0);
    }
    validate(
        report.xl.windows(2).all(|p| p[1] - p[0] == 500.)
            && report.xm.windows(2).all(|p| p[1] < p[0]),
        "Unexpected OMNIC x calibration",
    )?;
    let fit_x = fit(&report.xm, &report.xl)?;
    validate(
        fit_x.residual < 0.4 && report.ym.len() == report.yl.len() && !report.yl.is_empty(),
        "Unexpected OMNIC tick residual or ordinates",
    )?;
    let relative = report.ym.len() == 1;
    let fit_y = if relative {
        None
    } else {
        let fit = fit(&report.ym, &report.yl)?;
        validate(
            fit.residual < 0.001 && report.yl.windows(2).all(|p| p[1] > p[0]),
            "Invalid OMNIC ordinate calibration",
        )?;
        Some(fit)
    };
    let mut x = Vec::new();
    let mut y = Vec::new();
    for [a, b] in report.points {
        let position = (b - report.base) / (report.top - report.base);
        validate(
            (-0.02..=1.02).contains(&position),
            "OMNIC trace lies outside its panel",
        )?;
        x.push(fit_x.at(a));
        y.push(fit_y.as_ref().map_or(position, |fit| fit.at(b)));
    }
    let tick_labels = report
        .yl
        .iter()
        .map(|value| {
            if value.fract() == 0. {
                format!("{value:.1}")
            } else {
                value.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" | ");
    let fields = vec![
        header.trim().into(),
        report.title,
        if relative {
            "panel_height_fraction".into()
        } else {
            "plot_absorbance".into()
        },
        region.trim().into(),
        x.len().to_string(),
        report.xl.len().to_string(),
        fit_x.residual.to_string(),
        report.yl.len().to_string(),
        tick_labels,
        x[0].to_string(),
        x[x.len() - 1].to_string(),
    ];
    Ok(Query {
        x,
        y,
        fields,
        relative,
    })
}

pub(super) fn reports(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut archive = archive(&files[0].bytes)?;
    let mut names = member_names(&archive)?;
    names.sort();
    let axis: Vec<_> = (526..=3948).rev().step_by(2).map(f64::from).collect();
    let mut seen: HashMap<_, usize> = HashMap::new();
    let mut rows = [Vec::<Row>::new(), Vec::<Row>::new()];
    let count_index = 4;
    for name in names {
        let ext = name
            .rsplit_once('.')
            .map(|(_, ext)| ext.to_ascii_lowercase())
            .unwrap_or_default();
        let data = match ext.as_str() {
            "pdf" => omnic_pdf(&member(&mut archive, &name)?)?,
            "xps" => xps(&member(&mut archive, &name)?)?,
            _ => continue,
        };
        let Query {
            x,
            y,
            mut fields,
            relative,
        } = query(data)?;
        let index = usize::from(relative);
        let bytes = x
            .iter()
            .chain(&y)
            .flat_map(|coordinate| coordinate.to_le_bytes())
            .collect::<Vec<_>>();
        let digest: [u8; 32] = Sha256::digest(&bytes).into();
        if let Some(&row) = seen.get(&(index, digest)) {
            let previous = &mut rows[index][row].fields;
            validate(
                fields[1] == previous[6],
                "Conflicting duplicate OMNIC query label",
            )?;
            previous[3].push_str(" | ");
            previous[3].push_str(&name);
            previous[count_index] =
                (previous[count_index].parse::<usize>().map_err(invalid)? + 1).to_string();
        } else {
            seen.insert((index, digest), rows[index].len());
            let folder = name.rsplit_once('/').map_or("", |(parent, _)| {
                parent.rsplit('/').next().unwrap_or(parent)
            });
            let mut metadata = vec![name.clone(), folder.into(), ext, name, "1".into()];
            metadata.append(&mut fields);
            rows[index].push(Row {
                x: sample(&axis, &x, &y)?,
                fields: metadata,
            });
        }
    }
    validate(
        rows[0].len() == 688 && rows[1].len() == 38,
        "Unexpected deduplicated OMNIC report counts",
    )?;
    ["absorbance", "relative"]
        .into_iter()
        .zip(rows)
        .map(|(name, rows)| {
            make_block(
                name,
                axis.clone(),
                rows,
                &[
                    "observation_id",
                    "folder",
                    "report_type",
                    "reports",
                    "report_count",
                    "query_header",
                    "query_label",
                    "ordinate",
                    "searched_region",
                    "plot_vertices",
                    "x_tick_count",
                    "x_tick_residual_cm1",
                    "y_tick_count",
                    "y_tick_labels",
                    "axis_start_cm1",
                    "axis_end_cm1",
                ],
                &[],
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digitized_vertical_stroke_retains_midpoint_and_interpolates_native_support() {
        let output = sample(&[3., 2.5, 2., 1.], &[3., 2., 2., 1.], &[10., 4., 8., 2.]).unwrap();
        assert_eq!(output, [10., 8., 6., 2.]);
        assert!(sample(&[4., 1.], &[3., 2., 1.], &[10., 4., 2.]).is_err());
    }
}
