# Datasheet — Leaf reflectance and transmittance in Viikki

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plant ecology & vegetation
- **Description:** Four published tables for both leaf surfaces of alder buckthorn, common hazel and European fly honeysuckle.
- **Keywords:** Plant ecology & vegetation, VSWIR
- **Contributor:** Audrey Mercier; Susanna Karlqvist; Aarne Hovi; Miina Rautiainen

## Composition

- **Alignment:** sample level; 54 sample(s), 216 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | spectra_R_adaxial | ASD FieldSpec 4 Standard-Res | VSWIR | 350–2500 nm | 54 | 2151 |
| X2 | spectra_T_adaxial | ASD FieldSpec 4 Standard-Res | VSWIR | 350–2500 nm | 54 | 2151 |
| X3 | spectra_T_abaxial | ASD FieldSpec 4 Standard-Res | VSWIR | 350–2500 nm | 54 | 2151 |
| X4 | spectra_R_abaxial | ASD FieldSpec 4 Standard-Res | VSWIR | 350–2500 nm | 54 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| leaf | metadata | categorical | *Not specified.* | n=54, missing=0, classes=54, top C_01_01 (×1) |
| bush_ID | metadata | categorical | *Not specified.* | n=54, missing=0, classes=9, top C_01 (×6) |
| species | target | categorical | *Not specified.* | n=54, missing=0, classes=3, top Corylus avellana (×18) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Bush species recorded per sample_ID in description.csv, decoded from README Table 1.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Leaf spectra of alder buckthorn, common hazel and European fly honeysuckle — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3bkrwhk4p3/files/2dc13cd6-16b8-48dc-81c3-490976f54492/file_downloaded`
- Leaf spectra of alder buckthorn, common hazel and European fly honeysuckle — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3bkrwhk4p3/files/c06c95ba-708d-4f16-afa0-e9c40f10e06c/file_downloaded`
- Leaf spectra of alder buckthorn, common hazel and European fly honeysuckle — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3bkrwhk4p3/files/c67617ff-8438-41e4-bb6e-4f8f88b8024f/file_downloaded`
- Leaf spectra of alder buckthorn, common hazel and European fly honeysuckle — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3bkrwhk4p3/files/c891fbd7-47b7-4c90-ada8-2d6085272348/file_downloaded`
- Leaf spectra of alder buckthorn, common hazel and European fly honeysuckle — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3bkrwhk4p3/files/58fffef7-7a44-4f9a-91e8-85f016354638/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Match by leaf code. The same leaves contribute multiple optical views. Keep source codes and label-related fields out of predictors.
- **Curated views:** M: 0 fields, Y: 1 fields, passport: 3 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Audrey Mercier; Susanna Karlqvist; Aarne Hovi; Miina Rautiainen (2023). Leaf spectra of alder buckthorn, common hazel and European fly honeysuckle. Version 1. https://doi.org/10.17632/3bkrwhk4p3.1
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
- **Content hash:** `e4e11b57c420039d614b2add386ecf6f2b894b61d1ca349c89822427e705aa7a`
- **Processing hash:** `ef3251b537ed9c12d9f068b1ac6d9d48f558eb5648d9dbb78a1caea4883cf3e9` | **metadata hash:** `878dedb5b10bb7f2edb0850a9eadba0527331f7c36942f617848f51683f7c3c2`
