# Datasheet — Camel meat adulteration by ATR-FTIR

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Unaligned original spectra, mixture fraction and saved class for each of 749 prepared meat samples.
- **Keywords:** Food & beverages, MIR
- **Contributor:** 豪辉 周

## Composition

- **Alignment:** sample level; 749 sample(s), 2248 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–4 (mean 2.962).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | ATR grid 1 | *Not specified.* | MIR | 399.7–4000 cm-1 | 1688 | 7469 |
| X2 | ATR grid 2 | *Not specified.* | MIR | 400.2–4000 cm-1 | 132 | 7468 |
| X3 | ATR grid 3 | *Not specified.* | MIR | 1–7469 index | 10 | 7469 |
| X4 | ATR grid 4 | *Not specified.* | MIR | 399.7–4000 cm-1 | 418 | 7469 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| validation_fold | metadata | categorical | *Not specified.* | n=2248, missing=0, classes=6, top 1 (×385) |
| file_name | metadata | categorical | *Not specified.* | n=2248, missing=0, classes=2247, top P5-2-3.CSV (×2) |
| adulterant | metadata | categorical | *Not specified.* | n=2248, missing=0, classes=5, top Chicken (×451) |
| ratio | target | numeric | fraction (0-1) | n=2248, missing=0, range 0–1, mean 0.3602 ± 0.3655 |
| sample_number | metadata | categorical | *Not specified.* | n=2248, missing=0, classes=30, top 17 (×76) |
| measurement_number | metadata | categorical | *Not specified.* | n=2248, missing=0, classes=3, top 3 (×750) |
| class_id | metadata | categorical | *Not specified.* | n=2248, missing=0, classes=6, top 0 (×450) |
| scans | metadata | categorical | *Not specified.* | n=2248, missing=0, classes=2, top 3 (×2244) |
| class_label | target | categorical | *Not specified.* | n=2248, missing=0, classes=6, top Pure_Camel (×450) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- **original** (documented, not applied): development: 637, holdout: 112

## Collection process

- **Reference method:** Preparation fraction (0 to 1) and class label from the two manifests and class_labels.csv. No analytical concentration measurement or animal identity is implied.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Raw ATR-FTIR spectra for camel-meat adulteration analysis — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/tvj4wfyn6z/files/4a141e94-5119-4d42-b827-6a3a318a412c/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Preparation IDs do not identify animals. The preparation system differs from the actual class at zero fraction. Grid 3 uses channel positions because 10 exports have repeated rounded wavenumbers.
- **Curated views:** M: 7 fields, Y: 2 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. 豪辉 周 (2026). Raw ATR-FTIR spectra for camel-meat adulteration analysis. Version 1. https://doi.org/10.17632/tvj4wfyn6z.1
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
- **Content hash:** `7814307261e9ab70b2a9701a22366f175591514247bfc4549c7235ed5d890fc8`
- **Processing hash:** `83a30343365ded993ddb0f1e70ca1c9224f10c7d4e1132f3d93ce4d6fd425979` | **metadata hash:** `5516c88a5e0dd17d3f685127b393c27bc5548fac342690e8c549f9c146042da2`
