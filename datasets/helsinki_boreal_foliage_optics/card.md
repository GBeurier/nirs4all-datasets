# Datasheet — Helsinki-area reflectance and transmittance of leaf and needle samples

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plant ecology & vegetation
- **Description:** Adaxial and abaxial measurements, with separately supplied original and Savitzky–Golay-filtered views. The provider declares the shared sample order in its README.
- **Keywords:** Plant ecology & vegetation, VSWIR
- **Contributor:** Aarne Hovi; Miina Rautiainen

## Composition

- **Alignment:** sample level; 708 sample(s), 5664 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | reflectance_A | FieldSpec 4 | VSWIR | 350–2500 nm | 708 | 2151 |
| X2 | reflectance_A-filtered | FieldSpec 4 | VSWIR | 350–2500 nm | 708 | 2151 |
| X3 | reflectance_B | FieldSpec 4 | VSWIR | 350–2500 nm | 708 | 2151 |
| X4 | reflectance_B-filtered | FieldSpec 4 | VSWIR | 350–2500 nm | 708 | 2151 |
| X5 | transmittance_A | FieldSpec 4 | VSWIR | 350–2500 nm | 708 | 2151 |
| X6 | transmittance_A-filtered | FieldSpec 4 | VSWIR | 350–2500 nm | 708 | 2151 |
| X7 | transmittance_B | FieldSpec 4 | VSWIR | 350–2500 nm | 708 | 2151 |
| X8 | transmittance_B-filtered | FieldSpec 4 | VSWIR | 350–2500 nm | 708 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| date | metadata | categorical | *Not specified.* | n=708, missing=0, classes=43, top 06-Jul-2016 (×36) |
| species | metadata | categorical | *Not specified.* | n=708, missing=0, classes=26, top BETPEN (×114) |
| tree_nr | metadata | categorical | *Not specified.* | n=708, missing=0, classes=3, top 1 (×354) |
| canopy_position | metadata | categorical | *Not specified.* | n=708, missing=0, classes=2, top BOTTOM (×354) |
| age_cohort | target | categorical | *Not specified.* | n=708, missing=0, classes=2, top c0 (×552) |
| sample_nr | metadata | categorical | *Not specified.* | n=708, missing=0, classes=12, top 1 (×222) |
| foliage_code | metadata | categorical | *Not specified.* | n=708, missing=0, classes=708, top 01-Aug-2016:PICABI:2:BOTTOM:c0:1 (×1) |
| tree_species | target | categorical | *Not specified.* | n=708, missing=0, classes=25, top BETPEN (×114) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Recorded foliage cohort from sample_list.csv, c0 for current-year foliage and c1 for one-year-old needles. Species code in sample_list.csv, combining the documented Picea glauca variety PICGLAA with PICGLA at species rank.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Leaf and needle spectra for 25 boreal tree species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/nvgjcn5nsx/files/1d6e2a58-c9b4-425a-8219-cee084371f91/file_downloaded`
- Leaf and needle spectra for 25 boreal tree species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/nvgjcn5nsx/files/205a9e71-c1f7-4ff0-9e23-b121cdb4c287/file_downloaded`
- Leaf and needle spectra for 25 boreal tree species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/nvgjcn5nsx/files/63d8b080-170b-48bf-881b-07f29a2e2889/file_downloaded`
- Leaf and needle spectra for 25 boreal tree species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/nvgjcn5nsx/files/7a95d8d8-103c-4fc7-ab91-72d3b79bb32c/file_downloaded`
- Leaf and needle spectra for 25 boreal tree species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/nvgjcn5nsx/files/b8296b2b-8c32-4038-9b1a-e065f8fd2af7/file_downloaded`
- Leaf and needle spectra for 25 boreal tree species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/nvgjcn5nsx/files/bed29603-c0a2-4642-9ad2-5f98c5c44a22/file_downloaded`
- Leaf and needle spectra for 25 boreal tree species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/nvgjcn5nsx/files/e1834f05-e5ba-4ddb-ad4f-44ff8af30c95/file_downloaded`
- Leaf and needle spectra for 25 boreal tree species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/nvgjcn5nsx/files/f56c138c-2ae6-4e07-82d2-498e72289285/file_downloaded`
- Leaf and needle spectra for 25 boreal tree species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/nvgjcn5nsx/files/fee08805-bfaf-483a-b924-b18d7656d1b6/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The 132 unmeasured B-side spectra remain masked. The filtered files also mask noisy wavelength ranges. Several foliage samples belong to the same tree. Tree and repeated campaign context remains source-local. Keep source codes and label-related fields out of predictors.
- **Curated views:** M: 4 fields, Y: 2 fields, passport: 3 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Aarne Hovi; Miina Rautiainen (2022). Leaf and needle spectra for 25 boreal tree species. Version 1. https://doi.org/10.17632/nvgjcn5nsx.1
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.14214/sf.7753](https://doi.org/10.14214/sf.7753)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `fa21a4574a012a5feb46b900b5c254cf988e9c55790c5d5dc8a1c78cf686f49c`
- **Processing hash:** `933de3a193619c31f4388b5858ecd598ccd884b9bf03a74aa05c0e9aa5698f5f` | **metadata hash:** `fda4832237bb140864f7f372b1aa24cd38025e48bc2448d2e712ab283041b7c0`
