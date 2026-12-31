# Local origin reader verification, 31 December 2026

This check covers the 156 original-file recipes added after Datasets 0.7.0.
The [source guide](../NATIVE.md#prepare-authorized-originals-from-the-private-edition)
describes the inputs and the revision used. The [replay register](local-origin-replay.csv)
lists the source IDs compared against independent files from the same curation edition.
It contains no measurements or access credentials.

## Reading the results

The registry test matched the private descriptors for 1,442 sources, including order,
names, dimensions, axis declarations and target names. All 156 recipes require a
complete authorized local inventory. Seventy reproduce a partial selection by design.
An observed source count includes repeated acquisitions and is unsuitable for
estimating the number of independent physical samples.

Every inventory produced a table for its first declared source. First-source
comparisons used 61 CSV tables, 62 double-precision Parquet companions and
33 single-precision Parquet sources. Including 70 further sources, the replay
covered 226 sources and 611,366,013 measurement cells. No differences remained
in the compared axes, observation keys or measurements at the tolerances below.
The other 1,216 sources have no individual value comparison.

For 137 inventories below 1 GB, the CLI ran
`n4ds get ID --source SOURCE --path DIRECTORY --out NEW_DIRECTORY`
on 202 sources. The other 19 inventories total 129,757,649,933 bytes and cover
88 sources. A native Rust probe on the storage host ran
`resolve_browser_plan` and `prepare_browser_dataset` for 24 of those sources,
using the original objects in plan order without transferring them. Both paths
check the named files, byte counts and hashes before decoding.
The comparison used the reference table for the requested source and retained observation order.

| Register value | Reference for the first source | Numeric comparison |
| --- | --- | --- |
| CSV | Semicolon-delimited original edition X table | Absolute or relative tolerance of 1e-10 |
| Parquet-f64 | Canonical source and its keyed double-precision companion | Absolute or relative tolerance of 1e-10 |
| Parquet-f32 | Canonical source with single-precision measurements | Absolute or relative tolerance of 1e-6 |

The comparison checked coordinates, observation IDs, missing cells and values.
Additional sources used CSV references locally and Parquet on the storage host. Variable comparisons
used available M/Y or Parquet records joined by observation or sample key.
A missing variable table supplies no independent metadata check. The plot survey
field in `rewetspecs` was compared as a JSON object so equivalent numeric spellings
did not produce false differences. The checks exposed trailing spaces in sample
keys, Excel error cells, archive ordering and report-specific tick layouts.
They establish agreement on the recorded projections, without asserting canonical
file hashes, model accuracy or access rights.

## Reader corrections

The replay exercised ENVI interleave and byte-order declarations, masked
acquisitions, and both scales of the wood series. The latter preserves separate
observation and sample identities. Formats reads HDF5 with a user block and
keeps strict MATLAB decoding by default. In one MATLAB inventory, three of
1,296 compressed elements contained complete matrices with damaged zlib
trailers. Independent flate2 and system zlib probes agreed on the expanded bytes.
The recipe pins the full expanded SHA-256 for each of those three named elements
only. The replay checked all 432 projected rows.

## Host checks

On Linux x86-64, `cervical_tissue_means` produced identical CSV bytes and equivalent
IO specifications and provenance through the CLI, R, Octave, PyO3 and Node WASM.
IO and the SDK also materialized the 7 × 665 tissue table and the 1,500 × 551
`soil_ossl13_gpkor_nir` table. The separate synthetic pipeline check used the Core
archive CLI and Methods. The Web ES module loaded and resolved a local plan.
The WASM builds used the development profile. The R check used a local C ABI
build and separately assembled the offline source package dependencies.

Reproduce the offline code gates with the matching reader checkouts and toolchain.

```sh
cargo fmt --all --check
cargo check --locked --offline -p nirs4all-datasets-core --no-default-features
cargo test --locked --offline --workspace
cargo clippy --locked --offline --workspace --all-targets -- -D warnings
cargo run --locked --offline --manifest-path scripts/native-catalog/Cargo.toml -- --check
wasm-pack build bindings/wasm --dev --target nodejs --out-dir pkg-node --scope nirs4all --offline
node bindings/wasm/tests/node_smoke.cjs
node scripts/stage_wasm_package.cjs bindings/wasm/pkg-node
wasm-pack build bindings/wasm --dev --target web --out-dir pkg-web --scope nirs4all --offline
node scripts/stage_wasm_package.cjs bindings/wasm/pkg-web
```

For host tests, install the matching bindings, set `NIRS4ALL_DATASETS_CLI`,
`NIRS4ALL_CORE_CLI` and `N4M_LIBRARY_PATH` to the built binaries and run
`pytest -q tests/test_native_table.py tests/test_public_native.py tests/test_r_configure_wasm.py`.
Authorized originals and the reference edition are required to repeat the private comparisons.

## Coverage beyond the first 156 recipes

The offline registry adds 286 more local editions, covering 1,599 sources.
The runtime accepted one authorized representation for each source and
materialized it through IO. For each source the check used the measured
dimensions and training block row count under the default view. It covered
146 historical CSV editions and 140 canonical Parquet editions. Large tables
were checked separately on the storage host. Matching dimensions do not
establish independent cell-level agreement with the author's originals.

For 22 historical editions the label table has no observation ID. The
curator's keyed edition supplied an independent check on the identity mapping.
The reader requires the pinned inputs and applies the reviewed missing-value
decisions by field and observation. The LeafTraits projection masks 106 cells.
For the two granule acquisitions, three scans share each vial. A scan does
not count as an independent sample. Canonical readers use the declared sample
or observation join key and preserve any keyed double-precision companion.

Of these 286 datasets, 73 also have author-file plans. The checks included
the seven Eigenvector sources, Perten cereals, FLOPP, FLOPP-e, PNNL and
one leaf trait inventory. The ECOSTRESS plans share a reader and have
limited original-file checks. The remaining 213 require the curated local
files. For example, the available OpenSpecy RDS decode yielded unlabelled
spectra. Splitting those spectra into FTIR and Raman by position would
lose the published classification. Only the two verified local subsets are
advertised. The [local input inventory](../../catalog/display/local-inputs.json)
lists the accepted representations for all 442 IDs.

## Replay across hosts

On Linux, the R binding read the authorized Eigenvector corn ZIP for X1.
The explicit R example selected the 700 measurement columns named by the IO
specification and the Moisture target. The first 64 unique samples trained a
standard scaler and three-component PLS regression with four folds and
random state 42. The remaining 16 samples were held out for a transport
check. This split is specific to the check and has no status as a paper split.

R nirs4all 0.12.0 exported the fitted model. Chromium 145 used the web
WASM build on the same original archive. The CSV and IO specification
digests matched and the selected feature matrix agreed exactly. Core
0.11.2 with Methods 1.11.0 replayed the R artifact in the browser. The
Python host also replayed and retrained it. Maximum absolute differences
from the R predictions were below 4.1e-14. The prediction input used
positional columns, so the check compared band order separately.
This exercise covers one native pipeline, one source and one target.

## Public original-file checks

The [public input inventory](../../catalog/display/native.json) distinguishes
a request for files from the ability to prepare selected sources.
The first batch added 123 public original-file recipes covering 423 sources.
For 106 of these datasets a Rust probe on the storage host compared 269
selected outputs to independent Parquet files. It checked the axes,
observation and sample identities and spectra. All compared values matched
at the reference precision. Four of the 140 dairy sources were compared
individually. Each dairy preparation checks the complete grouping and
masks conflicting sugar assignments for four repeated measurement patterns.

Some reference tables have additional descriptive columns absent from the
curated descriptor and its author-file recipe. These include S0103, S0123,
S0124, S0125, S0126, S0127, S0135, S0140, S0414, S0494, S0495, S0701
and S0709. No values were inferred for those fields. The comparison
therefore establishes agreement for the measured signals and keys, with
partial coverage of the available reference metadata.

The local IO check also opened the rice MATLAB inventory and seven Mendeley
datasets across nine sources. The nine additional Dryad recipes have no
successful original-file replay in this check. HTTP 401 prevented access to
the archives. Use the reviewed edition if authorized. A declared resource
URL does not establish that the provider will serve it to every client.

### Further public source comparisons

The [public replay register](public-origin-replay.csv) covers the next 89 datasets.
The Rust probe opened the authors' archived files for all 422 declared sources
on the storage host. It compared 159,035 observations and 201,544,217 measurement
cells against the curator's Parquet edition. These totals count repeated scans
and separate acquisitions. They cannot be used to count independent samples.

The comparison checked observation order and IDs, sample keys, axes, signals,
and variables joined by their declared keys. Coordinates used a tolerance of
1e-10 times the larger of one and the absolute reference value. Single-precision
signals were compared after conversion to f32. For double-precision companions
and numerical variables the tolerance factor was 1e-9. Text comparisons allowed
case differences. No differences remained under these rules. This check covers
preparation from files already present and does not test upstream availability,
model fitting or browser memory requirements.

The MPA apple recipe cross-checks the OPUS traces against the CSV and MATLAB
exports for the second acquisition. The first matrix lacks fruit keys, so its
unpaired SSC values stay separate from the keyed target. The roast recipe
links moisture and water activity by lot. Assay replicates and ATR scans have
no shared replicate key. The forest floor plan omits the photographic archives.
The oxygen, irradiated ice and plastic fraction plans request just the selected
measurement file. The raw inventory remains available separately.

## Instrument files, workbooks and prepared editions in 0.8.0

The final five provider recipes add 18 sources. The storage host assembled all 19,296 rows through IO and compared
axes, observation IDs, sample IDs, values and supplied variables against
the curated Parquet references. The comparison used relative tolerance
1e-6 for float32 measurements and 1e-9 for numeric variables, each with a
unit absolute scale floor. It did not transfer instrument files.

| Dataset | Sources | Evidence |
| --- | ---: | --- |
| Wheat DON | 2 | 408 lots per view, 4,200 bands, censored assay cells and source outlier fills |
| Excipient Raman | 4 | 75 FT-Raman rows, 75 LF pixel rows, two calibrated grids with 51 and 24 rows |
| Brazilian soil library | 2 | 16,084 visible and near-IR rows and 1,783 mid-IR rows |
| Enoki powder | 2 | 75 rows per assay, cross-checked against the two project matrices |
| AFM polymers | 8 | Four ATR exports and 234 AFM acquisitions. The curated family is present for 154 rows and absent for 84 |

Provider files now cover 304 public datasets and 968 sources. The verified
CSV route covers all 332 public datasets and 1,035 sources. The 442 local
datasets have 229 provider plans and 213 prepared-only plans. The
[curated input register](curated-inputs-required.csv) lists the 28 public
and 213 local datasets that require an existing prepared edition.

The original prepared-only inventory covered 246 datasets and 1,608 sources.
All 1,608 produced a table and an IO assembly on local or authorized host
storage. Five of those datasets now also accept provider files. This is
a materialization check. It does not imply a fresh download, an independent
scientific reproduction, or a model fit for every source.
