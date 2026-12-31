<!-- SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later -->
# Native Python access to public tables

The `nirs4all-datasets` wheel includes the Rust extension `nirs4all_datasets._n4ds`.
Use `nirs4all_datasets.native` for the public origin recipes shared with the
browser. The main package also provides [other acquisition routes](../../README.md).

See [native public datasets](../../docs/NATIVE.md) for original-file verification,
the multi-instrument Butter example and exact operation coverage.

## Inspect support offline

```python
from nirs4all_datasets import native

dataset_id = "canopy_treatment_2009_2016_to_cedar_ecosis"
choices = native.info(dataset_id)
print(choices["default"])
if "partitions" in choices:
    print(choices["partitions"])
catalog = native.catalog()
entry = next(item for item in catalog["datasets"] if item["id"] == dataset_id)
for source in entry["sources"]:
    print(source["id"], source["status"], source.get("reason", ""))
    for resource in source["resources"]:
        print(resource["name"], resource["url"])
```

A public catalog entry can have an unsupported recipe. Check the source status
before choosing a recipe. Each export prepares one source. The first declared
source is the default. Choose a different one by ID, name or one-based position
with `source_id`. The selectors `version`, `view` and `partition` accept a name or
one-based position from `native.info()`. Unsupported
sources and unknown categories raise an error before writing any prepared data.

## Use a table

```python
# Use the cache or download the original from the author's URL.
table = native.get(dataset_id, cache_dir="./cache", max_total_bytes=100_000_000)
print(table.csv, table.io_spec, table.provenance)

# Alternatively use an existing original file and write a lasting copy offline.
saved = native.export_csv(
    dataset_id,
    "canopy-export",
    path="./originals/e244_multispec_raw_data.csv",
    source_id="X",
)
```

`path` accepts the exact published filename or its containing directory.
It disables network access. The download limit applies to transfers. Local
and cached files can be larger. Preparation reads the original into memory.

`get` uses temporary output until the Python process exits unless you pass
`output_dir`. Both calls require an explicit destination to be a new directory
under an existing parent. Keep the four output files together when moving them.

* The CSV contains spectral columns, mapped targets, identifiers and metadata.
* `io.json` declares column roles, units and identity with a relative CSV path.
  `table.to_io_spec()` returns a fresh dictionary using an absolute path.
* `provenance.json` records the recipe profile and version, identity policy,
  acquisition route, original and prepared CSV hashes, and target mappings.
  `verified` indicates that the original matches a pinned SHA-256. For
  `observed-unpinned`, the digest identifies the received bytes and the
  recipe supplies no expected checksum for independent verification.
* `dataset.lock.json` binds the selection and input and output digests. Pass
  `locked=saved.lock` instead of selectors to replay with the same files.

With the `[io]` extra, load either the object or the portable declaration.

```python
import nirs4all_io

assembled = nirs4all_io.load(table, target="assembled")
restored = nirs4all_io.load(saved.io_spec, target="assembled")
```

The `[nirs4all]` extra accepts `table` as the dataset in
`nirs4all.run(recipe, table)` through the same `to_io_spec()` adapter.
Select a recipe appropriate to the target and observation identities. The
example records observation identity only.

## Development

From the repository root, build the embedded extension with `maturin develop`
and run `python -m pytest tests/test_native_table.py`. The tests use synthetic
rows and a local origin cache. IO and SDK checks require their respective extras.
