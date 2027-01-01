# Original-file preparation audit, 1 January 2027

This review covers 104 additions to the original-file workflow in the 0.8.0
catalog. The reference is the December integration at `c2af293` in
`dcornet/nirs4all-datasets_pdf` and the matching local editions. No source
measurements, provider credentials or private paths belong in the repository.

## What was measured

| Input | Added datasets | Selected sources | Check |
| --- | ---: | ---: | --- |
| Public provider files | 23 | 60 | Native preparation, IO and comparison with reference tables |
| Local originals with canonical Parquet | 47 | 1,072 | Native preparation, IO and comparison with the canonical edition |
| Local originals with standard CSV | 34 | 43 | Native preparation, IO and comparison with the standard edition |

The 1,120 sources with a canonical reference were checked on the machine
holding the data. The comparison used the native plan, projected CSV and IO
assembly. It checked the axis, observation order, sample keys, measurements
and available variables. Precision sidecars were joined by observation ID.
The numerical comparison used tolerances of 1e-10 for double precision
and 1e-6 for single precision. The checks include all 858 polymer grids
and all 13 KSSL blocks. They do not establish that observations are independent.

For the other 55 sources, the original directory and the historical CSV directory
were each passed to the native table loader. Numeric fields were compared with
tolerance `1e-6 * (1 + max(abs(a), abs(b)))`. The comparison included coordinate
headers, observation and sample keys, signal cells and target fields. The
following edition differences matter for reproducibility.

- The NCD NeoSpectra workbook differs in the last decimal place of 25 wavelength
  labels. Matching the original grid to within 1.1e-11 nm preserves 2,350 measured
  cells absent from the historical CSV. No values were interpolated. The UvA
  projection matches zero-padded numeric PAM codes to existing unpadded
  reference codes for 89 samples shared between instruments and keeps the original code in `source_sample_id`.
- For eight univariate TimeSeries archives and OHPL soil, the author files do
  not supply an exact physical grid. Their original-file plans use column
  positions. The older tables retain their historical coordinates.
- The UCPH bread experiment contains 324 scans. The author design identifies
  36 loaves by treatment, storage day and loaf number. The original-file plan
  keeps those groups through position and replicate measurements. The older
  table has one generated sample identifier per scan.

## Scientific and access constraints

- Raman partition labels are preserved as metadata. They are not new splits
  offered by `info`. For the Kaiser export, the six records with identical
  signals and conflicting references retain the labels only in archive
  metadata. The corresponding target cells are empty.
- The RWTH concentration matrices follow the published row order. No independent
  physical key exists for these joins. No normalization is applied.
- For large image archives, use a native filesystem binding. The file is
  verified before reading the selected members. The WASM32 catalog identifies
  archives too large for a single byte buffer with `native_only`. Standard
  tables remain a separate local option.
- An authorized directory never triggers a network request. A complete
  provider inventory takes precedence over a canonical copy. A checksum
  failure is surfaced to the caller.

## Reproduce an individual check

Run these commands from a checkout with the matching Formats and IO owners.
Use distinct empty output directories for each representation.

```sh
n4ds info new_dec26_s0525
n4ds origin-plan new_dec26_s0525 --source X
n4ds standard-plan new_dec26_s0525 --source X
n4ds get new_dec26_s0525 --source X --path ./originals --out ./author-result
n4ds get new_dec26_s0525 --source X --path ./canonical --out ./reference-result
```

The [remaining input register](curated-inputs-required.csv) lists every structured
card that still needs a curated copy. The five public entries are the ChEMBL
calculated spectra, Dryad lizard reflectance, Fairdata ligament spectra and
the two Harvard Dataverse studies. The public catalog gives the provider routes.
A declared request does not guarantee a current download or supply access rights.

## Host and retrieval checks

The Linux native loader, R, Octave, PyO3 and both WASM builds under Node
produced matching CSV digests on the same local originals for the following
four selections. These checks cover preparation and export. They do not
qualify model retraining or prediction across hosts.

| Dataset | Source | Original representation |
| --- | --- | --- |
| `mendeley_eliquid_alpha_mid_opus_manual` | `X` | OPUS files in the Mendeley ZIP |
| `nirpy_milk_nir` | `X` | Author CSV |
| `timeseries_cafe_instantane_espece_cafe_ts` | `X` | TimeSeries TRAIN and TEST files |
| `ohpl_beer_nir` | `X` | RDX2 workspace |

Live CLI retrieval into an empty cache followed by a second run using
`--locked dataset.lock.json` reproduced the same CSV bytes for the Alpha
e-liquid dataset, `mendeley_diesel_biodiesel_ftmir_opus` and
`zenodo_tomato_leaf_stress_visnir_matio` (default source).
The local owner checkouts used Formats commit `b50603c` and IO 0.8.1.
