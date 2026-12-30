<!-- SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later -->
# nirs4all-datasets — MATLAB / Octave binding

The MEX shim (`n4ds.c`) calls the Rust acquisition library through its C ABI.
The public table helpers use `jsonencode` and `jsondecode` from MATLAB or Octave.

See [native public datasets](../../docs/NATIVE.md) for original-file verification,
the multi-instrument Butter example and exact operation coverage.

## Find and prepare a public table

The embedded catalog is available offline. Search by a case-insensitive
substring of the dataset ID, name or description. The second argument limits
results to datasets with a supported source preparation.

```matlab
addpath('bindings/matlab');
catalog = n4ds_table_catalog('canopy', true);
disp({catalog.datasets.id});

id = 'canopy_treatment_2009_2016_to_cedar_ecosis';
item = n4ds_table_catalog(id);
disp(item.datasets.sources.resources.name);
```

Calling `n4ds_table_catalog()` includes every entry in this public catalog.
Check `sources.status` and `sources.reason` for unsupported preparations.
Rust enforces source eligibility even when given a local file.

Use the original filename declared by the source. Passing a local file or
its parent directory as the fourth argument keeps the operation offline.
An empty source ID selects `X`. The output directory must be new and its
parent must already exist.

```matlab
original = fullfile('downloads', 'e244_multispec_raw_data.csv');
[csv_path, result] = n4ds_export_csv(id, 'X', 'canopy-local', original);
spec = jsondecode(fileread(result.io_spec));
proof = jsondecode(fileread(result.provenance));
disp(csv_path);
disp(proof.downloads.sha256);
```

Omit the fourth argument or pass `''` for retrieval from the original provider.
The optional fifth argument accepts a retrieval struct with `cache_dir`,
`timeout_secs` and `max_total_bytes`.

```matlab
limits = struct('timeout_secs', 120, 'max_total_bytes', 50000000);
result = n4ds_get(id, 'X', 'canopy-online', '', limits);
```

Both helpers write the same three files. `n4ds_get` returns the paths in
`result.csv`, `result.io_spec` and `result.provenance`. `n4ds_export_csv`
also provides the CSV path as its first output. Keep the CSV, `io.json`
and `provenance.json` together when moving the directory. IO resolves the
CSV filename relative to the spec. The spec records feature, target and
metadata roles, axis units and observation and sample identity. The
provenance records acquisition mode, recipe identity, target mappings and
the observed SHA-256 of the original. An `observed-unpinned` hash identifies
the bytes read on this run. The profile makes no canonical equivalence claim.

The low-level MEX calls `n4ds('table_catalog')` and
`n4ds('get_table', id, options_json)` return JSON text. The latter requires
`source_id` and `output_dir`, with optional `path` and `retrieval`.

## Resolve and verify a canonical cache

```matlab
addpath('bindings/matlab');                 % n4ds + the +nirs4all_datasets package
index   = fileread('catalog/index.json');
contract = nirs4all_datasets.resolve(index, 'corn_eigenvector_nir');
opts     = jsonencode(struct('token', getenv('NIRS4ALL_DATAVERSE_TOKEN')));
status   = jsondecode(nirs4all_datasets.fetch(contract, opts));
report   = nirs4all_datasets.verify_cached(contract, status.dir);
```

## Build

Source distribution: download the `nirs4all-datasets-matlab-octave-<version>.zip`
GitHub Release asset (or this directory), then build against the prebuilt
`libnirs4all_datasets_capi`:

```bash
# from the repo root, with the Rust toolchain on PATH:
bash bindings/matlab/build_and_test.sh      # Octave: builds the capi, the mex, runs smoke.m
# or inside MATLAB/Octave, after setting N4DS_INCLUDE / N4DS_CAPI_DIR:
build                                        # build.m
run('smoke.m')
```

The same archive serves MATLAB (`mex`) and Octave (`mkoctfile --mex`, via `mex`).
The offline smoke includes a synthetic local table, source filtering,
portable IO paths, missing cells, provenance and overwrite refusal.
