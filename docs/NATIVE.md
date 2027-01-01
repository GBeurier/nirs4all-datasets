# Native datasets

The Rust workspace provides the same original-file requests and preparation plans to the
[Python](../bindings/python/README.md), [R](../bindings/r/README.md),
[Octave](../bindings/matlab/README.md) and [WASM](../bindings/wasm/README.md) packages.
R and Octave link the C ABI. JavaScript supplies original bytes and controls storage.
The standalone CLI uses the same Rust libraries. These are separate packages.
Installing Core alone does not install these bindings.

## Select and replay an installed edition

Datasets 0.9.0 uses [Formats 0.8.0](https://github.com/GBeurier/nirs4all-formats)
and IO 0.9.0. See the [release train](../release/train-v1.toml).

```sh
n4ds info padua_butter_nir
n4ds get padua_butter_nir
n4ds get padua_butter_nir --source Aurora --view signals --out aurora
n4ds get padua_butter_nir --source '#2' --view signals --out aurora-by-number
n4ds info rocha_ceot_2019
n4ds get rocha_ceot_2019 --partition original --out pear
n4ds get rocha_ceot_2019 --locked pear/dataset.lock.json --out replay
```

`info` is offline. It lists the installed content version, accepted inputs, source IDs,
views, targets and usable partitions. Each list uses one-based positions. Quote
`'#2'` in a shell or use `2`. A source ID has precedence over a number or a
unique instrument name. A plan or lock records the resolved source ID. A version
selector cannot retrieve a historical edition missing from this installation.

`get` uses the first declared source and the `measurements` view. Without `--out`
it creates a new directory named after the dataset. `--path` supplies files
offline. When `inputs` lists only `standard_tables`, provide those verified files
locally. A local-only recipe also requires its authorized inputs.
When both representations share a local directory, a complete provider inventory takes
priority. An invalid provider checksum stops preparation. To select the prepared edition
explicitly, use a separate folder. In WASM, supply exactly one named input set.

The `provider_format` field identifies the input format when the recipe documents it.
For ChEMBL, the catalog describes 291 calculated modes per source. The historical CSV
edition has 512 sampled coordinates from 0 to 4,000 cm⁻¹. Its plan keeps both
`catalog_source` and the effective `source`. The two grids are distinct.

The `signals` view marks the target columns as `ignore` in IO. The CSV still
contains the original values and must be handled under the same access policy.

A partition is opt-in. The [partition declarations](../crates/nirs4all-datasets-core/src/partitions.json)
use IO column assignments with explicit labels. Unknown labels fail materialization.
Rocha's training and test files preserve their membership. The cucurbit
prediction set maps to IO's prediction block. The herbs retain a distinct
validation block. Butter has no bundled assignment. Its `info` output omits the entire
`partitions` field. The default has no `partition` key. Likewise, datasets without
targets omit both `targets` and the `signals` view.
A paper citation alone cannot establish sample membership. Pipeline-generated
folds and random state belong to the run.

`dataset.lock.json` binds the resolved selection, input digests, preparation profile,
package version, recipe, canonical IO spec and exported CSV. It contains no paths to
local input directories, tokens or download URLs. Replaying a lock replaces all
selectors. Supply the original files again for local replay. A mismatch prevents
export. Keep the lock alongside the run definition and the actual IO identity.
A lock cannot grant access, recover lost files or reproduce a fitted model on its own.
Use `wasm.replaySelectedTable(id, JSON.stringify(lock), files)` for the same checks in a browser with the original named byte buffers.

The portable entry point after acquisition is `io.json` plus its named files.
Rust callers can consume `BrowserPrepared::assemble()` to invoke IO directly
on prepared bytes or decoded records. The original-file registry still includes
Rust projections for nonstandard layouts. Those projections require the matching
Datasets code to regenerate the IO inputs from author files.

## Check the operation first

The catalog lists 333 `public` datasets and 442 `public_origin` datasets, each with a provider
access path. Use `info ID` to inspect the available operations and accepted inputs. The following
native operation counts describe the `public` subset measured for Datasets 0.9.0.

| Operation | Declared coverage | What to check |
| --- | ---: | --- |
| Discover | 332 datasets | Read the name, license, origin and access policy. |
| Request originals | 329 datasets | Inspect `original_request`. 315 have direct URLs, 14 use a provider inventory. |
| Compare with expected digests | 252 datasets | All 1,093 declared files in this subset have expected sizes and SHA-256 values. |
| Prepare author originals | 327 datasets, 1,028 sources | Use `supported` in the current host. Use a native binding for archives marked `native_only` in WASM. |
| Open a verified standard copy | 332 datasets, 1,035 sources | Inspect `n4ds standard-plan ID --source SOURCE`. Provide local files matching the edition. |

Counts describe declarations. Reachability, current provider terms and returned bytes require separate checks.
The guestbook for the malaria dataset requires manual access. Harvard forage and Fairdata need server-issued
authorizations. Their records link to the origin and carry no static request. The historical Lyonia record
remains outside the active recipe registry. Private service access still uses the separate authenticated
client. The public catalog cannot authorize a private download.

Run the following from the checkout with the matching IO and Formats siblings.

```sh
cargo build --locked -p nirs4all-datasets-cli
export PATH="$PWD/target/debug:$PATH"
n4ds catalog > public.json
n4ds originals padua_butter_nir --path ./originals
n4ds get padua_butter_nir --source X1 --path ./originals --out butter-X1
```

For a joined table, supply a directory containing every named CSV. Selected source plans join two to four original files using IO. The provenance records matched and unmatched observations for each lookup table.

For Butter the original must be named `Butter database.xlsx`. A local path disables network access.
Omit it to use the native cache and the author's origin. Set `--max-total-bytes` to control transfers.
The default transfer budget is 1,000,000,000 bytes. Decoding a workbook requires memory for its contents.
When `info` reports `download_bytes` above this limit, check storage first. For example, `n4ds get cocoa_scenes --max-total-bytes 7542692914 --out ./cocoa` authorizes the listed transfer. R and Octave accept the same limit as `max_total_bytes` in the retrieval options.
Inspect `ok` for transfer success and `verified` for agreement with pinned digests. A hash observed on first use
only identifies those bytes. Offline inspection needs declared filenames. Three Mendeley inventories are
enumerated at request time.

`get` and `export --format csv` create a new directory under an existing parent. Keep the CSV, relative
`io.json`, `provenance.json` and `dataset.lock.json` together. Formats decodes the pinned reference workbook. IO joins each
instrument to the reference sheet by ID with complete one-to-one coverage. The declared supplementary
split is documented, with no row allocation. No train/test assignment is fabricated.
The CSV and its IO roles represent one source. The historical canonical Parquet layout has its own identity.

## Open a local standardized copy

The catalog lists the edition's expected input names, byte lengths and SHA-256 digests.
It contains no payloads. Obtain the files separately under their original terms.

```sh
n4ds standard-plan padua_butter_nir --source X1
n4ds get padua_butter_nir --source X1 --path ./standard-tables --out butter-X1
```

In this example the folder contains `X1.csv`, `M.csv` and `Y.csv`. The loader checks each file
before joining the selected spectra to metadata and targets by textual observation ID. It preserves
leading zeroes and source order. Public plans reject keyless targets, including tables with
matching row counts. Replace older local copies of the revised Y and M files
as a unit using the hashes returned by the standard plan. Check `target_alignment`,
`independently_verified_target_ids` and `identity_policy` in the provenance before modelling.
An observation key used when physical identity is unavailable does not establish sample independence.
A positive ID-verification flag requires a nonempty review containing only explicit
source-ID or source-spectrum matches for this representation. A generic source check, shared
array index (`source_index`), published row order, missing review or partial conflict
does not qualify. Rice amylose pairs calibration and test arrays by published row order,
as does the UCPH wheat-kernel reader for its paired values.
Prepared CSVs retain excluded response copies, derivatives and provenance columns.
Their IO role is `ignore`; `excluded_metadata` names those columns for inspection.
An excluded split label becomes metadata only when its published partition is requested.

The descriptor distinguishes an equivalent response (`equivalent_to`) from a
field computed from other columns (`derived_from`). A source label can also
encode several responses. For example, the `condition_label` in
`ice_ir_series` supplies both temperature and exposure. Its
`semantic_role: target_copy` excludes the label and fields derived from it
without treating it as equivalent to either response. The `derived` role
keeps auxiliary summaries out of predictive metadata even when the source
does not identify the inputs to a formula. Source codes classified as
`provenance` remain available for inspection.

These exclusions concern metadata. An observation key, workbook partition
or spectral grid can itself distinguish groups, as in `chilli_sudan_iv_atr`.
Use identifiers for alignment and review the acquisition design before
selecting predictors or a split.

LeafTraits standard M and Y tables carry a review keyed to those exact files and historical
observation IDs. Its 106 conflict masks cover 68 LMA, 16 Chla+b, 12 EWT and 10 Ccar cells.
The original CSV uses independently generated observation ordinals. Its reader masks the
declared Chla+b, Ccar and EWT sentinel codes and retains the published LMA values.
Preparation provenance records this difference in `target_mask_policy`.

The exported shape follows the measured table. `matches_declared_dimensions` flags disagreements
with the source descriptor, listed in the [review register](../prototype/DATASETS_TO_REVIEW.md).

Use the same directory as the path argument in R or Octave. In WASM, request `standardPlan`
and pass the matching named byte arrays to `prepareStandardTables`. A modified input fails offline.
Access to standardized copies is independent of the ability to recreate them from the originals.
The [curated input register](maintenance/curated-inputs-required.csv) lists the 5 open-tier and 132 public-origin
datasets that still require a separately prepared copy for this Rust table workflow.
There is no automatic call into a Python recipe.

## Prepare authorized originals for public-origin datasets

Each of the 442 `public_origin` datasets has a local input plan. Without
a local path, the native client reports the provider access page and leaves
acquisition to the caller. Check the provider's terms and compare the files
you obtain with the input plan.

| Input in `info` | Datasets | Files to supply |
| --- | ---: | --- |
| `originals` only | 156 | Complete authorized resource set from `origin-plan` |
| `originals` or `standard_tables` | 107 | Either the author files or the verified tables |
| `standard_tables` only | 39 | Named CSV files from the exact edition |
| `originals` or `canonical` | 47 | Original provider files or a complete canonical directory |
| `canonical` only | 93 | Directory with `dataset.json`, Parquet sources and declared companions |

Use `origin-plan` to see the exact file names and checksums for an author edition.
For partitioned Raman datasets, either keep the publisher's folder structure
in `relative_path` or supply the flat names in `name`. The loader checks a complete
set of originals before considering a prepared copy. A damaged original fails
verification even if the directory also contains a complete canonical copy.
The [original-file audit](maintenance/2027-01-01-originals.md) describes the comparisons.

Check `standard-plan` for the expected local files. The loader accepts the directory
containing `canonical/` or the canonical directory itself. A few historical CSV
editions require a reviewed identity mapping, bound to the exact input hashes.
An arbitrary unkeyed target table cannot be substituted. See the
[verification notes](maintenance/2026-12-31-local-origin-readers.md).

```sh
n4ds info corn_eigenvector_nir
n4ds origin-plan corn_eigenvector_nir --source X1
n4ds get corn_eigenvector_nir --source X1 --path ./originals --out corn-X1
n4ds standard-plan au_formulations_ir --source X1
n4ds get au_formulations_ir --source X1 --path ./authorized-edition --out au-X1
```

The [156 local recipes](../crates/nirs4all-datasets-core/src/delegates/local_recipes.json)
cover 1,442 declared sources. They follow the curation inventory at revision
`c2af293b0bc3e3ce564a68d8f76fcd55e6615f0c` of `dcornet/nirs4all-datasets_pdf`.
These IDs stay outside the public download catalog. The caller supplies authorized copies.
For example, inspect the three soil files before preparing the NIR source.

```sh
n4ds origin-plan soil_ossl13_gpkor_nir --source X
n4ds get soil_ossl13_gpkor_nir --source X --path ./originals --out soil-nir
```

* Use each resource's `name` or the explicit `catalog_name` used by the download cache.
  The original name takes precedence. Keep archives intact. The inventory includes required
  supplements and pins sizes and SHA-256 digests. A missing path, incomplete inventory or
  modified file stops preparation offline. A digest identifies a file and grants no access rights.
* The `plastictrace_raman_standards` and `igrins_k_stellar_atlas` recipes also require
  `dls-reference.json` and `igrins-reference.json`, respectively. These curated annotations
  must come from the authorized edition. Their contents are excluded from the package.
* Use a source ID to select a specific acquisition. R uses `n4ds_get`, Octave uses `n4ds_get` and
  the Python binding uses `native.get` with `source_id` and `path`. In WASM, pass the
  JSON string from `resolveBrowserPlan` and the complete named byte arrays in plan order
  to `prepareBrowserDataset`. Use the native build for `rewetspecs`,
  `cryptogam_mask_means` and inventories too large for browser memory.
* The exported CSV, IO specification and provenance describe one source. Some readers
  inspect all sources to verify group membership or recover labels. Allow memory for the
  original files, expanded data and output. A selected table can be much smaller than its inputs.
* Check `scope` before using the output. The 70 recipes marked `partial` cover only the
  curator's retained subset. Cross-source fields remain empty where unmeasured.
  Observation IDs preserve their text. When the source lacks a physical sample key,
  the identity policy records that limitation. Inspect the declared units, masks and
  acquisition grain before joining sources or defining folds.

## Use the same source from each host

The Rust crate includes the `net`, `prepare` and `browser` features by default.
`get_table` returns the in-memory files and spec. `export_table` writes them.

```rust
use nirs4all_datasets_core::{table::{get_table, TableOptions}, UreqClient};

fn main() -> nirs4all_datasets_core::Result<()> {
    let opts = TableOptions {
        source_id: Some("X1".into()),
        path: Some("originals".into()),
        output_dir: "export-X1".into(),
        ..Default::default()
    };
    let table = get_table("padua_butter_nir", &opts, &UreqClient::default())?;
    println!("{}", table.spec);
    let _dataset = table.assemble()?;
    Ok(())
}
```

```r
library(nirs4alldatasets)
raw <- n4ds_originals("padua_butter_nir", path = "originals")
stopifnot(raw$ok, raw$verified)
x <- n4ds_get("padua_butter_nir", "X1", path = "originals")
ds <- nirs4all::nirs4all_dataset(x$io_spec)
n4ds_export_csv("padua_butter_nir", "export-X2", "X2", path = "originals")
```

```python
from nirs4all_datasets import native

raw = native.originals("padua_butter_nir", path="originals")
table = native.get("padua_butter_nir", source_id="X1", path="originals")
spec = table.to_io_spec()
```

```octave
raw = n4ds_originals('padua_butter_nir', 'originals');
x = n4ds_get('padua_butter_nir', 'X1', 'export-X1', 'originals');
disp(x.io_spec);
```

```js
// The host supplies a Uint8Array from the user's file or an authorized download.
const table = wasm.getTable("padua_butter_nir", "X1", bytes);
const csvBytes = table.files[0].bytes;
const spec = table.spec;
```

## Scientific execution

Install the owner executables separately. Point `N4M_LIBRARY_PATH` to the Methods dynamic library.
The following commands run locally without Python.

```sh
n4ds qualify --spec butter-X1/io.json --preflight n4pf --card-out butter-card.json > intrinsic.json
n4ds run --spec prepared/io.json --recipe steps.json --core nirs4all-core-archive \
  --run-id experiment-01 --random-state 42 > result.json
```

The first command transports IO's training spectra at float64 precision, numerical axes, identity,
grouping and validity masks. It excludes targets and retained partitions. Without partition declarations
IO places all observations in training. Use `--synthetic` for simulated data. The local envelope includes
the spec and input hashes, IO warnings and the complete Preflight report. Inspect validation, status,
protocol, population and each metric's availability. A partial exploratory report can contain valid
measurements alongside unavailable analyses.

The optional `--card-out` argument creates a new local `nirs4all.datasets.qualification-card.v1`
file. It retains the training population, partitions, source axes, Preflight assessments, status and
report digest. It refuses to overwrite an existing file. Local qualification does not replace the
reviewed historical summaries on public Pages. The [public build](../prototype/README.md#public-pages-build)
projects the versioned cards, checks the landing chart edition, and audits the output using Rust.

The second command requires an IO dataset and a compatible Core JSON pipeline selected by the caller.
It passes the recipe through unchanged. Core delegates scheduling and scoring to DAG-ML and operators to
Methods. It returns the native pipeline result. The synthetic classification example in
[the integration test](../tests/test_native_table.py) exercises fold predictions. No predictive
benchmark or ranking is assigned to an arbitrary dataset.

## Historical canonical catalog workflow

`n4ds verify --index catalog/index.json DATASET_ID --dir CACHE_DIR` checks
the pinned canonical files offline. An empty canonical contract is an error.
Missing or corrupt files produce a JSON report on stdout and a nonzero exit
status. `n4ds prepare-raw` also exits nonzero when its JSON report has `ok: false`.

```sh
export NIRS4ALL_DATASETS_CLI=/path/to/n4ds
export NIRS4ALL_PREFLIGHT_CLI=/path/to/n4pf
n4a-datasets qualify DATASET_ID --root REGISTRY --native
```

This opt-in command replaces the local card, datasheet and Croissant document for a canonical dataset.
Use a working copy. The Python catalog host selects one source at a time, omits the variables table,
applies a declared original partition through IO and binds Preflight assessments to the canonical
content hash. It preserves unrelated contexts in `assessments.json`. Explicit custom assessment views
and ambiguous split selections require separate handling. A refused operation has no legacy fallback.

Public score plots use Preflight `structure.pca_scores` protocol 0.1.0, centered view, development samples.
The display keeps up to 800 evenly spaced rows in report order and drops identifiers. The full report
retains all eligible scores. This view has different sampling and population semantics from Protocol 7.
The host continues to produce descriptive metadata and variable summaries. Preflight's intrinsic
report supplies development diagnostics and PCA scores. Spectral quantile curves and variable
histograms come from the historical card when its canonical data and descriptor hashes match the
current edition and the source grid or variable definition matches. The selected reports must also
match the manifest's canonical file inventory. The card records the originating protocol, population,
card and manifest digests, and the selected series in `qualification_provenance.historical_display`.
Native evidence retains its own population, protocol and unavailability reasons. Existing published
cards stay on their recorded protocols until individually regenerated and checked.

Regenerate the embedded inventory with the standalone Rust tool using
`cargo run --locked --manifest-path scripts/native-catalog/Cargo.toml --`. The generator records the public recipe declarations
through an offline collector. Check drift with `--check`. The artifact contains metadata only.
