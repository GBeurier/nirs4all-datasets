// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Collection statistics over the same public rows and details as the detail pages.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
};

use serde_json::{json, Value};

use super::escape;

const PALETTE: [&str; 8] = [
    "#0f766e", "#3f6f9f", "#a4661c", "#9c5b6a", "#5b6abf", "#60813e", "#86599b", "#637185",
];
const PROFILE_AXES: [(&str, &str); 8] = [
    ("integrity_risk", "Integrity"),
    ("noise_risk", "Noise"),
    ("local_artefact_risk", "Local artifacts"),
    ("shape_drift", "Baseline/shape"),
    ("outlier_pressure", "PCA outliers"),
    ("reference_spread", "Distance to average spectrum"),
    ("repeatability_risk", "Repeatability"),
    ("structure_complexity", "Multi-regime structure"),
];
type Counts = BTreeMap<String, u64>;
type Rows = Vec<(String, u64)>;

#[derive(Default)]
pub(crate) struct Landing {
    families: Counts,
    wavelengths: Counts,
    collections: Counts,
    domains: Counts,
    tiers: Counts,
    retrieval: Counts,
    licenses: Counts,
    origins: Counts,
    sample_sizes: Vec<u64>,
    channels: Vec<u64>,
    targets: Vec<u64>,
    points: Vec<Point>,
    profiles: Vec<Profile>,
    sources: u64,
    recipes: u64,
    records_with_results: BTreeMap<String, (String, usize)>,
    reported_values: u64,
    publications: BTreeSet<String>,
}

struct Point {
    id: String,
    name: String,
    family: String,
    samples: u64,
    channels: u64,
}

struct Profile {
    id: String,
    name: String,
    values: [Option<f64>; PROFILE_AXES.len()],
}

fn array(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn label<'a>(value: &'a Value, fallback: &'a str) -> &'a str {
    value
        .as_str()
        .filter(|label| !label.is_empty())
        .unwrap_or(fallback)
}

fn add(counts: &mut Counts, key: &str) {
    *counts.entry(key.to_owned()).or_default() += 1;
}

fn optical_range(source: &Value) -> Option<(f64, f64, f64)> {
    let parse_bound = |value: &Value| {
        value
            .as_f64()
            .or_else(|| value.as_str()?.trim().parse().ok())
    };
    let a = parse_bound(&source["axis_min"])?;
    let b = parse_bound(&source["axis_max"])?;
    if !a.is_finite() || !b.is_finite() || a.min(b) <= 0.0 {
        return None;
    }
    let (lo, hi) = (a.min(b), a.max(b));
    // See spectroscopy.py. One nominal grid interval at the boundary can
    // reflect how an instrument sampled its final channel.
    let step = match source["n_variables"].as_u64() {
        Some(n) if n > 1 => Some((hi - lo) / (n - 1) as f64),
        _ => source["axis_resolution"].as_f64().map(f64::abs),
    };
    let margin_nm = |scale: f64| {
        step.filter(|s| s.is_finite() && *s > 0.0)
            .map_or(10.0, |s| (s * scale).min(10.0))
    };
    match label(&source["axis_unit"], "")
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "nm" => Some((lo, hi, margin_nm(1.0))),
        "cm-1" | "cm^-1" | "cm⁻¹" | "1/cm" => {
            // Local wavelength scale at 4000 cm⁻¹, in nm per cm⁻¹.
            let wavelengths = (1e7 / hi, 1e7 / lo, margin_nm(2500.0 / 4000.0));
            wavelengths.1.is_finite().then_some(wavelengths)
        }
        _ => None,
    }
}

fn wavelength_group(sources: &[Value]) -> &'static str {
    let raman = sources
        .iter()
        .filter(|source| {
            label(&source["modality"], "")
                .trim()
                .eq_ignore_ascii_case("raman")
        })
        .count();
    if raman > 0 {
        return if raman == sources.len() {
            "Raman"
        } else {
            "Raman + optical"
        };
    }
    let mut unknown = sources.is_empty();
    let mut nir = false;
    let mut mir = false;
    for source in sources {
        if let Some((lo, hi, margin)) = optical_range(source) {
            if lo < 2500.0 && hi > 2500.0 {
                if hi - 2500.0 <= margin && 2500.0 - lo > margin {
                    nir = true;
                    continue;
                }
                if 2500.0 - lo <= margin && hi - 2500.0 > margin {
                    mir = true;
                    continue;
                }
            }
            nir |= hi >= 780.0 && (lo < 2500.0 || lo == 2500.0 && hi == 2500.0);
            mir |= hi > 2500.0 && lo <= 25000.0;
        } else {
            unknown = true;
        }
    }
    match (nir, mir, unknown) {
        (true, true, _) => "Mixed",
        (_, _, true) => "Axis not established",
        (true, false, false) => "NIR",
        (false, true, false) => "MIR",
        _ => "Other",
    }
}

impl Landing {
    pub(crate) fn observe(&mut self, row: &Value, detail: &Value) {
        let papers = array(&detail["literature"]["papers"]);
        let paper_values: usize = papers
            .iter()
            .map(|paper| array(&paper["reported"]).len())
            .sum();
        self.reported_values += paper_values as u64;
        if paper_values > 0 {
            let id = label(&row["id"], "");
            self.records_with_results
                .insert(id.into(), (label(&row["name"], id).into(), paper_values));
        }
        self.publications.extend(papers.iter().filter_map(|paper| {
            paper["doi"]
                .as_str()
                .or_else(|| paper["report"].as_str())
                .map(str::to_owned)
        }));

        if row["tier"].is_null() {
            return;
        }
        let family = match label(&row["family"], "other") {
            "other" => "Unknown technique",
            "mixed" => "Mixed technique",
            family => family,
        };
        let card = &detail["card"];
        let descriptor = &detail["descriptor"];
        let mut sources = array(&card["sources"]);
        if sources.is_empty() {
            sources = array(&descriptor["sources"]);
        }
        add(&mut self.families, family);
        add(&mut self.wavelengths, wavelength_group(sources));
        add(
            &mut self.collections,
            label(&row["collection"], "Unspecified"),
        );
        add(&mut self.domains, label(&row["domain"], "Unspecified"));
        add(&mut self.tiers, label(&row["tier"], "Unspecified"));
        add(
            &mut self.retrieval,
            label(&detail["retrieval"]["status"], "unknown"),
        );
        add(
            &mut self.licenses,
            label(&row["catalogLicense"], "Unspecified"),
        );
        let origin_kinds: BTreeSet<_> = array(&descriptor["origin_sources"])
            .iter()
            .filter_map(|origin| origin["kind"].as_str())
            .collect();
        for kind in origin_kinds {
            add(&mut self.origins, kind);
        }
        self.sources += row["sources"].as_u64().unwrap_or_default();
        self.recipes += u64::from(row["accessMode"] == "direct");
        let samples = row["n"].as_u64();
        let channels = row["totalChannels"].as_u64();
        self.sample_sizes.extend(samples);
        self.channels.extend(channels);
        self.targets.extend(row["targetCount"].as_u64());
        let id = label(&row["id"], "");
        let name = label(&row["name"], id);
        if let (Some(samples), Some(channels)) = (samples, channels) {
            if samples > 0 && channels > 0 {
                self.points.push(Point {
                    id: id.into(),
                    name: name.into(),
                    family: family.into(),
                    samples,
                    channels,
                });
            }
        }
        let values = PROFILE_AXES.map(|(key, _)| {
            card["alignment"]["profile_scores"][key]
                .as_f64()
                .filter(|v| (0.0..=1.0).contains(v))
        });
        let present = values.iter().flatten().count();
        if present >= 3 {
            self.profiles.push(Profile {
                id: id.into(),
                name: name.into(),
                values,
            });
        }
    }

    pub(crate) fn finish(mut self) -> Value {
        let kpis = [
            (self.tiers.values().sum::<u64>(), "datasets"),
            (self.sample_sizes.iter().sum(), "reported sample IDs"),
            (self.sources, "spectral sources"),
            (self.collections.len() as u64, "source collections"),
            (self.recipes, "direct imports"),
            (
                self.tiers.get("public").copied().unwrap_or_default(),
                "open redistribution",
            ),
            (self.reported_values, "literature results"),
        ];
        self.points.sort_unstable_by(|a, b| a.id.cmp(&b.id));
        self.profiles.sort_unstable_by(|a, b| a.id.cmp(&b.id));
        let mut charts = String::from("<div class=\"viz-grid\">");
        chart(
            &mut charts,
            "Spectroscopy family",
            "One family per dataset. VSWIR groups with NIR, and TIR with MIR.",
            ordered(self.families, None),
            true,
            false,
        );
        chart(
            &mut charts,
            "Wavelength coverage",
            "Measured or declared axes. Optical wavenumbers are converted to wavelengths. At 2,500 nm, marginal overlaps of up to one grid interval are ignored (10 nm maximum, also used for unknown spacing). Raman shifts have separate categories.",
            ordered(self.wavelengths, None),
            true,
            false,
        );
        scatter(&mut charts, &self.points);
        profiles(&mut charts, &self.profiles);
        chart(
            &mut charts,
            "Datasets by source",
            "Counts by registered source collection, including repositories, publishers and libraries.",
            ordered(self.collections, Some(14)),
            false,
            true,
        );
        chart(
            &mut charts,
            "Datasets by domain",
            "Counts by the primary scientific application domain assigned in the catalog.",
            ordered(self.domains, None),
            false,
            true,
        );
        chart(
            &mut charts,
            "Assembled copy rights",
            "Public records can require an access step. Provider terms give no redistribution grant for an assembled copy.",
            ordered(self.tiers, None)
                .into_iter()
                .map(|(key, value)| {
                    let label = match key.as_str() {
                        "public" => "Public · Open license",
                        "public_origin" => "Public · Provider terms",
                        "private" => "Private",
                        _ => "Unspecified",
                    };
                    (label.to_owned(), value)
                }).collect(),
            true,
            false,
        );
        chart(
            &mut charts,
            "Retrieval status",
            "Recorded acquisition status for the structured datasets.",
            ordered(self.retrieval, None)
                .into_iter()
                .map(|(key, value)| (key.replace('_', " "), value))
                .collect(),
            true,
            false,
        );
        chart(
            &mut charts,
            "Targets per dataset",
            "Zero means the record declares no prediction target.",
            bin(&self.targets, &[0, 1, 2, 3, 5, 10, 20, 50]),
            false,
            false,
        );
        chart(
            &mut charts,
            "Sample-size distribution",
            "Datasets by reported sample IDs in factor-of-ten ranges.",
            bin(
                &self.sample_sizes,
                &[0, 1, 10, 100, 1_000, 10_000, 100_000, 1_000_000],
            ),
            false,
            false,
        );
        chart(
            &mut charts,
            "Wavelength-count distribution",
            "Datasets by total spectral channels across sources in factor-of-ten ranges.",
            bin(&self.channels, &[0, 1, 10, 100, 1_000, 10_000, 100_000]),
            false,
            false,
        );
        chart(
            &mut charts,
            "License mix",
            "Catalog licenses for the structured datasets.",
            ordered(self.licenses, Some(10)),
            false,
            false,
        );
        chart(
            &mut charts,
            "Origin kinds",
            "Datasets per declared origin kind. A dataset can contribute to several kinds.",
            ordered(self.origins, None),
            true,
            false,
        );
        charts.push_str("</div>");

        json!({
            "charts": charts,
            "kpis": kpis.map(|(value, title)| (format_count(value), title)),
            "knownSamples": self.sample_sizes.len(),
            "literature": {
                "records": self.records_with_results.len(),
                "datasets": self.records_with_results.into_iter().map(|(id, (name, count))| json!({"id": id, "name": name, "count": count})).collect::<Vec<_>>(),
                "reported": self.reported_values,
                "publications": self.publications.len(),
            },
        })
    }
}

fn format_count(n: u64) -> String {
    let text = n.to_string();
    let mut result = String::new();
    for (index, digit) in text.chars().enumerate() {
        if index != 0 && (text.len() - index).is_multiple_of(3) {
            result.push(',');
        }
        result.push(digit);
    }
    result
}

fn ordered(counts: Counts, cap: Option<usize>) -> Rows {
    let mut rows: Rows = counts.into_iter().collect();
    rows.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    if let Some(cap) = cap {
        if rows.len() > cap {
            let other = rows.split_off(cap);
            rows.push((
                format!("{} other categories", other.len()),
                other.iter().map(|row| row.1).sum(),
            ));
        }
    }
    rows
}

fn bin(values: &[u64], lower_bounds: &[u64]) -> Rows {
    if values.is_empty() {
        return Vec::new();
    }
    let mut counts = vec![0; lower_bounds.len()];
    for &value in values {
        counts[lower_bounds.partition_point(|&lower| lower <= value) - 1] += 1;
    }
    lower_bounds
        .iter()
        .zip(counts)
        .enumerate()
        .map(|(index, (&lo, count))| {
            let label = match lower_bounds.get(index + 1).copied() {
                Some(hi) if lo + 1 == hi => format_count(lo),
                Some(hi) => format!("{}–{}", format_count(lo), format_count(hi - 1)),
                None => format!("{}+", format_count(lo)),
            };
            (label, count)
        })
        .collect()
}

fn section(out: &mut String, title: &str, description: &str, wide: bool) {
    let width = if wide { " wide" } else { "" };
    write!(
        out,
        "<section class=\"viz-card{width}\"><h3 class=\"viz-h\">{}</h3><p class=\"viz-sub\">{}</p>",
        escape(title),
        escape(description)
    )
    .unwrap();
}

fn values_table(out: &mut String, title: &str, rows: &Rows) {
    write!(out, "<details><summary>View counts</summary><table class=\"data\"><caption>{}</caption><thead><tr><th scope=\"col\">Category</th><th scope=\"col\">Count</th></tr></thead><tbody>", escape(title)).unwrap();
    for (label, count) in rows {
        write!(
            out,
            "<tr><th scope=\"row\">{}</th><td>{}</td></tr>",
            escape(label),
            format_count(*count)
        )
        .unwrap();
    }
    out.push_str("</tbody></table></details>");
}

fn chart(out: &mut String, title: &str, description: &str, rows: Rows, ring: bool, wide: bool) {
    if rows.is_empty() {
        return;
    }
    section(out, title, description, wide);
    if ring {
        donut(out, &rows);
    } else {
        bars(out, &rows, wide);
    }
    values_table(out, title, &rows);
    out.push_str("</section>");
}

fn bars(out: &mut String, rows: &Rows, wide: bool) {
    let width = if wide { 1000 } else { 500 };
    let max = rows
        .iter()
        .map(|row| row.1)
        .max()
        .unwrap_or_default()
        .max(1);
    let margin = if wide { 265 } else { 175 };
    let room = (width - margin - 60) as f64;
    let height = rows.len() * 24 + 6;
    write!(
        out,
        "<div class=\"viz-canvas\"><svg viewBox=\"0 0 {width} {height}\" aria-hidden=\"true\">"
    )
    .unwrap();
    for (index, (label, count)) in rows.iter().enumerate() {
        let y = index * 24 + 4;
        let size = room * (*count as f64 / max as f64);
        let short = if label.chars().count() > 25 {
            format!("{}…", label.chars().take(24).collect::<String>())
        } else {
            label.clone()
        };
        write!(out, "<text x=\"0\" y=\"{}\" font-size=\"13\" fill=\"#42536a\">{}</text><rect class=\"barm\" x=\"{margin}\" y=\"{y}\" width=\"{size:.2}\" height=\"15\" rx=\"3\" fill=\"#0f766e\"><title>{}: {count}</title></rect><text x=\"{:.2}\" y=\"{}\" font-size=\"13\" fill=\"#0f172a\">{}</text>", y + 12, escape(&short), escape(label), margin as f64 + size + 8.0, y + 12, format_count(*count)).unwrap();
    }
    out.push_str("</svg></div>");
}

fn donut(out: &mut String, rows: &Rows) {
    let total: u64 = rows.iter().map(|row| row.1).sum();
    let height = (rows.len() * 22 + 16).max(190);
    write!(
        out,
        "<div class=\"viz-canvas\"><svg viewBox=\"0 0 500 {height}\" aria-hidden=\"true\">"
    )
    .unwrap();
    let mut offset = 0.0;
    for (index, (label, count)) in rows.iter().enumerate() {
        let part = *count as f64 / total as f64 * 100.0;
        let color = PALETTE[index % PALETTE.len()];
        let y = 18 + index * 22;
        write!(out, "<circle class=\"seg\" cx=\"88\" cy=\"92\" r=\"60\" fill=\"none\" stroke=\"{color}\" stroke-width=\"26\" pathLength=\"100\" stroke-dasharray=\"{part:.5} 100\" stroke-dashoffset=\"{:.5}\" transform=\"rotate(-90 88 92)\"><title>{}: {count}</title></circle><rect x=\"178\" y=\"{}\" width=\"11\" height=\"11\" rx=\"2\" fill=\"{color}\"/><text x=\"198\" y=\"{y}\" font-size=\"13\" fill=\"#42536a\">{}</text><text x=\"488\" y=\"{y}\" text-anchor=\"end\" font-size=\"13\" fill=\"#0f172a\">{} · {part:.1}%</text>", -offset, escape(label), y - 10, escape(label), format_count(*count)).unwrap();
        offset += part;
    }
    write!(out, "<text x=\"88\" y=\"98\" text-anchor=\"middle\" font-size=\"18\" fill=\"#0f172a\">{}</text></svg></div>", format_count(total)).unwrap();
}

fn scaled(count: u64, min: u64, max: u64, logarithmic: bool) -> f64 {
    let (value, lo, hi) = if logarithmic {
        (
            (count as f64).log10(),
            (min as f64).log10(),
            (max as f64).log10(),
        )
    } else {
        (count as f64, min as f64, max as f64)
    };
    if lo == hi {
        0.5
    } else {
        (value - lo) / (hi - lo)
    }
}

fn scatter(out: &mut String, points: &[Point]) {
    if points.len() < 2 {
        return;
    }
    let xs = points.iter().map(|p| p.samples);
    let ys = points.iter().map(|p| p.channels);
    let (min_x, max_x) = (xs.clone().min().unwrap(), xs.max().unwrap());
    let (min_y, max_y) = (ys.clone().min().unwrap(), ys.max().unwrap());
    let log_x = max_x / min_x >= 10;
    let log_y = max_y / min_y >= 10;
    let x = |v| 75.0 + 887.0 * scaled(v, min_x, max_x, log_x);
    let y = |v| 266.0 - 236.0 * scaled(v, min_y, max_y, log_y);
    let families: Vec<_> = points
        .iter()
        .map(|p| p.family.as_str())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    section(
        out,
        "Samples × features",
        "Select a dataset to open its record. Axes spanning at least tenfold use a logarithmic scale.",
        true,
    );
    out.push_str("<div class=\"viz-canvas\"><svg viewBox=\"0 0 1000 325\" aria-label=\"Reported sample IDs versus total spectral channels\">");
    for (lo, hi, log, horizontal) in [(min_x, max_x, log_x, true), (min_y, max_y, log_y, false)] {
        let ticks = if log {
            std::iter::successors(Some(1_u64), |n| n.checked_mul(10))
                .take_while(|&n| n <= hi)
                .filter(|&n| n >= lo)
                .collect::<BTreeSet<_>>()
        } else {
            (0..=4)
                .map(|i| lo + ((hi - lo) as f64 * i as f64 / 4.0).round() as u64)
                .collect()
        };
        for tick in ticks {
            if horizontal {
                let px = x(tick);
                write!(out, "<path d=\"M{px:.1},30V266\" stroke=\"#dbe6e8\"/><text x=\"{px:.1}\" y=\"289\" text-anchor=\"middle\" font-size=\"13\">{}</text>", format_count(tick)).unwrap();
            } else {
                let py = y(tick);
                write!(out, "<path d=\"M75,{py:.1}H962\" stroke=\"#dbe6e8\"/><text x=\"64\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"13\">{}</text>", py + 4.0, format_count(tick)).unwrap();
            }
        }
    }
    write!(out, "<text x=\"518\" y=\"317\" text-anchor=\"middle\" font-size=\"13\">Reported sample IDs{}</text><text x=\"15\" y=\"148\" transform=\"rotate(-90 15 148)\" text-anchor=\"middle\" font-size=\"13\">Spectral channels{}</text>", if log_x { " (log)" } else { "" }, if log_y { " (log)" } else { "" }).unwrap();
    for p in points {
        let color = PALETTE[families.binary_search(&p.family.as_str()).unwrap() % PALETTE.len()];
        let title = escape(&format!(
            "{} · {} · {} sample IDs · {} channels",
            p.name,
            p.family,
            format_count(p.samples),
            format_count(p.channels)
        ));
        write!(out, "<a href=\"#/record/{}/Overview\" tabindex=\"-1\" aria-hidden=\"true\"><circle class=\"pt\" cx=\"{:.2}\" cy=\"{:.2}\" r=\"4.5\" fill=\"{color}\" fill-opacity=\"0.7\"><title>{title}</title></circle></a>", escape(&p.id), x(p.samples), y(p.channels)).unwrap();
    }
    out.push_str("</svg></div><p>");
    for (index, family) in families.iter().enumerate() {
        if index != 0 {
            out.push_str(" · ");
        }
        let color = PALETTE[index % PALETTE.len()];
        write!(
            out,
            "<span style=\"color:{color}\">●</span> {}",
            escape(family)
        )
        .unwrap();
    }
    out.push_str("</p><details><summary>View datasets and counts</summary><table class=\"data\"><caption>Sample IDs and spectral channels by dataset</caption><thead><tr><th scope=\"col\">Dataset</th><th scope=\"col\">Family</th><th scope=\"col\">Sample IDs</th><th scope=\"col\">Channels</th></tr></thead><tbody>");
    for p in points {
        write!(out, "<tr><th scope=\"row\"><a href=\"#/record/{}/Overview\">{}</a></th><td>{}</td><td>{}</td><td>{}</td></tr>", escape(&p.id), escape(&p.name), escape(&p.family), format_count(p.samples), format_count(p.channels)).unwrap();
    }
    out.push_str("</tbody></table></details></section>");
}

fn profiles(out: &mut String, profiles: &[Profile]) {
    let profiles = &profiles[..profiles.len().min(6)];
    if profiles.is_empty() {
        return;
    }
    section(
        out,
        "Property profiles",
        "The first six eligible datasets in catalog ID order. Each axis measures a different diagnostic on a 0 to 1 scale. Gaps indicate missing diagnostics.",
        true,
    );
    out.push_str("<div class=\"viz-canvas\"><svg viewBox=\"0 0 1000 305\" aria-hidden=\"true\">");
    let point = |index: usize, score: f64| {
        let angle = std::f64::consts::TAU * index as f64 / PROFILE_AXES.len() as f64
            - std::f64::consts::FRAC_PI_2;
        (
            380.0 + 101.0 * score * angle.cos(),
            148.0 + 101.0 * score * angle.sin(),
        )
    };
    for ring in [0.25, 0.5, 0.75, 1.0] {
        let coords = (0..PROFILE_AXES.len())
            .map(|i| {
                let (x, y) = point(i, ring);
                format!("{x:.2},{y:.2}")
            })
            .collect::<Vec<_>>()
            .join(" ");
        write!(
            out,
            "<polygon points=\"{coords}\" fill=\"none\" stroke=\"#dbe6e8\"/>"
        )
        .unwrap();
    }
    for (i, (_, title)) in PROFILE_AXES.iter().enumerate() {
        let (x, y) = point(i, 1.0);
        let (tx, ty) = point(i, 1.22);
        let anchor = if tx < 375.0 {
            "end"
        } else if tx > 385.0 {
            "start"
        } else {
            "middle"
        };
        write!(out, "<path d=\"M380,148L{x:.2},{y:.2}\" stroke=\"#dbe6e8\"/><text x=\"{tx:.2}\" y=\"{ty:.2}\" text-anchor=\"{anchor}\" font-size=\"14\">{}</text>", escape(title)).unwrap();
    }
    for (p, profile) in profiles.iter().enumerate() {
        let color = PALETTE[p];
        for (i, value) in profile.values.iter().copied().enumerate() {
            if let Some(value) = value {
                let next = (i + 1) % PROFILE_AXES.len();
                let (x, y) = point(i, value);
                write!(
                    out,
                    "<circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"3\" fill=\"{color}\"/>"
                )
                .unwrap();
                if let Some(other) = profile.values[next] {
                    let (nx, ny) = point(next, other);
                    write!(out, "<path d=\"M{x:.2},{y:.2}L{nx:.2},{ny:.2}\" stroke=\"{color}\" stroke-width=\"2\"/>").unwrap();
                }
            }
        }
    }
    out.push_str("</svg></div><ul class=\"landing-profiles\">");
    for (index, p) in profiles.iter().enumerate() {
        let color = PALETTE[index];
        write!(out, "<li><span style=\"color:{color}\" aria-hidden=\"true\">●</span> <a href=\"#/record/{}/Overview\">{}</a></li>", escape(&p.id), escape(&p.name)).unwrap();
    }
    out.push_str("</ul><details><summary>View profile values</summary><table class=\"data\"><caption>Dataset property profile scores</caption><thead><tr><th scope=\"col\">Dataset</th>");
    for (_, axis) in PROFILE_AXES {
        write!(out, "<th scope=\"col\">{}</th>", escape(axis)).unwrap();
    }
    out.push_str("</tr></thead><tbody>");
    for p in profiles {
        write!(out, "<tr><th scope=\"row\">{}</th>", escape(&p.name)).unwrap();
        for value in p.values {
            let mark = value.map_or_else(|| "Unavailable".to_owned(), |v| format!("{v:.2}"));
            write!(out, "<td>{mark}</td>").unwrap();
        }
        out.push_str("</tr>");
    }
    out.push_str("</tbody></table></details></section>");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coverage_matches_the_catalog_edge_examples() {
        let cases: Vec<Value> = serde_json::from_str(include_str!(
            "../../../../tests/fixtures/optical-band-edges.json"
        ))
        .unwrap();
        for case in cases {
            let source = &case["source"];
            assert_eq!(
                case["group"],
                wavelength_group(std::slice::from_ref(source)),
                "{case}"
            );
        }
    }

    #[test]
    fn diagnostic_examples_follow_catalog_identifiers_regardless_of_score() {
        let mut landing = Landing::default();
        for index in (0..7).rev() {
            let value = f64::from(index) / 6.0;
            landing.observe(&json!({"id":format!("example_{index}"),"tier":"public"}),
                &json!({"card":{"alignment":{"profile_scores":{"integrity_risk":value,"noise_risk":value,"local_artefact_risk":value}}}}));
        }
        let result = landing.finish();
        let charts = result["charts"].as_str().unwrap();
        assert!(charts.contains("#/record/example_0/Overview"));
        assert!(!charts.contains("#/record/example_6/Overview"));
    }
}
