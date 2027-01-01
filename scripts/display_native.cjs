// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
// Generate the public site's capabilities from the same Rust plans as the SDKs.
const fs = require("node:fs");
const path = require("node:path");
const wasm = require("../bindings/wasm/pkg-node/nirs4all_datasets_wasm.js");

const { datasets } = JSON.parse(wasm.browserCatalog());
const display = {};
for (const dataset of datasets) {
  const sources = dataset.sources.filter(s => s.status === "supported").map(s => s.id);
  for (const source of sources) wasm.resolveBrowserPlan(dataset.id, source);
  const nativeOnly = dataset.sources.filter(s => s.status === "native_only").map(s => s.id);
  sources.push(...nativeOnly);
  const info = JSON.parse(wasm.datasetInfo(dataset.id));
  const formats = {}, editions = {};
  for (const source of info.sources) {
    if (source.provider_format) formats[source.id] = source.provider_format;
    const plan = JSON.parse(wasm.standardPlan(dataset.id, source.id));
    if (plan.catalog_source) {
      editions[source.id] = {
        channels: plan.source.n_variables, unit: plan.source.axis_unit,
        min: plan.source.axis_min, max: plan.source.axis_max,
        catalogChannels: plan.catalog_source.n_variables,
      };
    }
  }
  display[dataset.id] = {
    originals: Boolean(dataset.original_request), sources,
    ...(nativeOnly.length && { nativeOnly }),
    ...(Object.keys(formats).length && { formats }),
    ...(Object.keys(editions).length && { editions }),
  };
}
const output = path.join(__dirname, "../catalog/display/native.json");
const content = JSON.stringify(display, null, 2) + "\n";
if (process.argv.includes("--check")) {
  if (fs.readFileSync(output, "utf8") !== content) throw Error("Run node scripts/display_native.cjs after building the WASM binding");
} else {
  fs.writeFileSync(output, content);
}

// Only expose input kinds for offline editions. No files or provider credentials.
const core = path.join(__dirname, "../crates/nirs4all-datasets-core/src");
const local = {};
for (const filename of ["delegates/local_recipes.json", "local_editions.json"]) {
  const entries = JSON.parse(fs.readFileSync(path.join(core, filename), "utf8"));
  for (const id of Object.keys(entries)) {
    if (display[id] || local[id]) throw Error("Overlapping local edition " + id);
    try {
      const info = JSON.parse(wasm.datasetInfo(id));
      if (info.access !== "local_only" || !info.inputs.length) throw Error("Invalid local policy " + id);
      local[id] = info.inputs;
    } catch (error) {
      if (filename !== "delegates/local_recipes.json" || !String(error).includes("requires native file access")) throw error;
      local[id] = ["originals"];
    }
  }
}
const localPath = path.join(__dirname, "../catalog/display/local-inputs.json");
const localContents = JSON.stringify(local, null, 2) + "\n";
if (process.argv.includes("--check")) {
  if (fs.readFileSync(localPath, "utf8") !== localContents) throw Error("Refresh the local input inventory");
} else {
  fs.writeFileSync(localPath, localContents);
}
