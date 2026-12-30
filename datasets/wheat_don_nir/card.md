# Datasheet — Wheat deoxynivalenol before and after milling

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Two preparations of the same 408 wheat lots. DON and total DON by LC-MS/MS are reported separately in µg/kg. Values below 3.9 retain their raw censoring marks and have no numeric substitution.
- **Keywords:** Food & beverages, NIR
- **Contributor:** Nadeak, Dedy Leonardo; Anlanger, Maximilian; Rennhofer, Patrick; Sulyok, Michael; Freitag, Stephan

## Composition

- **Alignment:** sample level; 408 sample(s), 816 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | intact | FOSS DS2500 | NIR | 400–2500 nm | 408 | 4200 |
| X2 | milled | FOSS DS2500 | NIR | 400–2500 nm | 408 | 4200 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| lot | metadata | categorical | *Not specified.* | n=408, missing=0, classes=408, top 1003 (×1) |
| year | metadata | categorical | *Not specified.* | n=408, missing=0, classes=6, top 2022 (×177) |
| country | metadata | categorical | *Not specified.* | n=408, missing=0, classes=2, top Austria (×291) |
| don_raw | metadata | categorical | *Not specified.* | n=408, missing=0, classes=375, top <3.9 (×30) |
| total_don_raw | metadata | categorical | *Not specified.* | n=408, missing=0, classes=379, top <3.9 (×30) |
| source_outlier | metadata | categorical | *Not specified.* | n=408, missing=0, classes=2, top False (×404) |
| don | target | numeric | µg/kg | n=408, missing=30, range 4.317–1.608e+04, mean 902.1 ± 1243 |
| don_censored | metadata | categorical | *Not specified.* | n=408, missing=0, classes=2, top False (×378) |
| total_don | target | numeric | µg/kg | n=408, missing=30, range 4.317–1.726e+04, mean 1068 ± 1397 |
| total_don_censored | metadata | categorical | *Not specified.* | n=408, missing=0, classes=2, top False (×378) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Two preparations of the same 408 wheat lots. DON and total DON by LC-MS/MS are reported separately in µg/kg. Values below 3.9 retain their raw censoring marks and have no numeric substitution.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Near-Infrared spectral data of wheat samples contaminated with deoxynivalenol — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20931697/files/nirs_intact.xlsx?download=1`
- Near-Infrared spectral data of wheat samples contaminated with deoxynivalenol — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20931697/files/nirs_milled.xlsx?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Exported signal convention unresolved. Workbook outlier marks are metadata and all rows remain.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 8 fields, Y: 2 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Nadeak, Dedy Leonardo; Anlanger, Maximilian; Rennhofer, Patrick; Sulyok, Michael; Freitag, Stephan (2026). Near-Infrared spectral data of wheat samples contaminated with deoxynivalenol. Version v1. https://doi.org/10.5281/zenodo.20931697
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.26434/chemrxiv.15006267/v1](https://doi.org/10.26434/chemrxiv.15006267/v1)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `d6d83ef774bbf0ec76073bc3949941124cfba189ddd31f2a57bc628b21e2ca7e`
- **Processing hash:** `2b99962312955f66b02fed683a5be90bdcef99d0af5047d88fb59f7b765a756f` | **metadata hash:** `79543776a4340b0105a27172a3d6fb7458a40e16f489930068388d65e1c510e9`
