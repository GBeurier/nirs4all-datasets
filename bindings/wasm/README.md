<!-- SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later -->
# @nirs4all/datasets-wasm

WASM binding over the `nirs4all-datasets` acquisition core. **Scoped to metadata +
small public datasets**: it resolves the descriptor+download contract from the distributable
`catalog/index.json` and computes SHA-256, but does not itself download large files —
in the browser, Dataverse CORS is per-instance, there is no real filesystem, and
dataset size is bounded (see `migration_ABI_C.md` §4). The native bindings (Python / R
/ Octave-MATLAB) do the byte download + caching.

```js
const wasm = require("@nirs4all/datasets-wasm"); // or `import` for the web target
const index = await (await fetch(INDEX_URL)).text();       // catalog/index.json
const contract = JSON.parse(wasm.resolve(index, "corn_eigenvector_nir"));
// contract.descriptor.sources / variables -> neutral dataset metadata
// contract.files[i].sha256  -> verify a blob you fetched yourself:
const ok = wasm.sha256(new Uint8Array(buf)) === contract.files[0].sha256;
```

## Public original-source acquisition

The separate additive public-origin API does not require hosted dataset assets.
`browserCatalog()` returns embedded public descriptor metadata with explicit
per-source applicability. `resolveBrowserPlan(id, sourceId)` names the original
resources for a supported source. The host downloads only those resources, then
passes `{name, bytes: Uint8Array}` inputs to `prepareBrowserDataset(planJson, files)`.
Pass its `files`, `record_sets` and unchanged `spec` to IO's `assembleDataset`.
The host controls network access, storage and upload. For a provider inventory such as Mendeley,
resolve the exact filenames at the versioned provider locator or use local originals. A resource
with a null URL has no direct download link.

An alternative local input is a reviewed set of standard tables. Inspect the resource names,
sizes and digests before selecting files. The Rust owner verifies them again during preparation.

```js
const id = "padua_butter_nir";
const plan = JSON.parse(wasm.standardPlan(id, "X1"));
const files = await Promise.all(plan.resources.map(async ({ name }) => ({
  name, bytes: new Uint8Array(await selectedFiles.get(name).arrayBuffer())
})));
const prepared = wasm.prepareStandardTables(id, "X1", files);
```

Here `selectedFiles` is a host-provided map of names to browser File objects.

`getTable(id, sourceId, bytes)` combines resolution and preparation for a single
original. Use `prepareBrowserDataset` with every named resource from the plan
when the recipe declares separate lookup tables. The
`public-reference-workbook-v1` profile decodes the pinned Butter
workbook and joins the selected instrument to the reference sheet by ID.
See [native public datasets](../../docs/NATIVE.md) for examples and scope.

## Select a dataset view

`datasetInfo(id)` returns JSON with the installed version, sources, views,
partitions and defaults. Pass optional `version`, `source`, `view` and
`partition` string selectors in the JSON argument to
`getSelectedTable(id, selectionJson, files)`. Use a catalog ID or a one-based
position such as `"#1"`. Use the source ID from `datasetInfo` to resolve the
original resource names with `resolveBrowserPlan`.

```js
const id = "canopy_treatment_2009_2016_to_cedar_ecosis";
const choices = JSON.parse(wasm.datasetInfo(id));
const selection = { source: choices.default.source, view: "signals" };
const plan = JSON.parse(wasm.resolveBrowserPlan(id, selection.source));
const originals = await Promise.all(plan.resources.map(async ({ name }) => ({
  name, bytes: new Uint8Array(await selectedFiles.get(name).arrayBuffer())
})));
const selected = wasm.getSelectedTable(id, JSON.stringify(selection), originals);
const replay = wasm.replaySelectedTable(id, JSON.stringify(selected.lock), originals);
```

For a local-only dataset, inspect `datasetInfo(id)` and use the listed
`inputs`. With `originals`, select the files in `resolveBrowserPlan`.
For `standard_tables` or `canonical`, select those in `standardPlan`.
Supply the complete set of resource names and byte arrays to
`getSelectedTable`. Preserve the relative subdirectory names in canonical
plans. The host supplies authorized bytes and chooses its own memory budget.
Use a native build for `rewetspecs`, `cryptogam_mask_means` and large inventories.

The result includes the prepared `files`, `record_sets`, IO `spec` and
`provenance`, plus `lock` with the resolved catalog IDs and input and output
fingerprints. Pass the selected spec to IO for assembly. The `signals` view
assigns target columns the IO role `ignore` while preserving the original values
in the prepared files. Only replayable partitions appear in the list.

## Preparation profiles

The initial `public-single-table-v1` profile uses the existing owner recipes and
IO's table reader. It preserves axis aliases, target maps, sample/observation
identity, missing cells and original metadata. Selected recipes exclude rows missing a value in the declared filter column
or rows missing every spectral value. The `public-joined-table-v1`
profile uses IO to join one spectral table to its declared UTF-8 CSV lookups
by key with many-to-one cardinality. It retains spectral row order and reports
lookup coverage in provenance. The recipe controls whether unmatched
observations are allowed. Select one source at a time. Named recipes also cover
EcoSIS duplicate groups, native Raman grids, measured CSV files, Dryad archives and
Mendeley workbooks. The catalog gives an explicit reason for unsupported origin
preparation. CORS and provider reachability depend on the
individual origin.

Supported routes include selected EcoSIS recipes and the
existing Zenodo NeoSpectra soil CSV recipe. Soil keeps the native recipe's
per-scan observation identities; the repeated layer UUID remains metadata,
not an inferred specimen group. Its profile descriptor declares this generated
identity explicitly and provenance retains the original catalog declaration.
The index and existing `resolve()` results are not rewritten. Declared numeric
targets with unsupported nonnumeric/censored content are refused, never
silently recast as categories.

The workbook profile checks the expected SHA-256 before decoding. Unpinned
originals retain the actual digest as `observed-unpinned`. Canonical
checksums apply only to the historical canonical files. The original-source
profile records `canonical_identity_claimed` as false.

Check the public metadata projection in the installed project environment with
`cargo run --locked --manifest-path scripts/native-catalog/Cargo.toml -- --check` from the root.
After building, `node scripts/stage_wasm_package.cjs bindings/wasm/pkg-web`
stages the exact locked Rust license closure. The release workflow does the same
for `pkg-node` before packing; generated legal files are part of the distribution.

Build the browser package used by `nirs4all-web`:

```bash
wasm-pack build bindings/wasm --release --target web --out-dir pkg --scope nirs4all
```

Build and test the Node package:

```bash
wasm-pack build bindings/wasm --release --target nodejs --out-dir pkg-node --scope nirs4all
node bindings/wasm/tests/node_smoke.cjs
```

`wasm-pack` derives the local generated package name from the crate
(`@nirs4all/nirs4all-datasets-wasm`). The release workflow rewrites it to the
published npm package name shown above.
