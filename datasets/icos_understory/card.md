# Datasheet — European forest understory campaign means

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plant ecology & vegetation
- **Description:** Site-level mean understory reflectance on nine exported grids.
- **Keywords:** Plant ecology & vegetation, VSWIR
- **Contributor:** Jan Pisek

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 40 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | mean_501 | *Not specified.* | VSWIR | 400–900 nm | 13 | 501 |
| X2 | mean_996 | *Not specified.* | VSWIR | 400.2–750.1 nm | 2 | 996 |
| X3 | mean_1472 | *Not specified.* | VSWIR | 400.2–900.1 nm | 19 | 1472 |
| X4 | mean_2101 | *Not specified.* | VSWIR | 400–2500 nm | 1 | 2101 |
| X5 | mean_998 | *Not specified.* | VSWIR | 400.2–750.7 nm | 1 | 998 |
| X6 | mean_1392 | *Not specified.* | VSWIR | 400.2–875.8 nm | 1 | 1392 |
| X7 | mean_2516 | *Not specified.* | VSWIR | 400.1–895.9 nm | 1 | 2516 |
| X8 | mean_499 | *Not specified.* | VSWIR | 400–898 nm | 1 | 499 |
| X9 | mean_500 | *Not specified.* | VSWIR | 400–899 nm | 1 | 500 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| site | metadata | categorical | *Not specified.* | n=40, missing=0, classes=40, top AT-Zbd (×1) |
| sheet_date | metadata | categorical | *Not specified.* | n=40, missing=0, classes=34, top 20170613 (×3) |
| table_date | metadata | categorical | *Not specified.* | n=40, missing=2, classes=32, top 20170613 (×3) |
| reported_device | metadata | categorical | *Not specified.* | n=40, missing=2, classes=5, top Ocean Optics FLAME-S-VIS-NIR-ES (×25) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Site-level mean understory reflectance on nine exported grids.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset of understory reflectance measurements across 40 ICOS Research Infrastructure and other forest ecosystem sites in Europe — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/m97y3kbvt8/files/0f12482a-0fa5-4c9b-b284-3c965b639e99/file_downloaded`
- Dataset of understory reflectance measurements across 40 ICOS Research Infrastructure and other forest ecosystem sites in Europe — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/m97y3kbvt8/files/d54fdacc-2608-4fbd-a576-3f006d7e5e28/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Sheet dates and reported site details can disagree. Standard deviations are not observations.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 4 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Jan Pisek (2021). Dataset of understory reflectance measurements across 40 ICOS Research Infrastructure and other forest ecosystem sites in Europe. Version 1. https://doi.org/10.17632/m97y3kbvt8.1
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.5194/bg-2020-360](https://doi.org/10.5194/bg-2020-360)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `23a476753272fc152a3bcfe2c006e3052f9da260c7d02244b4fe105584724035`
- **Processing hash:** `cb9d6f3e992af9613ec4a09a34a83e11b0cbe04ed7b6bebbe8f60f944768947b` | **metadata hash:** `7108033a836a322e7a01c392d57e526ab4165b4782945fbad3494e7031aa7368`
