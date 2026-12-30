# Datasheet — ProbeField D3.2 preprocessed field spectra

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** European soil field profiles at three processing stages.
- **Keywords:** Soil science, VSWIR
- **Contributor:** Castaldi, Fabio

## Composition

- **Alignment:** sample level; 214 sample(s), 1749 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–6 (mean 2.47).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | epo_asd | Fieldspec | VSWIR | 405–2445 nm | 38 | 2041 |
| X10 | iss_asd | Fieldspec | VSWIR | 405–2445 nm | 38 | 2041 |
| X11 | iss_asd3 | Fieldspec 3 | VSWIR | 405–2445 nm | 126 | 2041 |
| X12 | iss_field_spec | Field Spec | VSWIR | 405–2445 nm | 36 | 2041 |
| X13 | iss_pro_fr | FieldSpec Pro FR | VSWIR | 405–2445 nm | 71 | 2041 |
| X14 | iss_labspec | LabSpec | VSWIR | 405–2445 nm | 55 | 2041 |
| X15 | iss_trek | Quality spec trek | VSWIR | 405–2445 nm | 71 | 2041 |
| X16 | iss_psr | PSR 3500 | VSWIR | 405–2445 nm | 69 | 2041 |
| X17 | iss_rs5400_um | RS5400 | VSWIR | 405–2445 nm | 69 | 2041 |
| X18 | iss_rs5400_cnr | RS5400 | VSWIR | 405–2445 nm | 48 | 2041 |
| X19 | dt_asd | Fieldspec | VSWIR | 405–2445 nm | 38 | 2041 |
| X2 | epo_asd3 | Fieldspec 3 | VSWIR | 405–2445 nm | 126 | 2041 |
| X20 | dt_asd3 | Fieldspec 3 | VSWIR | 405–2445 nm | 126 | 2041 |
| X21 | dt_field_spec | Field Spec | VSWIR | 405–2445 nm | 36 | 2041 |
| X22 | dt_pro_fr | FieldSpec Pro FR | VSWIR | 405–2445 nm | 71 | 2041 |
| X23 | dt_labspec | LabSpec | VSWIR | 405–2445 nm | 55 | 2041 |
| X24 | dt_trek | Quality spec trek | VSWIR | 405–2445 nm | 71 | 2041 |
| X25 | dt_psr | PSR 3500 | VSWIR | 405–2445 nm | 69 | 2041 |
| X26 | dt_rs5400_um | RS5400 | VSWIR | 405–2445 nm | 69 | 2041 |
| X27 | dt_rs5400_cnr | RS5400 | VSWIR | 405–2445 nm | 48 | 2041 |
| X3 | epo_field_spec | Field Spec | VSWIR | 405–2445 nm | 36 | 2041 |
| X4 | epo_pro_fr | FieldSpec Pro FR | VSWIR | 405–2445 nm | 71 | 2041 |
| X5 | epo_labspec | LabSpec | VSWIR | 405–2445 nm | 55 | 2041 |
| X6 | epo_trek | Quality spec trek | VSWIR | 405–2445 nm | 71 | 2041 |
| X7 | epo_psr | PSR 3500 | VSWIR | 405–2445 nm | 69 | 2041 |
| X8 | epo_rs5400_um | RS5400 | VSWIR | 405–2445 nm | 69 | 2041 |
| X9 | epo_rs5400_cnr | RS5400 | VSWIR | 405–2445 nm | 48 | 2041 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Partner | metadata | categorical | *Not specified.* | n=1749, missing=0, classes=9, top SLU (×426) |
| Country | metadata | categorical | *Not specified.* | n=1749, missing=0, classes=8, top Sweden (×426) |
| ID | metadata | categorical | *Not specified.* | n=1749, missing=0, classes=214, top fagna14B (×36) |
| Pretreatment | metadata | categorical | *Not specified.* | n=1749, missing=378, classes=9, top FL (×327) |
| Scantype | metadata | categorical | *Not specified.* | n=1749, missing=0, classes=1, top Field (×1749) |
| Land_use | metadata | categorical | *Not specified.* | n=1749, missing=378, classes=7, top CroplandÂ (×534) |
| Soil_surface | metadata | categorical | *Not specified.* | n=1749, missing=585, classes=18, top Maize senescence (×258) |
| tillage | metadata | categorical | *Not specified.* | n=1749, missing=1641, classes=3, top minimum tillage (×36) |
| Weather | metadata | categorical | *Not specified.* | n=1749, missing=675, classes=5, top Sunny (×483) |
| Instrument | metadata | categorical | *Not specified.* | n=1749, missing=0, classes=9, top ASD Fieldspec 3 (×378) |
| TOC | target | numeric | % | n=1749, missing=798, range 0.57–3.193, mean 1.504 ± 0.6918 |
| TOC_method | metadata | categorical | *Not specified.* | n=1749, missing=633, classes=2, top DC (×648) |
| Nitrogen | target | numeric | % | n=1749, missing=1407, range 0.0692–0.3456, mean 0.1541 ± 0.05745 |
| Soil_temperature_20cm | metadata | numeric | *Not specified.* | n=1749, missing=1179, range 8–26, mean 16.54 ± 4.075 |
| Soil_moisture_20cm | metadata | numeric | *Not specified.* | n=1749, missing=1068, range 8–26, mean 14.6 ± 3.87 |
| SOM_soilmap | metadata | numeric | *Not specified.* | n=1749, missing=1323, range 1.4–9.3, mean 3.737 ± 2.248 |
| Clay_soil_map | metadata | numeric | *Not specified.* | n=1749, missing=1323, range 13–49, mean 26.86 ± 12.23 |
| Sand | target | numeric | % | n=1749, missing=1551, range 10.04–56.13, mean 38.17 ± 10.73 |
| Silt | target | numeric | % | n=1749, missing=1551, range 32.52–53.67, mean 40.17 ± 5.771 |
| Clay | target | numeric | % | n=1749, missing=1551, range 11.35–55.46, mean 21.66 ± 8.495 |
| Moisture | target | numeric | % | n=1749, missing=1641, range 9.73–12.42, mean 11.19 ± 0.8104 |
| source_row | metadata | numeric | *Not specified.* | n=1749, missing=0, range 2–584, mean 293 ± 168.3 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** European soil field profiles at three processing stages.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- D3.2_20240117_ProbeField_Pre-processed_Spectra_V1 — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13753159/files/D3.2_20240117_ProbeField_Preprosessed_Spectra_DT_EPO_V1.csv?download=1`
- D3.2_20240117_ProbeField_Pre-processed_Spectra_V1 — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13753159/files/D3.2_20240117_ProbeField_Preprosessed_Spectra_DT_ISS_V1.csv?download=1`
- D3.2_20240117_ProbeField_Pre-processed_Spectra_V1 — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13753159/files/D3.2_20240117_ProbeField_Preprosessed_Spectra_DT_raw_V1.csv?download=1`
- D3.2_20240117_ProbeField_Pre-processed_Spectra_V1 — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13753159/files/D3.2_20240117_ProbeField_Preprosessed_Spectra_metadata_V1.xlsx?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Even the DT raw export is processed. Keep all representations and treatments of each point together.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 15 fields, Y: 6 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Castaldi, Fabio (2024). D3.2_20240117_ProbeField_Pre-processed_Spectra_V1. Version v1. https://doi.org/10.5281/zenodo.13753159
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.atech.2025.101353](https://doi.org/10.1016/j.atech.2025.101353)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `0bb7d593c65c182936b63551be5afc0abccffe837a4919f5e82104446e486c3b`
- **Processing hash:** `975ed6711a9a2e0ca3537b42cafa1d54bacfe9eda48a1f82b823ba8e50c4aa0b` | **metadata hash:** `e01b33eac862a1a592acf6e05d13eebf452518a5090d8da715819e129a41f7bf`
