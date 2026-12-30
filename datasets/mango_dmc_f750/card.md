# Datasheet — Mango dry matter with two overlapping F750 exports

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Release 6. The 12,011 v3 spectra (device 15006) form a verified subset of 85,401 v4 spectra from 31 device codes. Both views retain their native labels. Dry matter by oven drying. Group by reference_no and identify repeated spectra by spectra_no.
- **Keywords:** Food & beverages, NIR
- **Contributor:** Nicholas Anderson; Kerry Walsh; Phul Subedi; Jeremy Walsh

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 97412 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | MangoDMC_NIR_Data_v3 | Felix Instruments F750 15006 | NIR | 285–1200 nm | 12011 | 306 |
| X2 | MangoDMC_NIR_Data_v4 | Felix Instruments F750 | NIR | 285–1200 nm | 85401 | 306 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| legacy_Set | metadata | categorical | *Not specified.* | n=97412, missing=85401, classes=4, top Cal (×7413) |
| legacy_Season | metadata | categorical | *Not specified.* | n=97412, missing=85401, classes=5, top 3 (×4966) |
| legacy_Region | metadata | categorical | *Not specified.* | n=97412, missing=85401, classes=2, top NT (×8461) |
| legacy_Date | metadata | categorical | *Not specified.* | n=97412, missing=85401, classes=48, top 23/10/2017 (×1198) |
| legacy_Type | metadata | categorical | *Not specified.* | n=97412, missing=85401, classes=2, top Hard Green (×10031) |
| legacy_Cultivar | metadata | categorical | *Not specified.* | n=97412, missing=85401, classes=10, top Caly (×3460) |
| legacy_Pop | metadata | categorical | *Not specified.* | n=97412, missing=85401, classes=114, top 6 (×308) |
| legacy_Temp | metadata | categorical | *Not specified.* | n=97412, missing=85401, classes=4, top No (×7638) |
| legacy_DM | metadata | categorical | *Not specified.* | n=97412, missing=85401, classes=4824, top 15.37574 (×8) |
| dry_matter | target | numeric | % | n=97412, missing=0, range 7.993–27.81, mean 15.94 ± 2.468 |
| reading | metadata | categorical | *Not specified.* | n=97412, missing=0, classes=97412, top v3:10 (×1) |
| reference_no | metadata | categorical | *Not specified.* | n=97412, missing=0, classes=10560, top 100 (×44) |
| instrument | metadata | categorical | *Not specified.* | n=97412, missing=0, classes=31, top 15006 (×27051) |
| spectra_no | metadata | categorical | *Not specified.* | n=97412, missing=0, classes=85401, top 1798 (×2) |
| partition_1 | metadata | categorical | *Not specified.* | n=97412, missing=12011, classes=3, top train (×57822) |
| outlier_flag_1 | metadata | categorical | *Not specified.* | n=97412, missing=12011, classes=3, top 0 (×78159) |
| subsequent_flag_1 | metadata | categorical | *Not specified.* | n=97412, missing=12011, classes=7, top 0 (×77789) |
| train_partition_1 | metadata | categorical | *Not specified.* | n=97412, missing=12011, classes=2, top calibration (×68212) |
| sample_order_1 | metadata | categorical | *Not specified.* | n=97412, missing=12011, classes=85401, top 28262 (×1) |
| partition_ext | metadata | categorical | *Not specified.* | n=97412, missing=95644, classes=2, top anderson_external_val (×1448) |
| origin | metadata | categorical | *Not specified.* | n=97412, missing=12011, classes=3, top nich (×71944) |
| population | metadata | categorical | *Not specified.* | n=97412, missing=12011, classes=199, top 112800 (×1600) |
| date | metadata | categorical | *Not specified.* | n=97412, missing=13777, classes=89, top 2017-10-23 (×6000) |
| season | metadata | categorical | *Not specified.* | n=97412, missing=12011, classes=7, top 2017 (×27312) |
| region | metadata | categorical | *Not specified.* | n=97412, missing=12011, classes=2, top NT (×54732) |
| cultivar | metadata | categorical | *Not specified.* | n=97412, missing=12011, classes=10, top caly (×24529) |
| physio_stage | metadata | categorical | *Not specified.* | n=97412, missing=12011, classes=2, top green (×57638) |
| temp | metadata | categorical | *Not specified.* | n=97412, missing=12011, classes=4, top undef (×60149) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Release 6. The 12,011 v3 spectra (device 15006) form a verified subset of 85,401 v4 spectra from 31 device codes. Both views retain their native labels. Dry matter by oven drying. Group by reference_no and identify repeated spectra by spectra_no.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Mango DMC and NIR spectra — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/46htwnp833/files/10975117-717b-4504-a372-7845b4c42237/file_downloaded`
- Mango DMC and NIR spectra — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/46htwnp833/files/747b2613-4d0a-4628-8aaf-8fc5547d286e/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Never concatenate the views as independent observations. Export 285–1200 nm at 3 nm versus 309–1149 nm in the v3 protocol. Two missing spectral cells retained. Reference codes can span inconsistent dates or cultivars.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 27 fields, Y: 1 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Nicholas Anderson; Kerry Walsh; Phul Subedi; Jeremy Walsh (2026). Mango DMC and NIR spectra. Version 6. https://doi.org/10.17632/46htwnp833.6
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.saa.2024.124003](https://doi.org/10.1016/j.saa.2024.124003)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `225f9d297bac1be407e4464a63701efac15ab0f5d5d85aa1592b386cf44878e7`
- **Processing hash:** `1290ccac9ad3a8e1265be3335319a959da4db32c72414dd894f9b0acd34e65df` | **metadata hash:** `7a867b38057e093c2e1c36de18e679c3b32d0433fce053aa168bd1b7fcb26c3f`
