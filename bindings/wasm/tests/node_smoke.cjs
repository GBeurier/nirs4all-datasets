// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
// Node smoke test for the WASM binding. Run after `wasm-pack build bindings/wasm
// --target nodejs --out-dir pkg-node`:  `node bindings/wasm/tests/node_smoke.cjs`.
const assert = require("node:assert");
const { execFileSync } = require("node:child_process");
const { mkdtempSync, readFileSync, rmSync, writeFileSync } = require("node:fs");
const { tmpdir } = require("node:os");
const path = require("node:path");
const wasm = require("../pkg-node/nirs4all_datasets_wasm.js");
const repoRoot = path.resolve(__dirname, "../../..");

const indexObject = {
  schema: "1.0",
  n_datasets: 1,
  datasets: {
    demo: {
      tier: "public",
      dataverse: { instance: "https://dv.example", doi: "10.70112/ABC", dataset_version: "1.0" },
      files: [{ name: "X.parquet", relpath: "canonical/sources/X.parquet", directory_label: "canonical/sources", sha256: "aa", size: 9, file_id: 42 }],
      origins: [{ kind: "zenodo", mode: "canonical", locator: "10.5281/zenodo.5", access: "open" }],
      retrieval: {
        schema_version: "1.0",
        status: "raw_reproducible",
        routes: [{ id: "official", method: "raw_retrieve", provider: "url", locator: "https://example.test/raw.csv", resources: [{ id: "raw", selector: { kind: "direct_url", value: "https://example.test/raw.csv" } }] }],
      },
      descriptor: {
        id: "demo",
        sources: [{ source_id: "X", modality: "NIR" }],
        variables: [{ name: "target", role: "target", type: "numeric" }],
        ids: { sample_id: "sample_id" },
      },
    },
  },
};
const index = JSON.stringify(indexObject);

const resolved = JSON.parse(wasm.resolve(index, "demo"));
assert.strictEqual(resolved.id, "demo");
assert.strictEqual(resolved.tier, "public");
assert.strictEqual(resolved.files[0].file_id, 42);
assert.strictEqual(resolved.retrieval.status, "raw_reproducible");
assert.strictEqual(resolved.retrieval.routes[0].resources[0].selector.kind, "direct_url");
assert.strictEqual(resolved.descriptor.id, "demo");
assert.strictEqual(resolved.descriptor.sources[0].source_id, "X");
assert.strictEqual(resolved.descriptor.variables[0].role, "target");

// SHA-256("abc")
assert.strictEqual(
  wasm.sha256(Buffer.from("abc")),
  "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
);

assert.throws(() => wasm.resolve(index, "nope"));

// Actual WASM owner API, with a deliberately tiny synthetic original table.
const canopy = "canopy_treatment_2009_2016_to_cedar_ecosis";
const catalog = JSON.parse(wasm.browserCatalog());
assert.strictEqual(catalog.schema, "nirs4all.datasets.public-origin-catalog.v1");
assert(catalog.datasets.every(item => item.tier === "public"));
const assays = JSON.parse(wasm.datasetInfo("excipient_raman"));
assert.strictEqual(assays.sources[1].provider_format, "WinSpec SPE 2.2");
const historical = JSON.parse(wasm.datasetInfo("chembl_ir_raman_multiblock"));
assert.deepStrictEqual(historical.sources.map(s => s.variables), [512, 512]);
assert.deepStrictEqual(historical.inputs, ["standard_tables"]);
assert.strictEqual(JSON.parse(wasm.standardPlan(historical.dataset_id, "X1")).catalog_source.n_variables, 291);
const cocoa = catalog.datasets.find(item => item.id === "cocoa_scenes");
assert.strictEqual(cocoa.sources.length, 6);
assert(cocoa.sources.every(source => source.status === "native_only"));
assert.throws(() => wasm.resolveBrowserPlan(cocoa.id, "X1"), /native library/);
assert.deepStrictEqual(JSON.parse(wasm.datasetInfo(cocoa.id)).inputs, ["standard_tables"]);
const kaiser = JSON.parse(wasm.resolveBrowserPlan("new_dec26_s0525", "X"));
assert.strictEqual(kaiser.access, "local_only");
assert(kaiser.resources.every(file => file.sha256.length === 64 && file.relative_path.endsWith("0000.parquet")));
assert.deepStrictEqual(JSON.parse(wasm.datasetInfo(kaiser.dataset_id)).inputs, ["originals", "canonical"]);
const butter = catalog.datasets.find(item => item.id === "padua_butter_nir");
assert.strictEqual(butter.sources.filter(s => s.status === "supported").length, 4);
assert.strictEqual(butter.original_request.route.resources[0].sha256.length, 64);
const local = JSON.parse(wasm.standardPlan(butter.id, "X2"));
assert.deepStrictEqual(local.resources.map(file => file.name).sort(), ["M.csv", "X2.csv", "Y.csv"]);
assert(local.resources.every(file => file.size_bytes > 0 && file.sha256.length === 64));
assert.throws(() => wasm.prepareStandardTables(butter.id, "X2",
  local.resources.map(file => ({name: file.name, bytes: new Uint8Array([0])}))), /checksum mismatch/);
assert.throws(() => wasm.standardPlan(butter.id, "other"), /unknown source/);
assert.throws(() => wasm.getTable(butter.id, "X2", new Uint8Array([0])), /checksum mismatch/);
const manual = catalog.datasets.find(item => item.access === "manual");
assert.strictEqual(manual.original_request, null);
assert.match(manual.origin, /^https:\/\/doi.org\//);
const privatePlan = wasm.resolveBrowserPlan("nir_atr_archive", "X1");
assert.strictEqual(JSON.parse(privatePlan).access, "local_only");
assert(!catalog.datasets.some(item => item.id === "nir_atr_archive"));
assert.throws(() => wasm.prepareBrowserDataset(privatePlan, []), /complete local origin/);
assert.throws(() => wasm.resolveBrowserPlan("rewetspecs", "X1"), /native filesystem/);
const plan = wasm.resolveBrowserPlan(canopy, "X");
const original = new TextEncoder().encode("Experiment,Treatment, 485 (nm) wavelength ,560 (nm) wavelength ,660 (nm) wavelength,830 (nm) wavelength,1650 (nm) wavelength ,PLOT,Note\ne244,Control,-0.0,0.2,,0.4,0.5,1,first\ne244,Insecticide,0.6,0.7,0.8,0.9,1.0,2,second\n");
const originals = [{name: "e244_multispec_raw_data.csv", bytes: original}];
const prepared = wasm.prepareBrowserDataset(plan, originals);
assert(prepared.files[0].bytes instanceof Uint8Array);
const table = wasm.getTable(canopy, "X", original);
assert.deepStrictEqual(table, prepared);
assert.strictEqual(table.provenance.csv_sha256, wasm.sha256(table.files[0].bytes));
assert.strictEqual(table.spec.sources[0].input, table.files[0].name);
assert.throws(() => wasm.getTable(canopy, "invalid-source", original));
assert.strictEqual(prepared.spec.params.na.policy, "ignore");
assert.strictEqual(prepared.spec.sample_index.observation_id, "observation_id");
assert.strictEqual(prepared.provenance.ids.sample_id_available, false);
assert.strictEqual(prepared.provenance.alignment_level, "observation");
assert.strictEqual(prepared.provenance.downloads[0].sha256, wasm.sha256(original));
assert.strictEqual(prepared.provenance.downloads[0].integrity, "observed-unpinned");
const corn = "corn_eigenvector_nir";
assert.strictEqual(JSON.parse(wasm.resolveBrowserPlan(corn, "X1")).access, "local_only");
assert.deepStrictEqual(JSON.parse(wasm.datasetInfo(corn)).inputs, ["originals", "standard_tables"]);
for (const id of [corn, "au_formulations_ir", butter.id]) {
  const {default: {source}} = JSON.parse(wasm.datasetInfo(id));
  const names = JSON.parse(wasm.standardPlan(id, source)).resources;
  assert.throws(() => wasm.getSelectedTable(id, "{}",
    names.map(({name}) => ({name, bytes: new Uint8Array([0])}))), /checksum mismatch/);
}

const choices = JSON.parse(wasm.datasetInfo(canopy));
assert.strictEqual(choices.schema, "nirs4all.datasets.choices.v1");
assert.strictEqual(choices.dataset_id, canopy);
assert.strictEqual(choices.default.source, "X");
assert.ok(!("partitions" in choices));
assert.ok(!("partition" in choices.default));
assert.deepStrictEqual(choices.views.map(view => view.id), ["measurements", "signals"]);
assert.throws(() => wasm.datasetInfo("no-such-dataset"));

const defaultTable = wasm.getSelectedTable(canopy, "{}", originals);
assert.deepStrictEqual(defaultTable.spec, prepared.spec);
assert.deepStrictEqual(defaultTable.lock.selection, choices.default);
const signalRequest = JSON.stringify({
  version: choices.versions[0].id,
  source: "#1",
  view: "signals",
});
const signals = wasm.getSelectedTable(canopy, signalRequest, originals);
const replay = wasm.replaySelectedTable(canopy, JSON.stringify(signals.lock), originals);
assert.deepStrictEqual(replay, signals);
for (const field of ["dataset_id", "datasets_version", "csv_sha256", "io_spec_sha256", "recipe_sha256"]) {
  const changed = {...signals.lock, [field]: "changed"};
  assert.throws(() => wasm.replaySelectedTable(canopy, JSON.stringify(changed), originals));
}
assert.strictEqual(signals.lock.schema, "nirs4all.datasets.lock.v1");
assert.strictEqual(signals.lock.dataset_id, canopy);
assert.deepStrictEqual(signals.lock.selection, {...choices.default, view: "signals"});
assert.deepStrictEqual(signals.provenance.selection, signals.lock.selection);
assert.deepStrictEqual(signals.files, prepared.files);
assert.deepStrictEqual(signals.record_sets, prepared.record_sets);
assert(prepared.spec.sources[0].columns.some(column => column.role === "targets"));
assert.deepStrictEqual(signals.spec.sources[0].columns,
  prepared.spec.sources[0].columns.map(column => column.role === "targets" ? {...column, role: "ignore"} : column));
assert.deepStrictEqual(signals.lock.inputs, [{name: originals[0].name, sha256: wasm.sha256(original)}]);
assert.strictEqual(signals.lock.csv_sha256, wasm.sha256(signals.files[0].bytes));
assert.strictEqual(signals.provenance.io_spec_sha256, signals.lock.io_spec_sha256);
assert.notStrictEqual(signals.lock.io_spec_sha256, defaultTable.lock.io_spec_sha256);
assert.throws(() => wasm.getSelectedTable(canopy, '{ "source": "#2" }', originals));
assert.throws(() => wasm.getSelectedTable(canopy, signalRequest, []));

const bridgeIndex = readFileSync(path.join(repoRoot, "tests/goldens/nonpython_bridge/index.json"), "utf8");
const bridgeExpected = JSON.parse(readFileSync(path.join(repoRoot, "tests/goldens/nonpython_bridge/resolved_contract.json"), "utf8"));
const bridgeResolved = JSON.parse(wasm.resolve(bridgeIndex, "bridge_native"));
assert.deepStrictEqual(bridgeResolved, bridgeExpected);
assert.strictEqual(bridgeResolved.descriptor.retrieval.status, bridgeResolved.retrieval.status);
assert.strictEqual(bridgeResolved.descriptor.sources.length, 2);
assert.strictEqual(bridgeResolved.descriptor.splits[0].path, "canonical/splits/original.parquet");

const tmp = mkdtempSync(path.join(tmpdir(), "n4ds-wasm-"));
try {
  const indexPath = path.join(tmp, "index.json");
  writeFileSync(indexPath, JSON.stringify(indexObject, null, 2) + "\n");
  const cliOut = execFileSync(
    "cargo",
    ["run", "--quiet", "-p", "nirs4all-datasets-cli", "--", "resolve", "--index", indexPath, "demo"],
    { cwd: repoRoot, encoding: "utf8" },
  );
  assert.deepStrictEqual(JSON.parse(cliOut), resolved);
  const file = path.join(tmp, originals[0].name);
  writeFileSync(file, original);
  const out = path.join(tmp, "native");
  const cli = (...args) => execFileSync("cargo",
    ["run", "--quiet", "-p", "nirs4all-datasets-cli", "--", "get", canopy, "--path", file, ...args],
    { cwd: repoRoot, encoding: "utf8" });
  cli("--view", "signals", "--out", out);
  const nativeLock = readFileSync(path.join(out, "dataset.lock.json"), "utf8");
  assert.deepStrictEqual(wasm.replaySelectedTable(canopy, nativeLock, originals), signals);
  const wasmLock = path.join(tmp, "browser.lock.json");
  writeFileSync(wasmLock, JSON.stringify(signals.lock));
  cli("--locked", wasmLock, "--out", path.join(tmp, "replay"));
  assert.deepStrictEqual(JSON.parse(nativeLock), signals.lock);
} finally {
  rmSync(tmp, { recursive: true, force: true });
}

assert.match(wasm.abiVersion(), /^\d/);
console.log("wasm node smoke OK");
