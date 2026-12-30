# Datasheet — Marine plastic flight masks

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Campaign averages of image intensities over single-polymer masks in three aerial SWIR cubes.
- **Keywords:** Polymers & manufactured materials, NIR
- **Contributor:** Marco Balsi; Monica Moroni; Soufyane Bouchelaghem

## Composition

- **Alignment:** sample level; 3 sample(s), 15 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 5–5 (mean 5).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | flight_Apr22 | ImSpector NIR17 OEM | NIR | 940–1700 nm | 5 | 77 |
| X2 | flight_7Feb24 | ImSpector NIR17 OEM | NIR | 940–1700 nm | 5 | 77 |
| X3 | flight_21Feb24 | ImSpector NIR17 OEM | NIR | 940–1700 nm | 5 | 77 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| polymer | target | categorical | *Not specified.* | n=15, missing=0, classes=5, top PE (×3) |
| mask_pixels | metadata | numeric | *Not specified.* | n=15, missing=0, range 7.627e+04–8.391e+05, mean 2.752e+05 ± 2.187e+05 |
| overlap_removed | metadata | numeric | *Not specified.* | n=15, missing=0, range 0–160, mean 26.47 ± 53.43 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Campaign averages of image intensities over single-polymer masks in three aerial SWIR cubes.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- SWIR hyperspectral data cubes for plastics detection in the environment — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/25hfz5c8dt/files/039cf8c8-a945-4045-a4a5-a877fe2125dc/file_downloaded`
- SWIR hyperspectral data cubes for plastics detection in the environment — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/25hfz5c8dt/files/1848a7fa-de19-4d65-9e95-a15805eda72e/file_downloaded`
- SWIR hyperspectral data cubes for plastics detection in the environment — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/25hfz5c8dt/files/46e60282-1a54-47dd-bfdc-9b8d574cc761/file_downloaded`
- SWIR hyperspectral data cubes for plastics detection in the environment — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/25hfz5c8dt/files/5f2ce0a4-d2bf-4053-96a3-7134790ab56c/file_downloaded`
- SWIR hyperspectral data cubes for plastics detection in the environment — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/25hfz5c8dt/files/7e714fd9-c676-4c2b-9552-0a3984f9268c/file_downloaded`
- SWIR hyperspectral data cubes for plastics detection in the environment — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/25hfz5c8dt/files/8b96b33e-c330-44da-84a3-33dfc59be96d/file_downloaded`
- SWIR hyperspectral data cubes for plastics detection in the environment — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/25hfz5c8dt/files/92dba8cc-abe1-4da8-9fe1-f2ffe9d4c30c/file_downloaded`
- SWIR hyperspectral data cubes for plastics detection in the environment — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/25hfz5c8dt/files/e80b199b-ef5d-42b4-8a46-9611513cc57f/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Images encode 8-bit intensity. No radiometric calibration or per-object identity. December masks differ in size from the cube.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 2 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Marco Balsi; Monica Moroni; Soufyane Bouchelaghem (2025). SWIR hyperspectral data cubes for plastics detection in the environment. Version 1. https://doi.org/10.17632/25hfz5c8dt.1
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.3390/rs13081557](https://doi.org/10.3390/rs13081557)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `27a4868c31989a28daf5adbc59c715f204dbb314a42116cb8fedaf5d137371a2`
- **Processing hash:** `f3c2b4b5ece73df609c027f9ac38d9c0a0176c5d4b399098116b56db8f7c130c` | **metadata hash:** `5d4ee02872edb48d61524d23e8297493c38116c93b958588bf3f01e9d30f7839`
