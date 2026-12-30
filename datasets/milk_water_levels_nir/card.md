# Datasheet — Milk water study, untreated near infrared series

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Milk water study, untreated near infrared series. Original measurement support and native keys.
- **Keywords:** Food & beverages, NIR
- **Contributor:** Qing Liang

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 160 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Unprocessed | NIRmagic3500 | NIR | 1–901 index | 160 | 901 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| reported_level | target | numeric | % | n=160, missing=0, range 86.9–93.9, mean 90.4 ± 2.298 |
| discriminant_code | metadata | categorical | *Not specified.* | n=160, missing=2, classes=2, top 1 (×140) |
| adulteration_status | target | categorical | *Not specified.* | n=160, missing=0, classes=2, top water added (×140) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** The study documents 20 original controls at 86.9% and 140 preparations with added water. Exact agreement on all 158 common profiles with the binary table. Two controls have no binary file match. Total water mass percentage in NONE.xlsx, column 902. The baseline is the mean of three direct drying measurements. Other levels are nominal preparations, not added-water percentages. Liang et al. (2025), sample preparation.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- "Detection of Water Adulteration Levels in Milk Using Near-Infrared Spectroscopy Combined with Chemometrics"Supplementary documents — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/fdsz3z2c7x/files/09295371-9e54-4c1e-9101-2ac566fad499/file_downloaded`
- "Detection of Water Adulteration Levels in Milk Using Near-Infrared Spectroscopy Combined with Chemometrics"Supplementary documents — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/fdsz3z2c7x/files/5e7449ea-fc4c-46d4-8c1b-8ab044f0ede9/file_downloaded`
- "Detection of Water Adulteration Levels in Milk Using Near-Infrared Spectroscopy Combined with Chemometrics"Supplementary documents — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/fdsz3z2c7x/files/6ae7bb3e-9cf2-4abf-810a-8bdb3c5bbc4f/file_downloaded`
- "Detection of Water Adulteration Levels in Milk Using Near-Infrared Spectroscopy Combined with Chemometrics"Supplementary documents — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/fdsz3z2c7x/files/b2d55bcc-682b-4972-9325-4f43a3cbb3d9/file_downloaded`
- "Detection of Water Adulteration Levels in Milk Using Near-Infrared Spectroscopy Combined with Chemometrics"Supplementary documents — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/fdsz3z2c7x/files/c402611a-1ae4-4ecd-a403-b3aad32c649c/file_downloaded`
- "Detection of Water Adulteration Levels in Milk Using Near-Infrared Spectroscopy Combined with Chemometrics"Supplementary documents — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/fdsz3z2c7x/files/dbd52f6d-6a03-4c03-a982-8a9c4f479484/file_downloaded`
- "Detection of Water Adulteration Levels in Milk Using Near-Infrared Spectroscopy Combined with Chemometrics"Supplementary documents — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/fdsz3z2c7x/files/eb5a05d5-58c8-4265-98dc-2424dc3c1b76/file_downloaded`
- "Detection of Water Adulteration Levels in Milk Using Near-Infrared Spectroscopy Combined with Chemometrics"Supplementary documents — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/fdsz3z2c7x/files/edcf6356-ef0d-4fe1-a44c-f8c605e47d46/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The binary workbook has no exact match for rows 19 and 20. Both are controls according to the preparation protocol. Preserve channel indices for the headerless matrix. Keep source codes and label-related fields out of predictors.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Qing Liang (2025). "Detection of Water Adulteration Levels in Milk Using Near-Infrared Spectroscopy Combined with Chemometrics"Supplementary documents. Version 1. https://doi.org/10.17632/fdsz3z2c7x.1
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.3168/jds.2025-26631](https://doi.org/10.3168/jds.2025-26631)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `cccc1ffb71ce1e1b8d181877d3613976da22ea24d9999dbc9baf438fca4a358a`
- **Processing hash:** `50f5eb061a9679ebe86adbab853e362ac3051dea7a8c0ecf847daff7e4024308` | **metadata hash:** `25cd723cfd86319ede9804b43706fcec01b5911acf91a50c8eb62cd397323311`
