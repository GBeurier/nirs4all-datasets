// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
// Maintainer import. Only digests and controlled review decisions enter Git.
// Supply the versioned curation checkout, revision, keyed directory, historical
// view directory and a fresh private destination. Run at the repository root.
"use strict";
const fs = require("node:fs");
const { join } = require("node:path");
const { execFileSync } = require("node:child_process");
const { createHash } = require("node:crypto");
const assert = require("node:assert/strict");
const { parse } = require("csv-parse/sync");
const { stringify } = require("csv-stringify/sync");
const [repo, ref, keyed, legacy, out] = process.argv.slice(2);
assert(
    out && /^[a-f0-9]{40}$/.test(ref),
    "Expected checkout, Git SHA, keyed root, historical root and output",
);
const digest = (b) => createHash("sha256").update(b).digest("hex");
const rows = (data, columns = true) =>
    parse(data, { columns, bom: true, delimiter: ";", skip_empty_lines: true });
const table = (name) =>
    rows(
        execFileSync(
            "git",
            [
                "-C",
                repo,
                "show",
                ref + ":integration/curation/" + name + ".csv",
            ],
            { maxBuffer: 24e6 },
        ),
    );
const load = (path) => JSON.parse(fs.readFileSync(path));
function unique(list, key) {
    const index = new Map();
    for (const item of list) {
        const id = key(item);
        assert(id && !index.has(id), "Absent or repeated review key");
        index.set(id, item);
    }
    return index;
}
const entries = unique(table("catalog"), (x) => x.dataset_id);
const cat = load("catalog/index.json").datasets;
const pairs = table("pairings");
const changes = table("pairs/changes");
const lookup = (x) => entries.get(x.dataset_id).upstream_id;
const identity = (x) => x.observation_id;
const read = (id, name) =>
    fs.readFileSync(join("datasets", id, "raw", name + ".csv"));
const resource = (bytes) => ({
    sha256: digest(bytes),
    size_bytes: bytes.length,
});
function keyedY(record) {
    assert(/^[a-z0-9_-]+$/i.test(record.legacy_id));
    const data = fs.readFileSync(join(keyed, record.legacy_id, "Y.csv"));
    assert.equal(digest(data), record.keyed_sha256);
    return data;
}
// Historical instrument views have independent observation IDs. A sample
// code alone repeats across instruments. Match all four provider fields.
function uva(id, views) {
    const key = (x) =>
        JSON.stringify([x.instrument_code, x.source_file, x.sample_id, x.nr]);
    const current = unique(rows(read(id, "M")), key);
    const targets = unique(rows(read(id, "Y")), identity);
    const columns = Object.keys(targets.values().next().value);
    const used = new Set();
    for (const view of views) {
        const revised = unique(rows(keyedY(view)), identity);
        let added = 0;
        for (const x of rows(
            fs.readFileSync(join(legacy, view.legacy_id, "M.csv")),
        )) {
            const mapped = current.get(key(x));
            assert(mapped && !used.has(mapped.observation_id));
            const y = targets.get(mapped.observation_id);
            const next = revised.get(x.observation_id);
            assert(y && next);
            used.add(mapped.observation_id);
            for (const column of columns.filter(
                (c) => c !== "observation_id",
            )) {
                const value = next[column].trim();
                if (y[column]) assert.equal(y[column], value);
                else if (value) added++;
                y[column] = value;
            }
        }
        assert.equal(
            added,
            /_(neospectra|scio)_/.test(view.legacy_id) ? 405 : 0,
        );
    }
    assert.equal(used.size, targets.size);
    assert.equal(current.size, targets.size);
    return Buffer.from(
        stringify([...targets.values()], {
            header: true,
            columns,
            delimiter: ";",
        }),
    );
}
fs.mkdirSync(out, { mode: 0o700 });
const editions = {};
for (const [id, views] of Object.entries(
    Object.groupBy(pairs, lookup),
).sort()) {
    assert(cat[id]);
    const old = read(id, "Y");
    const exact =
        views.length === 1 && digest(old) === views[0].source_y_sha256;
    const merged = id === "figshare_uva_illicit_drugs_avg_nir";
    if (!exact && !merged) {
        // Already keyed consolidated views. Never substitute a legacy keyspace.
        assert.equal(rows(old, false)[0][0], "observation_id");
        for (const v of views) keyedY(v);
        continue;
    }
    const files = { "Y.csv": merged ? uva(id, views) : keyedY(views[0]) };
    const mHashes = changes
        .filter((x) => lookup(x) === id && x.keyed_m_sha256)
        .map((x) => x.keyed_m_sha256);
    if (mHashes.length) {
        files["M.csv"] = fs.readFileSync(
            join(keyed, views[0].legacy_id, "M.csv"),
        );
        assert(mHashes.every((hash) => digest(files["M.csv"]) === hash));
    }
    const m = unique(rows(files["M.csv"] || read(id, "M")), identity);
    const y = unique(rows(files["Y.csv"]), identity);
    assert.equal(y.size, m.size);
    for (const key of m.keys()) assert(y.has(key), id);
    const dir = join(out, id);
    fs.mkdirSync(dir, { mode: 0o700 });
    const replacements = {};
    for (const [name, data] of Object.entries(files)) {
        const before = read(id, name[0]);
        replacements[name] = {
            prior_sha256: digest(before),
            ...resource(data),
        };
        fs.writeFileSync(join(dir, name), data, { mode: 0o600 });
    }
    const proof = [...new Set(views.map((x) => x.decision))].sort();
    editions[id] = { proof, replacements };
}
fs.writeFileSync(
    "catalog/reviewed-tables.json",
    JSON.stringify(editions, null, 2) + "\n",
);
console.log(
    "Verified observation keys for",
    Object.keys(editions).length,
    "standard editions",
);
