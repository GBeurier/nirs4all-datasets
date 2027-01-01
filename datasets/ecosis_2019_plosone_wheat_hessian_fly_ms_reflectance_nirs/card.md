# Datasheet — Wheat and Hessian fly 2019 — reflectance

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** ecosis
- **Description:** EcoSIS 2019 PLOSONE wheat hessian fly ms (reflectance). v2.0 standardized NIRS package: 1 spectral source(s), 2 declared target(s). Auto-generated from dataset_card.json (verify before publication).
- **Keywords:** nir, v2, ecosis
- **Contributor:** 2019 PLOSONE wheat hessian fly ms

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 74 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | C_N_data.csv | SVC 1024i | NIR | 350–2500 nm | 74 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| N | target | numeric | *Not specified.* | n=74, missing=0, range 1.901–6.152, mean 4.292 ± 1.091 |
| C | target | numeric | *Not specified.* | n=74, missing=0, range 37.9–42.96, mean 40.15 ± 1.048 |
| ecosis_resource_id | metadata | categorical | *Not specified.* | n=74, missing=0, classes=1, top 03ed9c21-3120-455c-acb4-53711b2eb381 (×74) |
| site | metadata | categorical | *Not specified.* | n=74, missing=74, classes=0, — |
| location | metadata | categorical | *Not specified.* | n=74, missing=0, classes=1, top West Lafayette, IN (×74) |
| country | metadata | categorical | *Not specified.* | n=74, missing=74, classes=0, — |
| latitude | metadata | categorical | *Not specified.* | n=74, missing=74, classes=0, — |
| longitude | metadata | categorical | *Not specified.* | n=74, missing=74, classes=0, — |
| coordinate_precision_notes | metadata | categorical | *Not specified.* | n=74, missing=0, classes=1, top source-provided coordinates when available (×74) |
| year | metadata | categorical | *Not specified.* | n=74, missing=74, classes=0, — |
| date | metadata | categorical | *Not specified.* | n=74, missing=74, classes=0, — |
| species | metadata | categorical | *Not specified.* | n=74, missing=74, classes=0, — |
| genus | metadata | categorical | *Not specified.* | n=74, missing=74, classes=0, — |
| family | metadata | categorical | *Not specified.* | n=74, missing=74, classes=0, — |
| plant_part | metadata | categorical | *Not specified.* | n=74, missing=0, classes=1, top Leaf (×74) |
| canopy_or_leaf | metadata | categorical | *Not specified.* | n=74, missing=74, classes=0, — |
| instrument | metadata | categorical | *Not specified.* | n=74, missing=0, classes=1, top SVC 1024i (×74) |
| acquisition_mode | metadata | categorical | *Not specified.* | n=74, missing=0, classes=1, top Contact (×74) |
| signal_type | metadata | categorical | *Not specified.* | n=74, missing=0, classes=1, top reflectance (×74) |
| axis_unit | metadata | categorical | *Not specified.* | n=74, missing=0, classes=1, top nm (×74) |
| axis_min | metadata | numeric | *Not specified.* | n=74, missing=0, range 350–350, mean 350 ± 0 |
| axis_max | metadata | numeric | *Not specified.* | n=74, missing=0, range 2500–2500, mean 2500 ± 0 |
| n_points_original | metadata | numeric | *Not specified.* | n=74, missing=0, range 2151–2151, mean 2151 ± 0 |
| publication_doi | metadata | categorical | *Not specified.* | n=74, missing=0, classes=1, top 10.21232/dep7jvyq \| 10.21232/qpx6-2145 (×74) |
| citation | metadata | categorical | *Not specified.* | n=74, missing=0, classes=1, top CamposMedina C Cotrozzi L Stuart JJ Couture. 2019 PLOSONE wheat hessian fly ms. Data set. Available on-line [http://ecosis.org] from the Ecological Spectral Information System (EcoSIS). doi:10.21232/qpx6-2145 (×74) |
| license | metadata | categorical | *Not specified.* | n=74, missing=0, classes=1, top not specified (×74) |
| rights_status | metadata | categorical | *Not specified.* | n=74, missing=0, classes=1, top manual_review_needed (×74) |
| usage_scope | metadata | categorical | *Not specified.* | n=74, missing=0, classes=1, top private_use_only (×74) |
| notes | metadata | categorical | *Not specified.* | n=74, missing=0, classes=1, top EcoSIS package 2019-plosone-wheat-hessian-fly-ms, no interpolation applied by project. (×74) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- *Not specified.* — kind `url`, access `open`, license *Not specified.*: `https://data.ecosis.org/dataset/2019-plosone-wheat-hessian-fly-ms`
- standardization script (maintainer-only) — kind `script`, access `manual`, license *Not specified.*: `source_to_standard.py`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Curation identity contract: Sample identifier declared in M
- **Curated views:** M: 0 fields, Y: 2 fields, measurements: 0 fields, passport: 31 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Research and benchmarking; private use only.
- **Access policy:** Manual download / private-use-only per source.

### Related publications

- 2019 PLOSONE wheat hessian fly ms — [10.21232/qpx6-2145](https://doi.org/10.21232/qpx6-2145)
- *Not specified.* — [10.21232/dep7jvyq](https://doi.org/10.21232/dep7jvyq)

## Distribution

- **License:** LicenseRef-not-cleared
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** EcoSIS license is missing or unclear; private/internal conversion only by v0.5 policy.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.2.0 | **schema/protocol:** 2.0
- **Content hash:** `984227d07ed52d3785b060652e513c5e64a50f4cc3ed542ecb51015fcb04618f`
- **Processing hash:** `a52d88bc794971c3a8d74b122fcaedf5a16eb776b3e6b6115f862e5aca31ec8b` | **metadata hash:** `712d5311b5dab7f1c0b896e44f34872e0af1a7b6d2955c18fcff57d24ea8a855`
