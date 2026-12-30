# Datasheet — Moisture series of six mineral powders

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Geology & planetary materials
- **Description:** Measured powder reflectance along mineral-specific moisture gradients with acquisition codes.
- **Keywords:** Geology & planetary materials, VSWIR
- **Contributor:** Tingxuan Jiang; Harald van der Werff; Frank van Ruitenbeek; Arjan Dijkstra; Mark van der Meijde

## Composition

- **Alignment:** sample level; 6 sample(s), 1740 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 260–320 (mean 290).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | kao | FieldSpec 3 | VSWIR | 350–2500 nm | 280 | 2151 |
| X2 | gyp | FieldSpec 3 | VSWIR | 350–2500 nm | 260 | 2151 |
| X3 | mont | FieldSpec 3 | VSWIR | 350–2500 nm | 280 | 2151 |
| X4 | feph | FieldSpec 3 | VSWIR | 350–2500 nm | 320 | 2151 |
| X5 | mala | FieldSpec 3 | VSWIR | 350–2500 nm | 300 | 2151 |
| X6 | cal | FieldSpec 3 | VSWIR | 350–2500 nm | 300 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| mineral | target | categorical | *Not specified.* | n=1740, missing=0, classes=6, top FePh (×320) |
| moisture | target | numeric | wt% | n=1740, missing=0, range 0–71.78, mean 26.44 ± 21.1 |
| series | metadata | categorical | *Not specified.* | n=1740, missing=0, classes=4, top a (×435) |
| repeat | metadata | categorical | *Not specified.* | n=1740, missing=0, classes=5, top 1 (×348) |
| export_number | metadata | categorical | *Not specified.* | n=1740, missing=0, classes=48, top 2 (×39) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Measured powder reflectance along mineral-specific moisture gradients with acquisition codes.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Effect of changing moisture content on mineral spectra — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/w8x7j5rbc4/files/5aa0b321-2c90-4c6e-88ac-6401ed21b3b6/file_downloaded`
- Effect of changing moisture content on mineral spectra — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/w8x7j5rbc4/files/893ef8a3-f74c-463e-a768-539fe97d6230/file_downloaded`
- Effect of changing moisture content on mineral spectra — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/w8x7j5rbc4/files/bfa7da8d-0a43-4417-aed8-cd88258b631c/file_downloaded`
- Effect of changing moisture content on mineral spectra — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/w8x7j5rbc4/files/e39e54e2-72b8-4dc0-b6da-c5a084bc054b/file_downloaded`
- Effect of changing moisture content on mineral spectra — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/w8x7j5rbc4/files/f0747c09-d25f-4fee-ab73-a660faaf6ec7/file_downloaded`
- Effect of changing moisture content on mineral spectra — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/w8x7j5rbc4/files/f3e00a6b-4728-4802-bb0a-733c6d979478/file_downloaded`
- Effect of changing moisture content on mineral spectra — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/w8x7j5rbc4/files/fe0e724d-2a23-48ca-b40b-a75e08bfd81c/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Twenty readings per mineral and moisture level. Only six powder groups. Moisture applies to the whole level.
- **Curated views:** M: 3 fields, Y: 2 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Tingxuan Jiang; Harald van der Werff; Frank van Ruitenbeek; Arjan Dijkstra; Mark van der Meijde (2024). Effect of changing moisture content on mineral spectra. Version 2. https://doi.org/10.17632/w8x7j5rbc4.2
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
- **Content hash:** `60f93ca2347fc18538ba3bd65e5edc5be125e05f4ca0577f54ec3d2765a90f8c`
- **Processing hash:** `ec81c466f45324ec45f9fdfcd333a59b8dc2b1ee1f9d96627f25b46b68e2cadc` | **metadata hash:** `ee8de926f5f3fe86c3226f57a1861965201914c59088913bbfde58af6b9d7523`
