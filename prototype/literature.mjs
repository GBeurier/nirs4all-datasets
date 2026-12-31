// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

const protocolFields = [
    "split",
    "population",
    "grain",
    "model",
    "preprocessing",
];

export function filterReported(rows, target, metric) {
    return rows.filter(
        (row) =>
            (!target || row.target === target) &&
            (!metric || row.metric === metric),
    );
}

export function literatureSummary({ papers }) {
    const reported = papers.flatMap((paper) => paper.reported ?? []);
    const paper = papers.find((item) => item.reported?.length);
    if (!paper) return { count: 0, paper: null, samples: [] };
    const [first] = paper.reported;
    const series = paper.reported.filter(
        (row) =>
            row.target === first.target &&
            row.locator === first.locator &&
            protocolFields.every((field) => row[field] === first[field]),
    );
    const metrics = new Set();
    const samples = [];
    for (const row of series) {
        if (metrics.has(row.metric)) continue;
        metrics.add(row.metric);
        samples.push(row);
        if (samples.length === 3) break;
    }
    return { count: reported.length, paper, samples };
}

export function reportedValue(row) {
    const unit =
        row.unit && row.unit !== "1"
            ? row.unit === "%"
                ? "%"
                : " " + row.unit
            : "";
    const dispersion =
        row.dispersion_sd != null ? " ± " + row.dispersion_sd : "";
    return row.value + dispersion + unit;
}

export function metricName(metric) {
    return (
        {
            R2: "R²",
            pearson_r_squared: "Pearson r²",
            squared_correlation: "Squared correlation",
        }[metric] ?? metric
    );
}
