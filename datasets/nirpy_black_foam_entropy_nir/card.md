# Datasheet — Black foam — NIR (Nirpy entropy series)

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** nirpy
- **Description:** Nirpy Research black foam entropy smoothing NIR. v2.0 standardized NIRS package: 3 spectral source(s), 0 declared target(s). Auto-generated from dataset_card.json (verify before publication).
- **Keywords:** nir, v2, nirpy
- **Contributor:** Nirpy Research NIR_black_foam_nirpy.zip

## Composition

- **Alignment:** sample level; 500 sample(s), 1500 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X_absorbance | Nirpy Research black foam entropy smoothing NIR - absorbance | *Not specified.* | NIR | 901.8–1701 nm | 500 | 228 |
| X_reference_signal | Nirpy Research black foam entropy smoothing NIR - reference signal | *Not specified.* | NIR | 901.8–1701 nm | 500 | 228 |
| X_sample_signal | Nirpy Research black foam entropy smoothing NIR - sample signal | *Not specified.* | NIR | 901.8–1701 nm | 500 | 228 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| sample_material | metadata | categorical | *Not specified.* | n=500, missing=0, classes=1, top black_foam (×500) |
| host_date_time | metadata | categorical | *Not specified.* | n=500, missing=0, classes=500, top 18/11/23 @ 11:36:37 (×1) |
| system_temp_c | metadata | numeric | *Not specified.* | n=500, missing=0, range 29–36.81, mean 33.74 ± 2.244 |
| detector_temp_c | metadata | numeric | *Not specified.* | n=500, missing=0, range 24.1–33.44, mean 29.14 ± 2.78 |
| humidity_percent | metadata | numeric | *Not specified.* | n=500, missing=0, range 17.92–30.45, mean 22.75 ± 3.66 |
| lamp_pd | metadata | numeric | *Not specified.* | n=500, missing=0, range 3767–3780, mean 3772 ± 2.86 |
| serial_number | metadata | numeric | *Not specified.* | n=500, missing=0, range 6.1e+06–6.1e+06, mean 6.1e+06 ± 0 |
| scan_config_name | metadata | categorical | *Not specified.* | n=500, missing=0, classes=1, top Column 1 (×500) |
| scan_config_type | metadata | categorical | *Not specified.* | n=500, missing=0, classes=1, top Slew (×500) |
| start_wavelength_nm | metadata | numeric | *Not specified.* | n=500, missing=0, range 900–900, mean 900 ± 0 |
| end_wavelength_nm | metadata | numeric | *Not specified.* | n=500, missing=0, range 1700–1700, mean 1700 ± 0 |
| exposure_ms | metadata | numeric | *Not specified.* | n=500, missing=0, range 0.635–0.635, mean 0.635 ± 1.111e-16 |
| digital_resolution | metadata | numeric | *Not specified.* | n=500, missing=0, range 228–228, mean 228 ± 0 |
| pga_gain | metadata | numeric | *Not specified.* | n=500, missing=0, range 64–64, mean 64 ± 0 |
| total_measurement_time_sec | metadata | numeric | *Not specified.* | n=500, missing=0, range 1.6–1.611, mean 1.608 ± 0.00391 |
| absorbance_nonfinite_values_replaced | metadata | numeric | *Not specified.* | n=500, missing=0, range 0–5, mean 0.628 ± 0.8361 |
| repository_url | metadata | categorical | *Not specified.* | n=500, missing=0, classes=1, top https://github.com/nevernervous78/nirpyresearch (×500) |
| blog_url | metadata | categorical | *Not specified.* | n=500, missing=0, classes=1, top https://nirpyresearch.com/spectra-smoothing-based-on-information-entropy/ (×500) |
| license | metadata | categorical | *Not specified.* | n=500, missing=0, classes=1, top MIT License (×500) |
| license_url | metadata | categorical | *Not specified.* | n=500, missing=0, classes=1, top https://raw.githubusercontent.com/nevernervous78/nirpyresearch/master/LICENSE (×500) |
| rights_status | metadata | categorical | *Not specified.* | n=500, missing=0, classes=1, top explicit_open (×500) |
| usage_scope | metadata | categorical | *Not specified.* | n=500, missing=0, classes=1, top public_reuse_possible (×500) |
| public_release_allowed | metadata | categorical | *Not specified.* | n=500, missing=0, classes=1, top True (×500) |
| spectroscopy_type | metadata | categorical | *Not specified.* | n=500, missing=0, classes=1, top NIR (×500) |
| axis_unit | metadata | categorical | *Not specified.* | n=500, missing=0, classes=1, top nm (×500) |
| axis_min | metadata | numeric | *Not specified.* | n=500, missing=0, range 901.8–901.8, mean 901.8 ± 2.276e-13 |
| axis_max | metadata | numeric | *Not specified.* | n=500, missing=0, range 1701–1701, mean 1701 ± 0 |
| n_points_original | metadata | numeric | *Not specified.* | n=500, missing=0, range 228–228, mean 228 ± 0 |
| target_status | metadata | categorical | *Not specified.* | n=500, missing=0, classes=1, top no_sample_level_target_in_source (×500) |
| notes | metadata | categorical | *Not specified.* | n=500, missing=0, classes=1, top Instrument CSV contains absorbance, sample signal, and reference signal, exported as aligned X blocks without smoothing or resampling. Non-finite absorbance values caused by zero sample signal are written as missing values. (×500) |
| source_archive | metadata | categorical | *Not specified.* | n=500, missing=0, classes=1, top NIR_black_foam_nirpy.zip (×500) |
| source_member_file | metadata | categorical | *Not specified.* | n=500, missing=0, classes=500, top NIR_black_foam_nirpy/column1_singleExposureColumn 1_123028_20231118_113637.csv (×1) |
| source_scan_number | metadata | numeric | *Not specified.* | n=500, missing=0, range 1.23e+05–1.235e+05, mean 1.233e+05 ± 144.5 |
| source_scan_date | metadata | categorical | *Not specified.* | n=500, missing=0, classes=1, top 20231118 (×500) |
| source_scan_time | metadata | numeric | *Not specified.* | n=500, missing=0, range 1.136e+05–1.151e+05, mean 1.144e+05 ± 424.8 |
| source_use_case | metadata | categorical | *Not specified.* | n=500, missing=0, classes=1, top information entropy smoothing tutorial (×500) |
| source_context | metadata | categorical | *Not specified.* | n=500, missing=0, classes=1, top 500 independent NIR acquisitions from the same black foam sample. (×500) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- GitHub — kind `url`, access `open`, license *Not specified.*: `https://github.com/nevernervous78/nirpyresearch/blob/master/data/NIR_black_foam_nirpy.zip`
- *Not specified.* — kind `url`, access `open`, license *Not specified.*: `https://nirpyresearch.com/spectra-smoothing-based-on-information-entropy/`
- *Not specified.* — kind `url`, access `open`, license *Not specified.*: `https://raw.githubusercontent.com/nevernervous78/nirpyresearch/master/LICENSE`
- standardization script (maintainer-only) — kind `script`, access `manual`, license *Not specified.*: `source_to_standard.py`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Curation identity contract: Sample identifier declared in M
- **Curated views:** M: 7 fields, Y: 0 fields, measurements: 0 fields, passport: 33 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Research and benchmarking.
- **Access policy:** Manual download / private-use-only per source.

### Related publications

- *No related publication.*

## Distribution

- **License:** LicenseRef-not-cleared
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** MIT license permits use, copy, modification, publication, distribution, sublicensing and sale with copyright/license notice.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.2.0 | **schema/protocol:** 2.0
- **Content hash:** `f36afe72bd15fb9d7127f80585ff99c2307f6af6a342989d18698ed66ff9f394`
- **Processing hash:** `821942f7b5db3235dab258c115fdd5762377f5117b9445f8b1fc097248ce2666` | **metadata hash:** `3d718f6aa6d5a9884ac5c53cc8246b837e280dd8e856953f3166be05929dc710`
