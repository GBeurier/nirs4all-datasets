# R bindings

The `nirs4alldatasets` package uses the Rust acquisition library through the C
ABI. Install `jsonlite` in the R environment first. From the repository root,
`bash bindings/r/build_and_test.sh` vendors the native dependencies, installs
the package and runs the offline smoke tests. The R runtime needs no Python.

See [native public datasets](../../docs/NATIVE.md) for original-file verification,
the multi-instrument Butter example and exact operation coverage.

## Public single-table datasets

Use the embedded catalog offline to check the available source IDs, original
filenames and supported operations. The catalog also includes public records
outside the `public-single-table-v1` profile. A source with status `unsupported`
has a reason. The recipe rejects an unsupported source before acquisition.

```r
library(nirs4alldatasets)
id <- "canopy_treatment_2009_2016_to_cedar_ecosis"
entries <- n4ds_catalog()$datasets
n4ds_info("rocha_ceot_2019")$partitions
entry <- entries[[match(id, vapply(entries, `[[`, character(1), "id"))]]
source <- entry$sources[[1]]
stopifnot(source$status == "supported")
source$resources[[1]]$name

# Read a local copy of e244_multispec_raw_data.csv without network access.
ds <- n4ds_get(id, source_id = "#1", path = "~/Downloads")
head(ds$data)
ds$selection
ds$spec$sources[[1]]$columns
ds$proof$downloads[[1]]$sha256

# The separate nirs4all R package accepts the IO file directly.
if (requireNamespace("nirs4all", quietly = TRUE)) {
  cohort <- nirs4all::nirs4all_dataset(ds$io_spec)
}
```

`path` accepts a file with the provider's original name or a directory
containing that file. Omit it to use the native origin cache and download
missing originals from the provider. The optional `cache_dir`, `timeout_secs`
and `max_total_bytes` settings control retrieval. The byte limit applies to
downloads. It does not bound working memory or the space needed for preparation.

The optional `source_id`, `version`, `view` and `partition` arguments accept
catalog names or one-based choices such as `"#1"`. Use `n4ds info <id>` to see
the choices and their order. Omitting `source_id` selects the first catalog
source. Replay an export with `locked = ds$lock` in place of the selectors.
Supply the original file path again for a local replay.

```r
# Export directly from the origin to a new directory without loading an R data frame.
files <- n4ds_export_csv(id, "canopy-export", max_total_bytes = 1024^3)
files$csv
files$io_spec
files$provenance
files$lock
files$selection
```

The returned paths point to the CSV, `io.json`, `provenance.json` and
`dataset.lock.json`. Keep the four files together when moving them. The IO
file references its neighboring CSV by filename and declares each column's
role. `n4ds_get()` uses a temporary directory by default. Pass a new
`output_dir` for persistent files. Both calls refuse to overwrite an
existing directory.

In `ds$data`, wavelength labels stay unchanged, empty fields become `NA`, and
metadata, identifiers and categorical targets stay character vectors. A view
such as `"signals"` omits columns declared ignored from `ds$data` and keeps
their ignore roles in `io.json`. Repeated sample identifiers are allowed.
Consult `ds$proof$ids$sample_id_available` before
grouping samples. When identity is unavailable the native recipe uses an
observation key for each row. `ds$proof$downloads` records observed SHA-256
hashes of the originals. The `observed-unpinned` label means the recipe has no
prior checksum for comparison. `ds$proof$csv_sha256` identifies the prepared
CSV separately. These files carry no claim of canonical identity.

## Platforms

The native R package compiles the acquisition core with `net`, `prepare` and
`browser` features. HTTPS keeps the native ureq/rustls transport and certificate
verification. Windows Rtools uses its declared Rust target; R-universe's
`CARGO_BUILD_TARGET` is authoritative for ARM64 builds.
The GNU Windows target retains `libgcc`; the LLVM gnullvm target links
`libunwind`, matching Rust's target-specific native static-library contract.

WebR (`wasm32-unknown-emscripten`) retains descriptor resolution, the virtual
filesystem cache, SHA-256 verification and local raw-file preparation through the
same Rust readers. `n4ds_fetch` can reuse verified files already in the cache.
Blocking native HTTP is unavailable in the browser: a request that needs network
access fails explicitly with the existing HTTP error status, before sending any
request or credentials. Stage files with the host's browser transport first,
then verify or prepare those files locally. No unverified HTTP fallback is used.
This does not add a browser download API or change the separate npm WASM binding.

The WebR R build passes Cargo an explicit Emscripten target and links the static
library from that target's subdirectory inside the private build directory. It
does not depend on the wrapper copying artifacts into a flattened `./target`.

To exercise the actual WebR-target C ABI without R, build the self-contained R
source package's `src/rust` workspace for `wasm32-unknown-emscripten` with its
vendored dependencies, then link `tests/emscripten_smoke.c` with that static
library using Emscripten. From this directory:

```sh
emcc -fwasm-exceptions -sSTACK_SIZE=8388608 -sSTACK_OVERFLOW_CHECK=2 \
  tests/emscripten_smoke.c -I../../crates/nirs4all-datasets-capi/include \
  /path/to/wasm32-unknown-emscripten/release/libnirs4all_datasets_capi.a \
  -sALLOW_MEMORY_GROWTH=1 -sEXIT_RUNTIME=1 -o /tmp/n4ds-webr-smoke.js
node /tmp/n4ds-webr-smoke.js
```

The smoke verifies missing/valid/corrupt cache entries, cache-only fetch,
credential-free network refusal and actual CSV preparation. It deliberately
refuses a native build. The full R package checks remain a separate gate.
