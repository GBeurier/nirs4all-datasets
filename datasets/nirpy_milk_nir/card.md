# Datasheet — Milk — NIR (Nirpy)

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** nirpy
- **Description:** Nirpy Research milk NIR classification. v2.0 standardized NIRS package: 1 spectral source(s), 1 declared target(s). Auto-generated from dataset_card.json (verify before publication).
- **Keywords:** nir, v2, nirpy
- **Contributor:** Nirpy Research GitHub data

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 450 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Nirpy Research milk NIR classification | *Not specified.* | NIR | 2–602 index | 450 | 601 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| labels | target | categorical | *Not specified.* | n=450, missing=0, classes=9, top 1 (×50) |
| repository_url | metadata | categorical | *Not specified.* | n=450, missing=0, classes=1, top https://github.com/nevernervous78/nirpyresearch (×450) |
| license | metadata | categorical | *Not specified.* | n=450, missing=0, classes=1, top MIT License (×450) |
| license_url | metadata | categorical | *Not specified.* | n=450, missing=0, classes=1, top https://raw.githubusercontent.com/nevernervous78/nirpyresearch/master/LICENSE (×450) |
| rights_status | metadata | categorical | *Not specified.* | n=450, missing=0, classes=1, top explicit_open (×450) |
| usage_scope | metadata | categorical | *Not specified.* | n=450, missing=0, classes=1, top public_reuse_possible (×450) |
| public_release_allowed | metadata | categorical | *Not specified.* | n=450, missing=0, classes=1, top True (×450) |
| spectroscopy_type | metadata | categorical | *Not specified.* | n=450, missing=0, classes=1, top NIR (×450) |
| axis_unit | metadata | categorical | *Not specified.* | n=450, missing=0, classes=1, top index (×450) |
| axis_min | metadata | numeric | *Not specified.* | n=450, missing=0, range 2–2, mean 2 ± 0 |
| axis_max | metadata | numeric | *Not specified.* | n=450, missing=0, range 602–602, mean 602 ± 0 |
| n_points_original | metadata | numeric | *Not specified.* | n=450, missing=0, range 601–601, mean 601 ± 0 |
| notes | metadata | categorical | *Not specified.* | n=450, missing=0, classes=1, top Converted from Nirpy Research GitHub raw data without interpolation or resampling. (×450) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- GitHub — kind `url`, access `open`, license *Not specified.*: `https://github.com/nevernervous78/nirpyresearch/blob/master/data/milk.csv`
- *Not specified.* — kind `url`, access `open`, license *Not specified.*: `https://raw.githubusercontent.com/nevernervous78/nirpyresearch/master/LICENSE`
- standardization script (maintainer-only) — kind `script`, access `manual`, license *Not specified.*: `source_to_standard.py`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Curation identity contract: Date/column-index-like identifier, physical identity not established; literal counting is rejected. Each label is reused in 9 different Y classes; the former 9/11 values did not describe replicates of the same milk.
- **Curated views:** M: 0 fields, Y: 1 fields, measurements: 0 fields, passport: 16 fields. Original variables and the versioned mapping are retained separately.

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
- **Content hash:** `d2c2c2371456639e9436aff3939ce90a96f11620cdc06a8ac418d0bac170a7a3`
- **Processing hash:** `d029880d538a0733aaba3abed45c156bd63964d9bf68b09b2bfb993964626b46` | **metadata hash:** `47162c36cd332d662d66ea77aaef6f10bc818b372caaef0bec78d17408b4ecb5`
