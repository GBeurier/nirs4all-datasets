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

The native replay used the first declared source from each inventory below 1 GB
and a selection of additional sources. This cutoff was a local staging decision.
The 19 larger inventories total 129,757,649,933 bytes and cover 88 sources.
Their entries marked `not_replayed` have no end-to-end original-file result here.
The separate check of 3,908 already prepared files cannot verify those original readers.

All 137 staged inventories produced a table. The first-source comparisons used
61 CSV tables, 59 double-precision Parquet companions and 17 single-precision
Parquet sources. Replays of 65 additional sources across 30 of those datasets
brought the comparison to 202 sources and 214,327,541 measurement cells.
No differences remained in the compared axes, observation keys or measurements
at the tolerances below. The other 1,240 sources have no individual value comparison.

For each replay the CLI ran `n4ds get ID --source SOURCE --path DIRECTORY --out NEW_DIRECTORY`.
The reader checks the named files, byte counts and hashes before decoding.
The comparison used the reference table for the requested source and retained observation order.

| Register value | Reference for the first source | Numeric comparison |
| --- | --- | --- |
| CSV | Semicolon-delimited original edition X table | Absolute or relative tolerance of 1e-10 |
| Parquet-f64 | Canonical source and its keyed double-precision companion | Absolute or relative tolerance of 1e-10 |
| Parquet-f32 | Canonical source with single-precision measurements | Absolute or relative tolerance of 1e-6 |
| not_replayed | Original inventory kept on the source host | No value comparison |

The comparison checked coordinates, observation IDs, missing cells and values.
Additional sources listed after the first used CSV references. Variable comparisons
used available M/Y or Parquet records joined by observation or sample key.
A missing variable table supplies no independent metadata check. The plot survey
field in `rewetspecs` was compared as a JSON object so equivalent numeric spellings
did not produce false differences. The checks exposed trailing spaces in sample
keys, Excel error cells, archive ordering and report-specific tick layouts.
They establish agreement on the recorded projections, without asserting canonical
file hashes, model accuracy or access rights.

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
