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
pear = n4ds_info('rocha_ceot_2019');
disp(pear.partitions);
catalog = n4ds_table_catalog('canopy', true);
disp({catalog.datasets.id});

id = 'canopy_treatment_2009_2016_to_cedar_ecosis';
item = n4ds_table_catalog(id);
disp(item.datasets.sources.resources.name);
```

Calling `n4ds_table_catalog()` includes every entry in this public catalog.
Check `sources.status` and `sources.reason` for unsupported preparations.
Rust enforces source eligibility even when given a local file.

Use the original filename declared by the source. Set `path` to a local
file or its parent directory for offline preparation. The optional
`source_id`, `version`, `view` and `partition` fields accept catalog names
or one-based choices such as `'#1'`. Use `n4ds info <id>` to see the choices
and their order. Omitting `source_id` selects the first catalog source.
The output directory must be new and its parent must already exist.

```matlab
original = fullfile('downloads', 'e244_multispec_raw_data.csv');
opts = struct('output_dir', 'canopy-local', 'path', original, 'source_id', '#1');
[csv_path, result] = n4ds_export_csv(id, opts);
spec = jsondecode(fileread(result.io_spec));
proof = jsondecode(fileread(result.provenance));
disp(csv_path);
disp(proof.downloads.sha256);
disp(result.selection);
```

Omit `path` for retrieval from the original provider. The optional
`retrieval` struct accepts `cache_dir`, `timeout_secs` and
`max_total_bytes`. The positional call
`n4ds_get(id, source_id, output_dir, path, retrieval)` is also available.

```matlab
limits = struct('timeout_secs', 120, 'max_total_bytes', 50000000);
online = n4ds_get(id, struct('output_dir', 'canopy-online', 'retrieval', limits));
replay = n4ds_get(id, struct('output_dir', 'canopy-replayed', ...
  'path', original, 'locked', result.lock));
```

Both helpers write the CSV, `io.json`, `provenance.json` and
`dataset.lock.json`. The corresponding result fields are `csv`, `io_spec`,
`provenance` and `lock`, alongside the resolved `selection`.
`n4ds_export_csv` also returns the CSV path as its first output. Supply
the lock path instead of selectors to replay the same selection and input
digests. Keep the four files together when moving the directory. IO
resolves the CSV filename relative to the spec and applies the declared
column roles, including `ignore` for targets excluded by the chosen view.
The provenance records acquisition mode, recipe identity, target mappings
and the observed SHA-256 of the original.

The low-level MEX calls `n4ds('table_catalog')` and
`n4ds('get_table', id, options_json)` return JSON text. The latter requires
`output_dir` and accepts the selector, lock and retrieval options above.

## Resolve and verify a canonical cache

```matlab
addpath('bindings/matlab');                 % n4ds + the +nirs4all_datasets package
index   = fileread('catalog/index.json');
contract = nirs4all_datasets.resolve(index, 'corn_eigenvector_nir');
cached   = '/path/to/existing/cache/corn_eigenvector_nir';
report   = jsondecode(nirs4all_datasets.verify_cached(contract, cached));
disp(report.ok);
```

The shipped index does not provide hosted canonical downloads. For public
originals and native table preparation, use `n4ds_originals` and `n4ds_get`.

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
