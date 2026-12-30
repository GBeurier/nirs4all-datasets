# Datasheet — Boreal and temperate branch reflectance in Finland

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plant ecology & vegetation
- **Description:** Integrating sphere and contact probe measurements with separate source, tree, segment and measurement codes.
- **Keywords:** Plant ecology & vegetation, VSWIR
- **Contributor:** Jussi Juola; Miina Rautiainen; Aarne Hovi

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 1050 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | integrating_sphere_spectral_measurements | ASD FieldSpec 4 Standard-Res | VSWIR | 351–2500 nm | 210 | 2150 |
| X2 | contact_probe_spectral_measurements | ASD FieldSpec 4 Standard-Res | VSWIR | 351–2500 nm | 840 | 2150 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| tree_ID | metadata | categorical | *Not specified.* | n=1050, missing=0, classes=21, top 10 (×50) |
| tree_species | target | categorical | *Not specified.* | n=1050, missing=0, classes=7, top scots_pine (×150) |
| segment | metadata | categorical | *Not specified.* | n=1050, missing=0, classes=4, top 0 (×420) |
| measurement_ID | metadata | categorical | *Not specified.* | n=1050, missing=0, classes=10, top 1 (×105) |
| measurement_key | metadata | categorical | *Not specified.* | n=1050, missing=0, classes=1050, top contact_probe_spectral_measurements:10:0:1 (×1) |
| dbh | target | numeric | cm | n=1050, missing=0, range 11.2–38.5, mean 22.75 ± 8.133 |
| tree_height | target | numeric | m | n=1050, missing=0, range 9.2–29.1, mean 18.44 ± 6.117 |
| branch_height | target | numeric | m | n=1050, missing=0, range 4.5–19, mean 10 ± 5.088 |
| crown_base_height | target | numeric | m | n=1050, missing=0, range 1.4–16.4, mean 4.948 ± 4.565 |
| branch_total_length | target | numeric | m | n=1050, missing=0, range 2.3–5.2, mean 3.8 ± 0.8393 |
| branch_length_to_0_5cm | target | numeric | m | n=1050, missing=0, range 1.9–4.7, mean 3.338 ± 0.7953 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Field height of the cut branch above ground, recorded once per sampled tree. Measured branch length from base to the 0.5 cm diameter point, linked by tree_ID and species. Total measured length of the cut branch, shared by all readings from the sampled tree. Field height of the living crown base above ground, recorded once per tree. Field stem diameter at breast height (1.3 m) from the auxiliary tree table. Total field height of the sampled tree from the auxiliary tree table. Recorded tree species cross-checked against the auxiliary tree table for both instrument setups.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- A dataset of branch reflectance spectra for seven boreal and temperate tree species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/kvnx6vt8x9/files/01dbe87d-348e-470b-afd6-d67f7a747922/file_downloaded`
- A dataset of branch reflectance spectra for seven boreal and temperate tree species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/kvnx6vt8x9/files/0c2dc7df-45aa-4dea-aba7-db300629dfd8/file_downloaded`
- A dataset of branch reflectance spectra for seven boreal and temperate tree species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/kvnx6vt8x9/files/59a5be9b-ad8c-44bf-9efd-61643e93fdb8/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Unequal supports. Segment numbers alone do not identify a tree or a matched measurement. Keep source codes and label-related fields out of predictors.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 7 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Jussi Juola; Miina Rautiainen; Aarne Hovi (2025). A dataset of branch reflectance spectra for seven boreal and temperate tree species. Version 2. https://doi.org/10.17632/kvnx6vt8x9.2
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.dib.2025.112255](https://doi.org/10.1016/j.dib.2025.112255)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `f31264289a4c81a8b4462eeacd3a5d51a14f377b78baee6bfe202a64719e590c`
- **Processing hash:** `50a35e502f027db5c0888635add0c63c2f96f5cb0b4a37ce8a20dc0552d5ac9a` | **metadata hash:** `0b262e3a7ed50715753533cd7b5aeb049aad41d7280ae380ae1d4aae42cc86a2`
