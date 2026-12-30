# Datasheet — Reclaimed wastewater fertigation

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Water
- **Description:** Transflectance measurements of inlet and outlet solutions with original DSO row classes.
- **Keywords:** Water, NIR
- **Contributor:** Riccardo Gasbarrone; Giuseppe Bonifazi

## Composition

- **Alignment:** sample level; 26 sample(s), 1620 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 60–120 (mean 62.31).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | water | *Not specified.* | NIR | 1000–1800 nm | 1620 | 801 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| native_file | metadata | categorical | *Not specified.* | n=1620, missing=0, classes=1560, top R_3_5_01_00000.asd (×2) |
| dso_id | metadata | categorical | *Not specified.* | n=1620, missing=0, classes=78, top R 10/05/2022 8 01 (×40) |
| location | target | categorical | *Not specified.* | n=1620, missing=0, classes=2, top Outlet (×1380) |
| conductivity | target | numeric | mS/cm | n=1620, missing=0, range 1.75–9.15, mean 3.996 ± 1.518 |
| ph | target | numeric | *Not specified.* | n=1620, missing=0, range 2.78–7.19, mean 5.803 ± 1.029 |
| temperature | target | numeric | °C | n=1620, missing=0, range 24.6–28, mean 26.3 ± 0.9206 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Transflectance measurements of inlet and outlet solutions with original DSO row classes.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- A dataset of Near InfraRed (NIR) spectra collected in transflectance mode on acqueos fetigation solutions from reclaimed wastewater — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/7r7ydtgw4v/files/c103f60c-d60b-4986-bc39-19b8813bf711/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Group by sampling event. Replicates share a reference.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 4 fields, Y: 2 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Riccardo Gasbarrone; Giuseppe Bonifazi (2026). A dataset of Near InfraRed (NIR) spectra collected in transflectance mode on acqueos fetigation solutions from reclaimed wastewater. Version 1. https://doi.org/10.17632/7r7ydtgw4v.1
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
- **Content hash:** `49b5d51ce524c35038802344f25c7b81f10bc7e22de4a49d22b7c9c539734eb8`
- **Processing hash:** `13606ce428f3d99fe20addefb23c34f027e6ff79f87012f1579a42e5c4fa3c0c` | **metadata hash:** `14041ce15826b58501460d76caa91cb8f77fe28df4c11d535e50e871f84b20d6`
