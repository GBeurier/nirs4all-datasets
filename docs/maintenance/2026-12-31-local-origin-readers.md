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
