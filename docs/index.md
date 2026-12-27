# nirs4all-datasets

A **citable, reproducible bank of raw NIRS** (Near-Infrared Spectroscopy) **reference datasets** — for
benchmarking, exploring, and comparing models on a common, version-pinned, provenance-rich footing.

A dataset here is **raw measured reality, not a benchmark task**: one or more spectral **sources**
(instruments), any number of **variables** (every target *and* metadata column), the native splits if
the origin defined them, and full provenance back to the **origin** that published the data. The
*task* — which Y, which split, which metric — is a choice the consumer makes; it is never baked into
the dataset.

The heavy bytes **never enter git and are never re-hosted**. The catalog links to each dataset's
**origin** (Zenodo / a data Dataverse / a vendor archive) and downloads on demand: `get("name")`
uses the catalog bundled with the installed Python package, downloads original
public resources through the native acquisition core, and assembles a cached
`NirsDataset`. A repository checkout is optional. Existing hosted canonical
contracts retain their SHA-256 verification. See {doc}`PUBLIC_ORIGIN_LOADING`.

```{admonition} Boundary rule
:class: important
For NIRS modelling objects and instrument-file reads, nirs4all-datasets **delegates** and re-implements
nothing: it reuses [`nirs4all`](https://nirs4all.readthedocs.io/en/latest/) for PCA projection, outlier
filtering, and the `SpectroDataset` handed back by `to_nirs4all()`, and
[`nirs4all-io`](https://nirs4all-io.readthedocs.io/en/latest/) /
[`nirs4all-formats`](https://nirs4all-formats.readthedocs.io/en/latest/) for reading instrument files.
It owns only catalog-level concerns — descriptors, the canonical Parquet writer, the descriptive card
statistics nirs4all does not expose, Croissant/Datasheet rendering, the index, origin health, and the
site.
```

```{admonition} Status
:class: note
**0.5.x, pre-1.0** — the on-disk and API contracts may still change.
```

## A dataset in a run

Install `nirs4all-datasets[nirs4all]`:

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

See {doc}`getting_started` for the sources, the targets and the native splits.

## What you get

Three deliverables sit behind one catalog:

- a git-tracked **catalog** — one hand-checkable descriptor plus a machine-generated **identity card**
  (stats, per-source / per-variable dataviz, an MLCommons **Croissant** record, and a Datasheet) per
  dataset. The heavy bytes never enter git.
- a native **acquisition contract** — `catalog/index.json` plus the Rust/C/WASM/R bindings that resolve a
  dataset id to descriptor + SHA-256-pinned files without importing Python providers.
- an optional Python **package/binding** — `nirs4all_datasets.get("name")` wraps the native acquisition
  core and returns a `NirsDataset` using the bundled catalog;
- a static **site** — a browsable, qualified catalog with whole-bank dataviz and per-dataset
  identity cards.

The command-line entry point is **`n4a-datasets`**; see {doc}`getting_started`.

## Contents

```{toctree}
:maxdepth: 2
:caption: Get started

installation
getting_started
PUBLIC_ORIGIN_LOADING
SOURCE_INTEGRATION
QUALIFICATION_PROTOCOL
CURATION
RETRIEVAL_AUDIT
```

```{toctree}
:maxdepth: 2
:caption: Catalog

catalog
DATASET_STATUS
DATAVERSE_PENDING
```

```{toctree}
:maxdepth: 2
:caption: Reference

DESIGN
ARCHITECTURE
```

```{toctree}
:maxdepth: 1
:caption: Operations

PUBLISHING
RELEASING
maintenance/quality_gates
maintenance/release_checklist
```

## The nirs4all ecosystem

<!-- RTD slugs are assumed equal to the repo name; edit a :link: URL below if a slug differs at import. -->

::::{grid} 1 2 2 2
:gutter: 2

:::{grid-item-card} nirs4all
:link: https://nirs4all.readthedocs.io/en/latest/
Main Python modelling library — pipelines, SpectroDataset, predictions.
:::
:::{grid-item-card} nirs4all-io
:link: https://nirs4all-io.readthedocs.io/en/latest/
Dataset-assembly bridge → SpectroDataset (nirs4all-datasets reads through this).
:::
:::{grid-item-card} nirs4all-formats
:link: https://nirs4all-formats.readthedocs.io/en/latest/
Rust readers for ~58 NIRS/spectroscopy file formats.
:::
:::{grid-item-card} nirs4all-methods
:link: https://nirs4all-methods.readthedocs.io/en/latest/
Portable C-ABI PLS/NIRS engine (libn4m) + bindings.
:::
:::{grid-item-card} nirs4all-core
:link: https://nirs4all-core.readthedocs.io/en/latest/
Canonical portable aggregate distribution (Rust, Python, R, WASM, MATLAB/Octave).
:::
:::{grid-item-card} dag-ml
:link: https://dag-ml.readthedocs.io/en/latest/
Reproducible, OOF/leakage-safe ML coordinator.
:::
:::{grid-item-card} dag-ml-data
:link: https://dag-ml-data.readthedocs.io/en/latest/
Typed sample-aligned multi-source data contracts.
:::
::::
