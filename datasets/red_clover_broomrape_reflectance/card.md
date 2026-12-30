# Datasheet — Red clover leaf reflectance under small broomrape parasitism

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Agriculture
- **Description:** Four source workbooks separate field and greenhouse campaigns in 2024 and 2025. Native reflectance represents means of two to three readings per leaf, with source treatment annotations.
- **Keywords:** Agriculture, VSWIR
- **Contributor:** Prayusha Bhattarai; Iram Mujahid Iqbal; Jing Zhou; Carol Mallory-Smith; Pete Berry

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 114 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | 2024 Field | ASD FieldSpec 4 | VSWIR | 350–2500 nm | 24 | 2151 |
| X2 | 2024 GH | ASD FieldSpec 4 | VSWIR | 350–2500 nm | 24 | 2151 |
| X3 | 2025 Field | ASD FieldSpec 4 | VSWIR | 350–2500 nm | 20 | 2151 |
| X4 | 2025 GH | ASD FieldSpec 4 | VSWIR | 350–2500 nm | 46 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| native_sample_code | metadata | categorical | *Not specified.* | n=114, missing=0, classes=75, top Sample_1 (×4) |
| treatment | target | categorical | *Not specified.* | n=114, missing=0, classes=2, top healthy (×57) |
| treatment_code | metadata | categorical | *Not specified.* | n=114, missing=0, classes=2, top 0 (×57) |
| campaign | metadata | categorical | *Not specified.* | n=114, missing=0, classes=4, top 2025 GH (×46) |
| reading | metadata | categorical | *Not specified.* | n=114, missing=0, classes=114, top 2024 Field:healthy:Sample_1 (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Post-emergence healthy or parasitized red clover status in Sheet1, cross-checked against the treatment code in every campaign.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Data for: Hyperspectral sensing to identify Orobanche minor parasitism in red clover — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/4kmm7j3kfz/files/01b77fa7-ff40-4e56-8cfe-d445fde804ec/file_downloaded`
- Data for: Hyperspectral sensing to identify Orobanche minor parasitism in red clover — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/4kmm7j3kfz/files/14cbe137-b1ee-4e29-84fe-dba3f4b7216c/file_downloaded`
- Data for: Hyperspectral sensing to identify Orobanche minor parasitism in red clover — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/4kmm7j3kfz/files/214cbca5-38dc-43e2-a6fc-5d3988cb4f2e/file_downloaded`
- Data for: Hyperspectral sensing to identify Orobanche minor parasitism in red clover — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/4kmm7j3kfz/files/8e056a95-124c-40fa-99d7-f2adc6917132/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Plant codes recur across workbooks and sometimes across treatments in the same workbook. No cross-campaign physical plant identity is established. Keep source codes and label-related fields out of predictors.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 1 fields, passport: 3 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Prayusha Bhattarai; Iram Mujahid Iqbal; Jing Zhou; Carol Mallory-Smith; Pete Berry (2026). Data for: Hyperspectral sensing to identify Orobanche minor parasitism in red clover. Version 1. https://doi.org/10.17632/4kmm7j3kfz.1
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
- **Content hash:** `6f59f49fcdc674ae9722f76bd2d606d6195865970ddc2bf97999607125bf4817`
- **Processing hash:** `b01252ceb0a103570c17db77ff0136ab2e6844e02fd3495c256cda385c36a29a` | **metadata hash:** `370e3f2f333ee45bf780189361974f5448098763adef4b1d336783715aad8b2e`
