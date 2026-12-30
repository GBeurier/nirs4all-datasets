# Datasheet — Chickpea leaf channels under salt stress

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Agriculture
- **Description:** Nine discrete exported channels per reading, with source treatment category.
- **Keywords:** Agriculture, UV-Vis
- **Contributor:** Saurav Bharadwaj; Sushmita Mena

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 200 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Channels | ams OSRAM AS7341 | UV-Vis | 415–910 nm | 200 | 9 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Category | metadata | categorical | *Not specified.* | n=200, missing=0, classes=4, top Control (×50) |
| record | metadata | categorical | *Not specified.* | n=200, missing=0, classes=200, top 10 (×1) |
| nacl_treatment | target | categorical | *Not specified.* | n=200, missing=0, classes=4, top Control (×50) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Chickpea leaf treatment category in Data.xlsx, with one control pot and one pot per nominal NaCl spray level.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Visible–NIR Reflectance Dataset of Sodic (Na⁺ Salinity) Stress in Chickpea Plants — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/hyp9msjt6h/files/538aaea4-b29b-4fd5-916f-3cae1a1a56ad/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** These channels are not a continuous spectrum. No physical plant key or calibrated reflectance scale is assumed. Keep source codes and label-related fields out of predictors.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Saurav Bharadwaj; Sushmita Mena (2026). Visible–NIR Reflectance Dataset of Sodic (Na⁺ Salinity) Stress in Chickpea Plants. Version 1. https://doi.org/10.17632/hyp9msjt6h.1
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1007/s40009-026-02467-2](https://doi.org/10.1007/s40009-026-02467-2)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `0bd5cd810168b77e6b4c64ef9b27413d2bb3630b75fa1185ba16270c05cb8585`
- **Processing hash:** `a9058e23258425c6aa981e73576513536d275687acb8d19a3e9b36392bf9e831` | **metadata hash:** `9ce28e0dfd25df60ff44149435ea99831448007766d41007f8322e132801a67b`
