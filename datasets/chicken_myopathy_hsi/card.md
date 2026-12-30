# Datasheet — Visible and near-infrared breast-fillet spectra and myopathy annotations

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Three self-identifying tabular exports from hyperspectral imaging of chicken breast fillets. Native region, storage-time and myopathy codes are retained where supplied.
- **Keywords:** Food & beverages, hyperspectral
- **Contributor:** Míriam Muñoz-Lapeira

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 549 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Source-labelled absorbance | Pika L | hyperspectral | 386.6–1016 nm | 234 | 300 |
| X2 | ROI spectra | Pika L | hyperspectral | 386.6–1016 nm | 309 | 300 |
| X3 | Additional ROI spectra | Pika L | hyperspectral | 386.6–1016 nm | 6 | 300 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| source_row | metadata | categorical | *Not specified.* | n=549, missing=315, classes=234, top 1 (×1) |
| roi_code | metadata | categorical | *Not specified.* | n=549, missing=0, classes=540, top 12CR1-SM (×2) |
| storage_time | metadata | categorical | *Not specified.* | n=549, missing=309, classes=5, top 0 (×54) |
| WB | metadata | categorical | *Not specified.* | n=549, missing=309, classes=4, top 0 (×186) |
| SM | metadata | categorical | *Not specified.* | n=549, missing=309, classes=3, top 0 (×134) |
| reading | metadata | categorical | *Not specified.* | n=549, missing=0, classes=549, top Absorbance:1 (×1) |
| chicken_group | metadata | categorical | *Not specified.* | n=549, missing=0, classes=175, top Storage-8 (×9) |
| wooden_breast_grade | target | categorical | *Not specified.* | n=549, missing=309, classes=4, top 0 (×186) |
| spaghetti_meat_grade | target | categorical | *Not specified.* | n=549, missing=309, classes=3, top 0 (×134) |
| storage_stage | target | categorical | *Not specified.* | n=549, missing=309, classes=5, top 0 (×54) |
| myopathy | metadata | categorical | *Not specified.* | n=549, missing=263, classes=5, top SM-WS (×93) |
| roi_myopathy | target | categorical | *Not specified.* | n=549, missing=263, classes=5, top SM-WS (×93) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Regional MIOP category from hsi_roimod.txt. Empty cells remain unlabelled. SM source grade on storage trial spectra, including the additional regions. Time code for storage trial measurements. The original codes are retained as categories. WB source grade on storage trial spectra, including the additional regions.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- VISIBLE NEAR-INFRARED HYPERSPECTRAL IMAGING AS A TOOL TO CHARACTERISE CHICKEN BREASTS WITH MYOPATHIES AND THEIR DURABILITY — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3k6t4jnsrz/files/00c1e9d5-8343-4aab-bf95-452c137a3095/file_downloaded`
- VISIBLE NEAR-INFRARED HYPERSPECTRAL IMAGING AS A TOOL TO CHARACTERISE CHICKEN BREASTS WITH MYOPATHIES AND THEIR DURABILITY — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3k6t4jnsrz/files/032c534c-c7a5-47d5-bcb7-26148e5be765/file_downloaded`
- VISIBLE NEAR-INFRARED HYPERSPECTRAL IMAGING AS A TOOL TO CHARACTERISE CHICKEN BREASTS WITH MYOPATHIES AND THEIR DURABILITY — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3k6t4jnsrz/files/1ec9ed2f-f7fb-460c-bfe8-1869afc37867/file_downloaded`
- VISIBLE NEAR-INFRARED HYPERSPECTRAL IMAGING AS A TOOL TO CHARACTERISE CHICKEN BREASTS WITH MYOPATHIES AND THEIR DURABILITY — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3k6t4jnsrz/files/387d861b-22f4-4125-a640-bb8df470fe72/file_downloaded`
- VISIBLE NEAR-INFRARED HYPERSPECTRAL IMAGING AS A TOOL TO CHARACTERISE CHICKEN BREASTS WITH MYOPATHIES AND THEIR DURABILITY — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3k6t4jnsrz/files/5853cc0d-3ee0-413f-86a4-7871efcd418f/file_downloaded`
- VISIBLE NEAR-INFRARED HYPERSPECTRAL IMAGING AS A TOOL TO CHARACTERISE CHICKEN BREASTS WITH MYOPATHIES AND THEIR DURABILITY — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3k6t4jnsrz/files/66bd19fd-d301-4ce9-a4f0-01819f3e7ef8/file_downloaded`
- VISIBLE NEAR-INFRARED HYPERSPECTRAL IMAGING AS A TOOL TO CHARACTERISE CHICKEN BREASTS WITH MYOPATHIES AND THEIR DURABILITY — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3k6t4jnsrz/files/7fe74e0b-1a67-4583-b700-ec332828868c/file_downloaded`
- VISIBLE NEAR-INFRARED HYPERSPECTRAL IMAGING AS A TOOL TO CHARACTERISE CHICKEN BREASTS WITH MYOPATHIES AND THEIR DURABILITY — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3k6t4jnsrz/files/86e02ab6-52b2-4a69-a89b-bee6545d8d67/file_downloaded`
- VISIBLE NEAR-INFRARED HYPERSPECTRAL IMAGING AS A TOOL TO CHARACTERISE CHICKEN BREASTS WITH MYOPATHIES AND THEIR DURABILITY — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3k6t4jnsrz/files/896b4568-a78a-4a12-ac49-943ac9790502/file_downloaded`
- VISIBLE NEAR-INFRARED HYPERSPECTRAL IMAGING AS A TOOL TO CHARACTERISE CHICKEN BREASTS WITH MYOPATHIES AND THEIR DURABILITY — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3k6t4jnsrz/files/9307d3e8-23f1-4308-aefe-6518e69256f9/file_downloaded`
- VISIBLE NEAR-INFRARED HYPERSPECTRAL IMAGING AS A TOOL TO CHARACTERISE CHICKEN BREASTS WITH MYOPATHIES AND THEIR DURABILITY — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3k6t4jnsrz/files/c685de37-f066-44ec-af0d-e833b765f34a/file_downloaded`
- VISIBLE NEAR-INFRARED HYPERSPECTRAL IMAGING AS A TOOL TO CHARACTERISE CHICKEN BREASTS WITH MYOPATHIES AND THEIR DURABILITY — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3k6t4jnsrz/files/d8272234-413b-4a8d-a986-d51ce054b946/file_downloaded`
- VISIBLE NEAR-INFRARED HYPERSPECTRAL IMAGING AS A TOOL TO CHARACTERISE CHICKEN BREASTS WITH MYOPATHIES AND THEIR DURABILITY — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3k6t4jnsrz/files/e9602964-4510-49ff-80cb-10106d3cc6b3/file_downloaded`
- VISIBLE NEAR-INFRARED HYPERSPECTRAL IMAGING AS A TOOL TO CHARACTERISE CHICKEN BREASTS WITH MYOPATHIES AND THEIR DURABILITY — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3k6t4jnsrz/files/ffe7b1e9-599a-4617-bd39-afabcbab6617/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The six additional ROI traces reappear on the absorbance scale. Keep linked groups together. Missing myopathy labels stay missing. Do not equate group codes across experiments. Keep source codes and label-related fields out of predictors.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 3 fields, passport: 7 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Míriam Muñoz-Lapeira (2024). VISIBLE NEAR-INFRARED HYPERSPECTRAL IMAGING AS A TOOL TO CHARACTERISE CHICKEN BREASTS WITH MYOPATHIES AND THEIR DURABILITY. Version 1. https://doi.org/10.17632/3k6t4jnsrz.1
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
- **Content hash:** `3f4f97b096a4413667234cf5a88d8173819d8d2f0e880db1f0368ae747238d66`
- **Processing hash:** `96938eff216166a719c5e835b4865c27a7b88fdd6c4bb87247af23abd64de125` | **metadata hash:** `3885915ac5697960a7cf6cbc5dd52f6cc961b0e68be9dc2e70cc462389c1bc2d`
