# Datasheet — 3D LMA experiment — canopy reflectance

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** ecosis
- **Description:** EcoSIS 3D LMA Canopy Level Spectra (reflectance). v2.0 standardized NIRS package: 1 spectral source(s), 3 declared target(s). Auto-generated from dataset_card.json (verify before publication).
- **Keywords:** nir, v2, ecosis
- **Contributor:** 3D LMA Canopy Level Spectra

## Composition

- **Alignment:** sample level; 59 sample(s), 59 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | chlus_et_al_3D_LMA_NEON_refl_brdf.csv | NEON AOP | NIR | 405–2445 nm | 59 | 351 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| easting | target | numeric | *Not specified.* | n=59, missing=0, range 3.027e+05–7.296e+05, mean 4.063e+05 ± 1.812e+05 |
| northing | target | numeric | *Not specified.* | n=59, missing=0, range 5.037e+06–5.127e+06, mean 5.104e+06 ± 2.545e+04 |
| lma_g_m2 | target | numeric | *Not specified.* | n=59, missing=0, range 48.26–117.7, mean 84.81 ± 16.34 |
| ecosis_resource_id | metadata | categorical | *Not specified.* | n=59, missing=0, classes=1, top 0290ec63-4a5b-4168-aa43-4e6664db57f7 (×59) |
| site | metadata | categorical | *Not specified.* | n=59, missing=59, classes=0, — |
| location | metadata | categorical | *Not specified.* | n=59, missing=0, classes=1, top NEON Domain 5 Great Lakes (×59) |
| country | metadata | categorical | *Not specified.* | n=59, missing=59, classes=0, — |
| latitude | metadata | categorical | *Not specified.* | n=59, missing=59, classes=0, — |
| longitude | metadata | categorical | *Not specified.* | n=59, missing=59, classes=0, — |
| coordinate_precision_notes | metadata | categorical | *Not specified.* | n=59, missing=0, classes=1, top source-provided coordinates when available (×59) |
| year | metadata | numeric | *Not specified.* | n=59, missing=0, range 2016–2017, mean 2017 ± 0.4644 |
| date | metadata | categorical | *Not specified.* | n=59, missing=59, classes=0, — |
| species | metadata | categorical | *Not specified.* | n=59, missing=59, classes=0, — |
| genus | metadata | categorical | *Not specified.* | n=59, missing=59, classes=0, — |
| family | metadata | categorical | *Not specified.* | n=59, missing=59, classes=0, — |
| plant_part | metadata | categorical | *Not specified.* | n=59, missing=0, classes=1, top Canopy (×59) |
| canopy_or_leaf | metadata | categorical | *Not specified.* | n=59, missing=0, classes=1, top canopy (×59) |
| instrument | metadata | categorical | *Not specified.* | n=59, missing=0, classes=1, top NEON AOP (×59) |
| acquisition_mode | metadata | categorical | *Not specified.* | n=59, missing=0, classes=1, top Proximal (×59) |
| signal_type | metadata | categorical | *Not specified.* | n=59, missing=0, classes=1, top reflectance (×59) |
| axis_unit | metadata | categorical | *Not specified.* | n=59, missing=0, classes=1, top nm (×59) |
| axis_min | metadata | numeric | *Not specified.* | n=59, missing=0, range 405–405, mean 405 ± 0 |
| axis_max | metadata | numeric | *Not specified.* | n=59, missing=0, range 2445–2445, mean 2445 ± 0 |
| n_points_original | metadata | numeric | *Not specified.* | n=59, missing=0, range 351–351, mean 351 ± 0 |
| publication_doi | metadata | categorical | *Not specified.* | n=59, missing=0, classes=1, top 10.1016/j.rse.2020.112043 \| 10.21232/dep7jvyq (×59) |
| citation | metadata | categorical | *Not specified.* | n=59, missing=0, classes=1, top Chlus et al.. 2020. 3D LMA Canopy Level Spectra. Data set. Available on-line [http://ecosis.org] from the Ecological Spectral Information System (EcoSIS) (×59) |
| license | metadata | categorical | *Not specified.* | n=59, missing=0, classes=1, top not specified (×59) |
| rights_status | metadata | categorical | *Not specified.* | n=59, missing=0, classes=1, top manual_review_needed (×59) |
| usage_scope | metadata | categorical | *Not specified.* | n=59, missing=0, classes=1, top private_use_only (×59) |
| notes | metadata | categorical | *Not specified.* | n=59, missing=0, classes=1, top EcoSIS package 3d-lma-canopy-level-spectra, no interpolation applied by project. (×59) |
| source_plot_id | metadata | categorical | *Not specified.* | n=59, missing=0, classes=59, top plot01_2016 (×1) |
| source_year | metadata | numeric | *Not specified.* | n=59, missing=0, range 2016–2017, mean 2017 ± 0.4644 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- *Not specified.* — kind `url`, access `open`, license *Not specified.*: `https://data.ecosis.org/dataset/3d-lma-canopy-level-spectra`
- standardization script (maintainer-only) — kind `script`, access `manual`, license *Not specified.*: `source_to_standard.py`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Curation identity contract: Source plot × year; grouped by the source column retained in M. Exported multiplicity does not prove the number of scans averaged upstream.
- **Curated views:** M: 2 fields, Y: 3 fields, measurements: 0 fields, passport: 30 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Research and benchmarking; private use only.
- **Access policy:** Manual download / private-use-only per source.

### Related publications

- Mapping three-dimensional variation in leaf mass per area with imaging spectroscopy and lidar in a temperate broadleaf forest — [10.1016/j.rse.2020.112043](https://doi.org/10.1016/j.rse.2020.112043)
- *Not specified.* — [10.21232/dep7jvyq](https://doi.org/10.21232/dep7jvyq)

## Distribution

- **License:** LicenseRef-not-cleared
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** EcoSIS license is missing or unclear; private/internal conversion only by v0.5 policy.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.2.0 | **schema/protocol:** 2.0
- **Content hash:** `e3805c30776e404fe084e3cd1e355ded5f4884f19ba2e100db3b665bc0f1eeb7`
- **Processing hash:** `7b2775a0c8fc9ef66cb61287b68f90537ad3202ff504e0943fae96852b0b6d62` | **metadata hash:** `af02913eb494e5afdeedd092447ed9f43a76a46b1b9ee3b4d47ef4012a3d564e`
