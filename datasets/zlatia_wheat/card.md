# Datasheet — Winter wheat field measurements in Zlatia

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Agriculture
- **Description:** Wheat canopy reflectance with field, biomass, nitrogen and soil measurements.
- **Keywords:** Agriculture, VSWIR
- **Contributor:** Dimitrov, Petar; Roumenina, Eugenia; Jelev, Georgi; Filchev, Lachezar; Gikov, Alexander; Kamenova, Ilina; Ilieva, Iliana; Ganeva, Dessislava; Kercheva, Milena; Banov, Martin; Krasteva, Veneta; Kolchakov, Viktor; Dimitrov, Emil; Miteva, Nevena

## Composition

- **Alignment:** sample level; 134 sample(s), 134 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | canopy | FieldSpec 4 HiRes | VSWIR | 350–2500 nm | 134 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Point_X_UTM34 | metadata | numeric | *Not specified.* | n=134, missing=0, range 7.425e+05–7.58e+05, mean 7.492e+05 ± 5329 |
| Point_Y_UTM34 | metadata | numeric | *Not specified.* | n=134, missing=0, range 4.807e+06–4.823e+06, mean 4.814e+06 ± 5912 |
| ESU_ID | metadata | categorical | *Not specified.* | n=134, missing=0, classes=134, top apr2017_1_1 (×1) |
| Campaign | metadata | categorical | *Not specified.* | n=134, missing=0, classes=5, top April_2018 (×30) |
| Measurement_date | metadata | categorical | *Not specified.* | n=134, missing=0, classes=18, top 2017-05-18 (×15) |
| LP80_date | metadata | categorical | *Not specified.* | n=134, missing=0, classes=19, top 2018-04-04 (×12) |
| LP80_DOY | metadata | numeric | *Not specified.* | n=134, missing=0, range 79–316, mean 134.8 ± 74.05 |
| LP80_ext_sen | metadata | categorical | *Not specified.* | n=134, missing=0, classes=2, top yes (×132) |
| LP80_conditions | metadata | categorical | *Not specified.* | n=134, missing=8, classes=4, top Sunny (×106) |
| LAI_mean | target | numeric | *Not specified.* | n=134, missing=0, range 0.04–7.88, mean 2.574 ± 1.878 |
| LAI_std | metadata | numeric | *Not specified.* | n=134, missing=0, range 0.01–1.32, mean 0.3523 ± 0.2744 |
| fIPAR_mean | target | numeric | *Not specified.* | n=134, missing=0, range 0.04–0.99, mean 0.6575 ± 0.2866 |
| fIPAR_std | metadata | numeric | *Not specified.* | n=134, missing=0, range 0–0.18, mean 0.04746 ± 0.03767 |
| fAPAR_mean | target | numeric | *Not specified.* | n=134, missing=0, range 0.12–0.95, mean 0.6557 ± 0.2516 |
| fAPAR_std | metadata | numeric | *Not specified.* | n=134, missing=0, range 0–0.16, mean 0.04276 ± 0.03236 |
| fCover_mean | target | numeric | *Not specified.* | n=134, missing=0, range 0.02–0.97, mean 0.5764 ± 0.2964 |
| fCover_std | metadata | numeric | *Not specified.* | n=134, missing=0, range 0–0.16, mean 0.04552 ± 0.03521 |
| CC_mean | target | numeric | µg/cm² | n=134, missing=0, range 32.47–54.41, mean 44.59 ± 4.152 |
| CC_std | metadata | numeric | *Not specified.* | n=134, missing=0, range 0.06–5.04, mean 1.782 ± 1.04 |
| Biological_yield | metadata | numeric | *Not specified.* | n=134, missing=134, range —, mean *Not specified.* ± *Not specified.* |
| AGB_N_date | metadata | categorical | *Not specified.* | n=134, missing=0, classes=19, top 2018-04-04 (×12) |
| AGBd_wheat | target | numeric | g/m² | n=134, missing=0, range 8–1232, mean 317.9 ± 329.4 |
| AGBd_weeds | target | numeric | g/m² | n=134, missing=3, range 0–140, mean 8.26 ± 18.59 |
| AGBf_wheat | target | numeric | g/m² | n=134, missing=0, range 53–4725, mean 1820 ± 1294 |
| AGBf_weeds | target | numeric | g/m² | n=134, missing=1, range 0–882, mean 55.31 ± 109.9 |
| N_concentration_wheat | target | numeric | % | n=134, missing=0, range 0.57–3.23, mean 1.504 ± 0.7098 |
| N_concentration_weeds | target | numeric | % | n=134, missing=9, range 0–2.76, mean 0.7499 ± 0.9 |
| N_uptake_wheat | target | numeric | g N/m² | n=134, missing=0, range 0.24–16.8, mean 3.599 ± 3.303 |
| N_uptake_weeds | target | numeric | g N/m² | n=134, missing=9, range 0–1.88, mean 0.1216 ± 0.2729 |
| phenology_date | metadata | categorical | *Not specified.* | n=134, missing=0, classes=19, top 2018-04-04 (×12) |
| Variety | target | categorical | *Not specified.* | n=134, missing=0, classes=2, top Anapurna (×68) |
| Development_stage | metadata | categorical | *Not specified.* | n=134, missing=0, classes=13, top Z31 to Z33 (×25) |
| Density | target | numeric | plants/m² | n=134, missing=0, range 155–828, mean 471.8 ± 127.1 |
| Height | target | numeric | cm | n=134, missing=0, range 6–105, mean 41.78 ± 29.9 |
| TAC | metadata | categorical | *Not specified.* | n=134, missing=0, classes=49, top 95 - 100 (×14) |
| Damages | metadata | numeric | *Not specified.* | n=134, missing=0, range 1–5, mean 4.425 ± 1.036 |
| Crop_weediness | metadata | numeric | *Not specified.* | n=134, missing=0, range 2–5, mean 4.313 ± 0.7987 |
| Weeds_type | metadata | categorical | *Not specified.* | n=134, missing=0, classes=30, top 0 (×66) |
| Weeds_development_stage | metadata | categorical | *Not specified.* | n=134, missing=1, classes=41, top 0 (×66) |
| Weeds_height | metadata | categorical | *Not specified.* | n=134, missing=1, classes=45, top 0 (×66) |
| Self_seeded_type | metadata | categorical | *Not specified.* | n=134, missing=0, classes=2, top 0 (×124) |
| Self_seeded_development_stage | metadata | categorical | *Not specified.* | n=134, missing=0, classes=7, top 0 (×124) |
| Self_seeded_height (cm) | metadata | categorical | *Not specified.* | n=134, missing=0, classes=8, top 0 (×124) |
| WRB2014 | metadata | categorical | *Not specified.* | n=134, missing=0, classes=4, top Epicalcic Chernozem Siltic (×54) |
| Soil_moisture_content_0_5 | target | numeric | % | n=134, missing=8, range 13.5–39.9, mean 23.52 ± 3.677 |
| Soil_moisture_content_0_30 | target | numeric | % | n=134, missing=97, range 16–30.4, mean 22.07 ± 3.134 |
| Soil_moisture_content_30_60 | target | numeric | % | n=134, missing=98, range 16.5–29.9, mean 22.52 ± 3.564 |
| Soil_moisture_content_60_100 | target | numeric | % | n=134, missing=107, range 15.2–31.1, mean 23.98 ± 3.935 |
| soil_date | metadata | categorical | *Not specified.* | n=134, missing=8, classes=19, top 2018-04-04 (×12) |
| unit_code | metadata | categorical | *Not specified.* | n=134, missing=0, classes=6, top 1 (×30) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Wheat canopy reflectance with field, biomass, nitrogen and soil measurements.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- In-situ and UAV dataset with crop and soil parameters obtained from winter wheat fields — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17475742/files/ESU_Biophysical_and_biochemical_crop_data.txt?download=1`
- In-situ and UAV dataset with crop and soil parameters obtained from winter wheat fields — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17475742/files/ESU_Field_spectral_data.txt?download=1`
- In-situ and UAV dataset with crop and soil parameters obtained from winter wheat fields — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17475742/files/ESU_Phenological_data.txt?download=1`
- In-situ and UAV dataset with crop and soil parameters obtained from winter wheat fields — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17475742/files/ESU_Soil_data.txt?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Match by plot and campaign. Acquisition and reference dates may differ by up to three days.
- **Curated views:** M: 29 fields, Y: 20 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Dimitrov, Petar; Roumenina, Eugenia; Jelev, Georgi; Filchev, Lachezar; Gikov, Alexander; Kamenova, Ilina; Ilieva, Iliana; Ganeva, Dessislava; Kercheva, Milena; Banov, Martin; Krasteva, Veneta; Kolchakov, Viktor; Dimitrov, Emil; Miteva, Nevena (2025). In-situ and UAV dataset with crop and soil parameters obtained from winter wheat fields. Version 1.0.0. https://doi.org/10.5281/zenodo.17475742 © Copyright (C) 2025 SRTI-BAS
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.3390/data11020035](https://doi.org/10.3390/data11020035)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `1394cbe1d1b6e9d2a12058e33e6a09c37fb6600c5522bf6981829dee5c593c70`
- **Processing hash:** `0ba65ba1b80068f26dc7036dd51a7602946dc919fe74ebcb8bf9bfc3f75266f3` | **metadata hash:** `2b326a7f19c05b412caca6bd42a07a92c55b6732c82c63de6fe83fa8c79acd3a`
