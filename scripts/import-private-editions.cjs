// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
// Materialize an offline index under ignored incoming/ using an authorized manifest inventory.
// Run with csv-parse 6 available via NODE_PATH. No payload reads, copy, service or rights grant.
const { execFileSync } = require("node:child_process");
const fs = require("node:fs");
const path = require("node:path");
const { createHash } = require("node:crypto");
const { parse } = require("csv-parse/sync");
const assert = require("node:assert/strict");

const [repo, root, list, out] = process.argv.slice(2);
assert(
    out,
    "Expected review checkout, manifest tree, relative manifest list and new private output directory",
);
const revision = "c2af293b0bc3e3ce564a68d8f76fcd55e6615f0c";
const hash = (data) => createHash("sha256").update(data).digest("hex");
function register(name) {
    const bytes = execFileSync(
        "git",
        [
            "-C",
            repo,
            "show",
            revision + ":integration/curation/" + name + ".csv",
        ],
        { maxBuffer: 8e6 },
    );
    const rows = parse(bytes, {
        delimiter: ";",
        columns: true,
        bom: true,
        skip_empty_lines: true,
    });
    const map = new Map(rows.map((row) => [row.dataset_id, row]));
    assert.equal(map.size, rows.length);
    return map;
}
function relative(name) {
    assert(
        !/[\\:\x00-\x1f]/.test(name) &&
            name.split("/").every((p) => p && p !== "." && p !== ".."),
        "Unsafe inventory entry",
    );
    return name;
}
process.umask(0o077);
const destination = path.join(
    fs.realpathSync(path.dirname(out)),
    path.basename(out),
);
assert(destination.startsWith(fs.realpathSync("incoming") + path.sep));
const results = register("delegates/results"),
    routes = register("delegates/routes"),
    catalog = register("catalog");
const entries = JSON.parse(fs.readFileSync("catalog/index.json")).datasets;
const manifests = new Map();
for (const name of fs.readFileSync(list, "utf8").trimEnd().split(/\r?\n/)) {
    const file = fs.realpathSync(path.join(root, relative(name)));
    assert(file.startsWith(fs.realpathSync(root) + path.sep));
    const bytes = fs.readFileSync(file);
    const m = JSON.parse(bytes);
    assert(!manifests.has(m.dataset_id));
    manifests.set(m.dataset_id, { m, digest: hash(bytes) });
}
const datasets = Object.create(null),
    reviews = Object.create(null);
let totalFiles = 0,
    totalBytes = 0;
for (const [key, r] of results) {
    const id = r.upstream_id,
        e = entries[id],
        route = routes.get(key),
        ref = catalog.get(key);
    assert.equal(r.delivery, "private_only");
    assert.equal(e.tier, "public_origin");
    assert.equal(route.upstream_id, id);
    assert.equal(ref.upstream_id, id);
    assert.equal(e.descriptor.versions.content, ref.version);
    assert(!datasets[id]);
    const { m, digest } = manifests.get(id);
    assert.equal(digest, r.manifest_sha256);
    assert.equal(m.processing_hash, r.processing_sha256);
    const files = m.files
        .filter((f) => f.path.startsWith("canonical/"))
        .map((f) => {
            assert.equal(f.role, "canonical");
            assert.match(f.sha256, /^[a-f0-9]{64}$/);
            assert(Number.isSafeInteger(f.size) && f.size >= 0);
            return {
                name: path.posix.basename(f.path),
                relpath: relative(f.path),
                directory_label: path.posix.dirname(f.path),
                sha256: f.sha256,
                size: f.size,
                file_id: null,
            };
        });
    assert.equal(new Set(files.map((f) => f.relpath)).size, files.length);
    assert.equal(files.length, Number(r.files));
    assert.equal(
        files.reduce((n, f) => n + f.size, 0),
        Number(r.bytes),
    );
    totalFiles += files.length;
    totalBytes += Number(r.bytes);
    datasets[id] = { ...e, files };
    reviews[id] = {
        content: ref.version,
        delivery: r.delivery,
        scope: r.scope,
        processing_sha256: m.processing_hash,
        manifest_sha256: digest,
        public_action: route.public_action,
        additional_inputs: Number(route.additional_inputs),
        prepared_targets: Number(r.targets),
        descriptor_targets: e.descriptor.variables.filter(
            (v) => v.role === "target",
        ).length,
    };
}
assert.equal(results.size, manifests.size);
fs.mkdirSync(destination, { mode: 0o700 });
function save(file, value) {
    fs.writeFileSync(
        path.join(destination, file),
        JSON.stringify(value, null, 2) + "\n",
        { flag: "wx", mode: 0o600 },
    );
}
save("index.json", { schema: "1.0", n_datasets: results.size, datasets });
save("review.json", { revision, totalFiles, totalBytes, reviews });
console.log({ datasets: results.size, totalFiles, totalBytes });
