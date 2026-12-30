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
  display[dataset.id] = { originals: Boolean(dataset.original_request), sources };
}
const output = path.join(__dirname, "../catalog/display/native.json");
const content = JSON.stringify(display, null, 2) + "\n";
if (process.argv.includes("--check")) {
  if (fs.readFileSync(output, "utf8") !== content) throw Error("Run node scripts/display_native.cjs after building the WASM binding");
} else {
  fs.writeFileSync(output, content);
}
