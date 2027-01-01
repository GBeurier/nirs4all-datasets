// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import {
    filterReported,
    literatureSummary,
    reportedValue,
} from "./literature.mjs";

test("filters by exact target and metric, preserving article order and a reported zero", () => {
    const rows = [
        { target: "Moisture", metric: "RMSE", value: "0" },
        { target: "Moisture", metric: "R2", value: "0.91" },
        { target: "Sugar", metric: "RMSE", value: "0.1" },
    ];
    assert.deepEqual(filterReported(rows, "Moisture", "RMSE"), [rows[0]]);
    assert.deepEqual(filterReported(rows, "", "RMSE"), [rows[0], rows[2]]);
    assert.equal(reportedValue(rows[0]), "0");
    assert.equal(
        reportedValue({ value: "1.20", dispersion_sd: "0.00", unit: "%" }),
        "1.20 ± 0.00%",
    );
});

test("overview highlights stay within one paper, target and study protocol", () => {
    const first = {
        target: "Water",
        metric: "RMSE",
        locator: "Table 2",
        population: "A",
        split: "CV",
        model: "PLS",
    };
    const exact = { ...first, metric: "R2" };
    const paper = {
        reported: [
            first,
            { ...first, metric: "MAE", split: "Test" },
            { ...first, metric: "MAE", population: "B" },
            { ...first, metric: "MAE", locator: "Table 3" },
            exact,
            { ...exact },
        ],
    };
    assert.deepEqual(
        literatureSummary({ papers: [{}, paper, { reported: [first] }] }),
        {
            count: 7,
            paper,
            samples: [first, exact],
        },
    );
    assert.deepEqual(literatureSummary({ papers: [{}] }), {
        count: 0,
        paper: null,
        samples: [],
    });
});

test("public artifact binds literature to content editions and carries article fields only", () => {
    const read = (file) =>
        JSON.parse(readFileSync(new URL(file, import.meta.url), "utf8"));
    const literature = read("../catalog/display/literature.json");
    const { datasets } = read("../catalog/index.json");
    const allowed = new Set([
        "target",
        "metric",
        "value",
        "unit",
        "dispersion_sd",
        "model",
        "preprocessing",
        "split",
        "population",
        "grain",
        "locator",
        "protocol_locator",
        "n_calibration",
        "n_validation",
        "latent_variables",
        "predictors",
        "scope",
        "edition",
    ]);
    const resultScopes = new Set([
        "article_only",
        "study_only",
        "study_subset",
        "additional_inputs",
        "simulated_sensor",
    ]);
    assert.equal(Object.keys(literature).length, 209);
    let links = 0;
    let results = 0;
    for (const [id, record] of Object.entries(literature)) {
        const descriptor = datasets[id]?.descriptor;
        if (descriptor) {
            assert.equal(record.content, descriptor.versions.content);
            assert.ok(["public", "public_origin"].includes(descriptor.tier));
        } else {
            const study = read("../catalog/studies.json").studies.find(
                (s) => s.id === id,
            );
            assert.equal(record.study, study.id);
            assert.equal(record.origin, study.url);
            assert.ok(!study.dataset && !study.duplicate_of);
        }
        assert.equal(
            new Set(record.papers.map((paper) => paper.doi ?? paper.report))
                .size,
            record.papers.length,
        );
        for (const paper of record.papers) {
            links++;
            assert.doesNotMatch(paper.title, /<[^>]+>/);
            if (paper.report) assert.equal(paper.report, "report:eur16095");
            else assert.match(paper.doi, /^10\.\d{4,9}\/[a-z\d._()/+;:<>-]+$/i);
            if (paper.association.startsWith("previous_")) {
                assert.match(paper.scope, /^\d+\.\d+\.\d+$/);
                assert.equal(paper.reported, undefined);
            }
            for (const row of paper.reported ?? []) {
                results++;
                assert.ok(Object.keys(row).every((key) => allowed.has(key)));
                assert.ok(resultScopes.has(row.scope));
                assert.ok(Number.isFinite(Number(row.value)));
            }
        }
    }
    assert.equal(links, 325);
    assert.equal(results, 1661);
    const tree = literature.dryad_tree_tissue_nsc_nir_manual.papers.find(
        (paper) => paper.doi === "10.1111/2041-210x.12391",
    );
    assert.equal(tree.reported.length, 54);
    assert.ok(tree.reported.every((row) => row.scope === "article_only"));
    assert.ok(
        literature.corn_eigenvector_nir.papers.some(
            (paper) => paper.reported?.length > 0,
        ),
    );
});
