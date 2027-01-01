<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/horizontal-dark.svg">
    <img alt="nirs4all-datasets" src="assets/brand/horizontal.svg" width="440">
  </picture>
</p>

# nirs4all-datasets

A **citable, reproducible bank of raw NIRS** (Near-Infrared Spectroscopy) **reference datasets** — for
benchmarking, exploring, and comparing models on a common, version-pinned, provenance-rich footing.

Part of the [open-source NIRS tools](https://nirs4all.org/open-source-nirs-tools.html)
ecosystem: file readers, datasets, methods, browser modelling, reproducible pipelines,
papers, benchmarks, and release dashboards for near-infrared spectroscopy.

A dataset here is **raw measured reality, not a benchmark task**: one or more spectral **sources**
(instruments), any number of **variables** (every target *and* metadata column — nothing is invented, and
nothing is thrown away), the native splits if the source defined them, and full provenance back to the
**origin** that published the data. The *task* — which Y, which split, which metric — is a choice the
consumer makes; it is never baked into the dataset.

This repository is split into one native acquisition layer and optional consumer-facing layers:

1. a git-tracked **catalog** — one hand-checkable descriptor + a machine-generated *identity card* (stats,
   per-source/per-variable dataviz, MLCommons Croissant, a Datasheet) per dataset. The heavy bytes never
   enter git.
2. a native **acquisition core** — Rust crates + stable `n4ds_` C ABI + CLI/bindings that resolve dataset
   IDs, retrieve supported originals from providers, verify pinned canonical files and manage the
   platform cache without Python.
3. an optional Python **package/binding** — `nirs4all-datasets` embeds that acquisition core for
   `get()/retrieve()/NirsDataset`, plus historical card and assembly workflows.
4. optional **ecosystem bridges** — the `[nirs4all]` extra for modelling/qualification and the `[io]`
   extra for raw-origin reproduction through `nirs4all-io` / `nirs4all-formats`.

See [Native datasets](docs/NATIVE.md) for per-operation coverage, local originals, CSV export,
IO loading, Preflight qualification and Core pipeline examples in Rust CLI, R, Python, Octave and WASM.
Formats owns vendor decoding and IO owns materialization. The optional Python catalog host
can consume native assessments with `n4a-datasets qualify --native`.

> Status: **pre-1.0**. The on-disk and API contracts may still change.

## The dataset model

- **Sources (X) — `1..n`, kept separate.** Multi-instrument / multi-block datasets keep each block as its
  own source. Sources may even carry *different numbers of spectra* (asymmetric repetitions): they are
  aligned by **sample identity** (`sample_id`), **never by row position**.
- **Variables (Y + metadata) — `0..n`.** There is no intrinsic Y/metadata distinction: every column is a
  *potential* target. A dataset may declare no target at all (X-only / metadata-only is valid). Declared
  targets are flagged; everything else is kept as metadata, with full per-variable dataviz either way.
- **Splits — documented, never auto-applied.** Native train/test/fold partitions are recorded so you can
  reproduce a paper's split, but `get()` never silently applies one.
- **Tiers** govern display and redistribution. The `public` tier meets open publication
  requirements. The `public_origin` tier identifies publicly listed datasets governed by provider
  terms and grants no redistribution rights for an assembled copy. The `private` tier is reserved
  for records without a public access path. The `anonymized` tier masks variable names and
  normalizes targets. Git and the site contain metadata only.
- **Versions — two axes.** A **content** version (bumps when the dataset bytes change) and a
  **metric-protocol** version (lets the cards be re-qualified under a new protocol without rebuilding the
  data).

## Run without Python

With the IO and Formats siblings installed, build the CLI and select a source.

```bash
cargo build --locked -p nirs4all-datasets-cli
export PATH="$PWD/target/debug:$PATH"
n4ds catalog > public.json
n4ds get padua_butter_nir --source X1 --path ./originals --out butter-X1
n4ds qualify --spec butter-X1/io.json --preflight n4pf --card-out butter-card.json
```

The last step needs the Preflight executable and Methods library. See [native examples](docs/NATIVE.md)
for local standardized inputs, source coverage and optional analysis. See the [site build](prototype/README.md#public-pages-build) for Rust and Node.js commands.

## Optional Python development environment

```bash
uv venv && uv pip install -e ".[dev]"   # builds the optional Python package + embedded native core
# (uses local editable sibling bridges via [tool.uv.sources]; needs a Rust toolchain)
```

## Native acquisition core, bindings, and optional bridges

The **download/acquisition** path of a dataset — version-pinned DOI resolution, redirect-safe Dataverse /
Zenodo / figshare fetch, streaming SHA-256 verification, and platform-cache management — lives in a small
**Rust core** (`crates/nirs4all-datasets-core`) behind a stable **C ABI** (`n4ds_`). The native
CLI delegates qualification to Preflight and pipelines to Core. Rust assembles and audits the public site.
The cross-language contract is one
distributable `catalog/index.json`; `n4ds resolve` returns both the byte contract and the tier-sanitized
schema-2.0 descriptor (`sources`, `variables`, `ids`, `splits`, `retrieval`). The `n4ds` CLI is the
parity oracle. Surfaces over that core:

| Binding | Package | Status |
|---|---|---|
| Python | optional `nirs4all-datasets` package, embedding `nirs4all_datasets._n4ds` (pyo3) | built + tested |
| Rust | `nirs4all-datasets-core` / `-capi` (crates.io) | built + tested |
| WASM/JS | `@nirs4all/datasets-wasm` (npm) — metadata + small public datasets | built + tested |
| R | `nirs4alldatasets` (C shim, r-universe / Release) | built + tested |
| Octave/MATLAB | MEX (GitHub Release zip) | built + tested |

See [`bindings/SPEC.md`](bindings/SPEC.md) (the binding contract) and
[`docs/dev/release_process.md`](docs/dev/release_process.md).

The Python package uses its bundled catalog and original-source loading recipes.
Native consumers can resolve the bundled or committed `catalog/index.json` to
inspect acquisition routes and verify an existing canonical cache. The shipped
index has no hosted canonical downloads. Use `n4ds originals` to retrieve
supported original files or `n4ds get` to prepare a supported source. The contract
also identifies sources that require a dataset-specific delegate.

## Quickstart

With `pip install "nirs4all-datasets[nirs4all]"`, a dataset of the catalog goes into a run as it is:

```python
import nirs4all
import nirs4all_datasets as n4ad

ds = n4ad.get("dryad_walnut_moisture_nir_manual")   # downloaded from Dryad once, then read from the cache

recipe = [
    {"split": "kfold", "params": {"n_splits": 5}},
    "n4m:preprocessing.scatter.snv",
    {"model": {"class": "n4m:models.pls.pls_regression", "params": {"n_components": 8}}},
]
result = nirs4all.run(recipe, ds, random_state=42)
print(result.cv_best_score)                         # RMSE of the folds
```

The scans of one sample stay in one fold. The rows, sources and targets are read by `nirs4all-io`.
Look at a dataset before you use it:

```python
n4ad.list()                              # the catalog index
n4ad.card("dryad_walnut_moisture_nir_manual")   # generated card if present locally (otherwise None)

ds.sources()                             # ['X'] for this dataset
ds.x("X")                               # one source's spectra as a 2D numpy array
ds.x(concat=False)                       # {source_id: array} for every source (sample-aligned, not row-aligned)
ds.y()                                   # all declared targets, per sample
ds.metadata()                            # the metadata columns (each a potential target)
ds.split("original")                     # the native split labels, if the source defined one
ds.to_nirs4all()                         # a SpectroDataset, to change it before a run
ds.to_nirs4all(apply_split=True)         # the same, with the native train and test parts applied
```

The structured catalog contains 333 `public` and 442 `public_origin` datasets. Every dataset is
publicly listed with its own access path. The catalog also includes 244 source records, including
18 archive notices. Some providers require a token, an access request or a guestbook response. The [native API](docs/NATIVE.md) also accepts authorized local files.
For the 442 `public_origin` entries, 310 have a local original-file recipe and 132 need the exact
curated edition for native preparation. Use `n4ds info ID` to see the accepted inputs.
The [December review](docs/maintenance/december-2026.md) explains the revised observation keys,
the FTIR and Manitoba profiles, and the scope of published performance values.
For the malaria database, provide your own guestbook responses or the files you obtained from Harvard.
Use `get(id, path=...)` for local preparation, `output="raw"` for original files, or
`output="standard", out_dir="export"` for versioned CSV, PNG and NPY exports.
The [delivery guide](docs/PUBLIC_ORIGIN_LOADING.md#choose-a-representation) covers IO, instrument files,
download budgets and private reference snapshots.
See [public-origin loading](docs/PUBLIC_ORIGIN_LOADING.md) for provider limits and representations.
For Huelva citrus leaves use `get("huelva_citrus_leaf_nitrogen")`. Model Dumas nitrogen from
the fresh spectra and keep orchard groups intact for cross-orchard evaluation. Exclude the
instrument prediction `N_MV_NIR` from predictors. For `lake_sediment_loi`, two rows
share a disputed sample code. Both LOI targets are masked. The other 535 observations
retain their original references.

### Find a study, including sources with restricted access

Search the [study catalog](docs/STUDIES.md) offline by code or modality. Each
record identifies the provider and available access routes. A download can
require separate conversion.

```bash
n4a-datasets list --modality hyperspectral
n4a-datasets access S0345 --open
n4a-datasets card S0004
n4a-datasets retrieve S0182 --no-prepare --max-total-bytes 300000
n4a-datasets study --search "Specim Huelva"
```

```python
from nirs4all_datasets import get, studies

print(studies.lookup("S0345")["url"])  # provider and embargo information
print(len(studies.search(technique="Raman")))  # includes multi-technique records
leaves = get("S0002")  # same recipe as huelva_citrus_leaf_nitrogen
```

### Local multimodal cohorts

Use [the IO cohort workflow](docs/STUDIES.md#local-multimodal-cohorts) to store
images, hyperspectral cubes, time series, marker calls, dosages or raw text
alongside other sources. The same `get`, `card` and `list` entry points read
the local cohort. Static builds omit local summaries unless you pass `--include-local`.

### Access through a provider or a private project

When automatic download is unavailable, follow the source link on the card or in the error
message. Some providers require a request or registration. For a dataset already hosted by
your project, pass its platform URL and a **project** credential.

```bash
n4a-datasets get private_cohort --server-url https://platform.example --token-file ~/.config/project.token
```

```python
import nirs4all_datasets as n4ad

# Read NIRS4ALL_PROJECT_TOKEN from the environment.
files = n4ad.get("private_cohort", server_url="https://platform.example")
print(files.directory)
```

This returns verified files. Use `files.load()` only for a declared, supported IO profile.
An explicit server request stays on that server even after a refusal. See the
[project client guide](docs/PROJECT_CLIENT.md) for credentials, version pinning and local tests.

### Inspect a private documentary export

`n4a-datasets passport S0002 --root /path/to/checkout` reads one record from a separate
ABC export with `integration/abc` and `integration/passport_review`. Add `--search` to
match names or codes, or use `--markdown` to print the original passage. The export stays outside the package. Its access status describes
the source workstation. A draft passport alone cannot establish local availability,
redistribution rights or a training target. On a local canonical dataset,
`ds.archived_x(source)` reads a verified double-precision sidecar when present and
otherwise preserves the precision stored in the canonical table.

## CLI (`n4a-datasets`)

```text
bootstrap <tree>                 author schema-2.0 descriptors from <tree>/v2.0/*  (--prune to re-base)
build-all --source-tree <tree>   organize + qualify every dataset in parallel  (--protocol-refresh, --site)
add <raw_source> <id>            one raw source -> canonical + card + index
qualify <id>                     (re)build a dataset's card  (--anonymize -> card.anon.json)
health-check                     probe each dataset's open origins -> catalog/health.json
catalog | list | card | get      regenerate the index / inspect / load a dataset
access <id> [--open]            inspect acquisition or open the provider page
study <id> [--search]            inspect a source profile or search the offline study index
io-spec <id> --out <file>        write the configuration that nirs4all reads in R, Octave, JavaScript and Rust
publish | grant | revoke | restrict   personal-Dataverse governance for protected data (future)
```

`n4a-datasets <command> --help` documents every flag.

## What lives where (3-tier storage)

- **git** (small, tracked): `catalog/datasets/<id>.yaml` (descriptor), `catalog/datasets.yaml` (index +
  whole-bank summary), and per-dataset `card.json` / `card.md` / `croissant.json` / `manifest.json`.
- **the origin** (Zenodo, a data Dataverse, a vendor archive, …): the raw + canonical **bytes**, fetched
  on demand and never re-hosted by this project.
- **local cache** (downloaded on demand): the verified canonical Parquet under the native acquisition
  core's platform cache root.

## Dataverse credentials

For a configured protected Dataverse DOI or a Dataverse publication, use the Dataverse
API token. Keep this credential separate from the project token. Resolution order follows.

1. Environment variable `NIRS4ALL_DATAVERSE_TOKEN` (recommended; required in CI).
2. `~/.config/nirs4all-datasets/config.toml` (`chmod 600`):
   ```toml
   [dataverse]
   instance = "https://entrepot.recherche.data.gouv.fr"
   token = "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx"
   ```
3. A project `.env` (gitignored) — see `.env.example`.

The token travels only in the `X-Dataverse-key` header, is never logged, and is never sent on a redirect
to signed object storage. **Never commit it** (`.env`, `config.toml`, `*.token` are gitignored).

## Contributing

Full walkthrough in **[CONTRIBUTING.md](CONTRIBUTING.md)**; the design is in
**[docs/DESIGN.md](docs/DESIGN.md)**. The green gate (run before every commit) mirrors CI:

```bash
ruff check . && mypy --config-file pyproject.toml src
python catalog/scripts/validate.py            # every descriptor is schema-valid
pytest -q
```

## License

**Code** is dual-licensed open-source — **`CeCILL-2.1 OR AGPL-3.0-or-later`** (your choice) — with an
optional **commercial license** for closed-source / SaaS use; for any commercial use, contact
<nirs4all-admin@cirad.fr>. See [`LICENSING.md`](LICENSING.md), [`LICENSES/`](LICENSES/) and
[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).

**Catalog content** (cards, datasheets, metadata) is licensed **CC-BY-4.0**. Each **dataset** carries
its **own** SPDX license in its descriptor and is only ever linked to its origin — open data is never
re-hosted under a different license.
