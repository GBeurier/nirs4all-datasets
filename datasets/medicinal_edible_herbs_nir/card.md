# Datasheet — Medicinal and edible herbs, 48 classes

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Row-aligned class vectors paired to the identically prefixed spectra matrices.
- **Keywords:** Food & beverages, NIR
- **Contributor:** Hao Zhang

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 144 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Plant spectra | *Not specified.* | NIR | 1–240 index | 144 | 240 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| class_code | target | categorical | *Not specified.* | n=144, missing=0, classes=48, top 0 (×3) |
| native_group | metadata | categorical | *Not specified.* | n=144, missing=0, classes=3, top test (×48) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Row-aligned class vectors paired to the identically prefixed spectra matrices.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Medicine-Food Homologous Herbs — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/f8r7cpgyjn/files/22847dd3-39e1-4eb7-a535-24bd147aa2e1/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Three source tables each contain all 48 classes. A class code does not establish a specimen identity.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 1 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Hao Zhang (2025). Medicine-Food Homologous Herbs. Version 1. https://doi.org/10.17632/f8r7cpgyjn.1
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
- **Content hash:** `3449131cd9a295693e0b4d60fcfb5b104c26597f89ccef286115b88593b353b7`
- **Processing hash:** `9ac3d4394dba528ed01662150c62eaee8376a6417f20af799feb589c0eeec7ba` | **metadata hash:** `11837a4b1b6ff0face51e76e18c1702a48b43a847ba23ea0bfa01eb1b80b228d`
