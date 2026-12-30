# Datasheet — Polymer reference pellets by ATR-FTIR

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Nine instrument files with two native header conventions. The MIRacle10 accessory uses diamond and ZnSe. Numeric values are percent transmittance.
- **Keywords:** Polymers & manufactured materials, MIR
- **Contributor:** Vesna Teofilovic

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 9 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Infrared | Shimadzu Infinity 1s | MIR | 399.3–4000 cm-1 | 9 | 1868 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| specimen_file | metadata | categorical | *Not specified.* | n=9, missing=0, classes=9, top HDPE2.txt (×1) |
| polymer_label | target | categorical | *Not specified.* | n=9, missing=1, classes=8, top HDPE (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Polymer abbreviations from eight reference filenames. OSMOR3 is unresolved. Single spectra per assigned class.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- ATR FTIR microbeads — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/g4xktbg9s3/files/0cbba6ae-ba4d-4a1c-b4b3-773c5697ebda/file_downloaded`
- ATR FTIR microbeads — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/g4xktbg9s3/files/1abefa9f-f0cc-4f9c-b4c5-7664b4318c8f/file_downloaded`
- ATR FTIR microbeads — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/g4xktbg9s3/files/2acefd19-514f-453b-9a3d-4aff72ce8046/file_downloaded`
- ATR FTIR microbeads — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/g4xktbg9s3/files/405a4604-4973-477d-94ff-63931fc37577/file_downloaded`
- ATR FTIR microbeads — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/g4xktbg9s3/files/54929a81-6771-4a3a-901b-31fe9942cc14/file_downloaded`
- ATR FTIR microbeads — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/g4xktbg9s3/files/6def80ab-db93-4a48-b3cf-8f1917d64d3c/file_downloaded`
- ATR FTIR microbeads — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/g4xktbg9s3/files/7b12f005-3864-4ff8-a34b-e94a1fd31710/file_downloaded`
- ATR FTIR microbeads — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/g4xktbg9s3/files/a86bf139-933d-4012-8648-ee783e6a2e27/file_downloaded`
- ATR FTIR microbeads — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/g4xktbg9s3/files/d935328f-d303-4665-8e07-9a57d7d1d96b/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The original filenames identify spectra. No mapping to independent lots is available. Keep source codes and label-related fields out of predictors.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 0 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Vesna Teofilovic (2021). ATR FTIR microbeads. Version 1. https://doi.org/10.17632/g4xktbg9s3.1
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *No related publication.*

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `ffbcad4a3164d5963a8194ff19f49fdf7165c5af221215f09268ef1cd8b48e85`
- **Processing hash:** `5e69f1244f8313b6a28fbde43276395ace36cd86afbec73deaa096a805d246ec` | **metadata hash:** `4f06ca4f27a4f952cb708ad635f6ea3224a552d368d5ce4d3c03f1ae5f5f5e64`
