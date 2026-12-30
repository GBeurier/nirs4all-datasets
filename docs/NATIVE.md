# Native public datasets

The Rust workspace provides the same original-file requests and preparation plans to the
[Python](../bindings/python/README.md), [R](../bindings/r/README.md),
[Octave](../bindings/matlab/README.md) and [WASM](../bindings/wasm/README.md) packages.
R and Octave link the C ABI. JavaScript supplies original bytes and controls storage.
The standalone CLI uses the same Rust libraries. These are separate packages.
Installing Core alone does not install these bindings.

## Check the operation first

The 0.6.0 candidate embeds 330 registered public datasets. In this snapshot:

| Operation | Declared coverage | What to check |
| --- | ---: | --- |
| Discover | 330 datasets | Read the name, license, origin and access policy. |
| Request originals | 327 datasets | Inspect `original_request`. 307 have direct URLs, 20 use a provider inventory. |
| Compare with expected digests | 235 datasets | All 1,066 declared files in this subset have expected sizes and SHA-256 values. |
| Prepare a portable table | 26 datasets, 29 sources | Select a source with `status == "supported"`. Read `reason` for other sources. |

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

For a joined table, supply a directory containing every named CSV. Twelve source plans join two to four original files using IO. The provenance records matched and unmatched observations for each lookup table.

For Butter the original must be named `Butter database.xlsx`. A local path disables network access.
Omit it to use the native cache and the author's origin. Set `--max-total-bytes` to control transfers.
The default transfer budget is 1,000,000,000 bytes. Decoding a workbook requires memory for its contents.
Inspect `ok` for transfer success and `verified` for agreement with pinned digests. A hash observed on first use
only identifies those bytes. Offline inspection needs declared filenames. Three Mendeley inventories are
enumerated at request time.

`get` and `export --format csv` create a new directory under an existing parent. Keep the CSV, relative
`io.json` and `provenance.json` together. Formats decodes the pinned reference workbook. IO joins each
instrument to the reference sheet by ID with complete one-to-one coverage. The declared supplementary
split is documented, with no row allocation. No train/test assignment is fabricated.
The CSV and its IO roles represent one source. The historical canonical Parquet layout has its own identity.

## Use the same source from each host

The Rust crate includes the `net`, `prepare` and `browser` features by default.
`get_table` returns the in-memory files and spec. `export_table` writes them.

```rust
use nirs4all_datasets_core::{table::{get_table, TableOptions}, UreqClient};

fn main() -> nirs4all_datasets_core::Result<()> {
    let opts = TableOptions {
        source_id: "X1".into(),
        path: Some("originals".into()),
        output_dir: "export-X1".into(),
        retrieval: Default::default(),
    };
    let table = get_table("padua_butter_nir", &opts, &UreqClient::default())?;
    println!("{}", table.spec);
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
n4ds qualify --spec butter-X1/io.json --preflight n4pf > intrinsic.json
n4ds run --spec prepared/io.json --recipe steps.json --core nirs4all-core-archive \
  --run-id experiment-01 --random-state 42 > result.json
```

The first command transports IO's training spectra at float64 precision, numerical axes, identity,
grouping and validity masks. It excludes targets and retained partitions. Without partition declarations
IO places all observations in training. Use `--synthetic` for simulated data. The local envelope includes
the spec and input hashes, IO warnings and the complete Preflight report. Inspect validation, status,
protocol, population and each metric's availability. A partial exploratory report can contain valid
measurements alongside unavailable analyses.

The second command requires an IO dataset and a compatible Core JSON pipeline selected by the caller.
It passes the recipe through unchanged. Core delegates scheduling and scoring to DAG-ML and operators to
Methods. It returns the native pipeline result. The synthetic classification example in
[the integration test](../tests/test_native_table.py) exercises fold predictions. No predictive
benchmark or ranking is assigned to an arbitrary dataset.

## Generate a catalog card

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

Regenerate the embedded inventory with the project environment using
`python scripts/generate_browser_origin_metadata.py`. The generator records the public recipe declarations
through an offline collector. Check drift with `--check`. The artifact contains metadata only.
