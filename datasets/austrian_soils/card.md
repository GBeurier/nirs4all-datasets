# Datasheet — Austrian NIR Soil Spectral Library v4

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** Legacy soils with elemental assays and two standards.
- **Keywords:** Soil science, NIR
- **Contributor:** Fohrafellner, Julia; Lippl, Maximilian; Bajraktarevic, Armin; Baumgarten, Andreas; Spiegel, Heide; Körner, Robert; Sandén, Taru

## Composition

- **Alignment:** sample level; 2131 sample(s), 2131 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | nir | SpectraStar XL | NIR | 680–2500 nm | 2131 | 1821 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Sample_number | metadata | numeric | *Not specified.* | n=2131, missing=0, range 1–2131, mean 1066 ± 615.3 |
| Sampling_year | metadata | categorical | *Not specified.* | n=2131, missing=2, classes=23, top 2021 (×827) |
| Experiment_number | metadata | categorical | *Not specified.* | n=2131, missing=2, classes=1168, top 1 (×64) |
| Sample_source | metadata | categorical | *Not specified.* | n=2131, missing=2, classes=4, top Private person (×1005) |
| Zip_code | metadata | categorical | *Not specified.* | n=2131, missing=2, classes=625, top 2276 (×108) |
| Municipality_code | metadata | categorical | *Not specified.* | n=2131, missing=2, classes=585, top 90001 (×327) |
| Environmental_zone | metadata | categorical | *Not specified.* | n=2131, missing=2, classes=5, top Pannonian (×1059) |
| Sampling_depth_from | metadata | categorical | *Not specified.* | n=2131, missing=2, classes=27, top 0.0 (×1808) |
| Sampling_depth_to | metadata | categorical | *Not specified.* | n=2131, missing=2, classes=29, top 25.0 (×1365) |
| Land_use_type | metadata | categorical | *Not specified.* | n=2131, missing=2, classes=10, top Arable land (×1485) |
| Soil_box | metadata | categorical | *Not specified.* | n=2131, missing=2, classes=2, top no (×1603) |
| SOC | target | numeric | % | n=2131, missing=19, range 0.02–44.82, mean 2.762 ± 3.202 |
| SOC_to_clay_ratio | metadata | numeric | *Not specified.* | n=2131, missing=1597, range 0.0008772–1.59, mean 0.1987 ± 0.2415 |
| TC | target | numeric | % | n=2131, missing=2039, range 1–39.08, mean 6.541 ± 6.231 |
| Labile_carbon | target | numeric | mg/kg | n=2131, missing=1564, range 47–1516, mean 600 ± 194.4 |
| CaCO3 | target | numeric | % | n=2131, missing=1804, range 0.01–81.9, mean 13.26 ± 12.57 |
| TN | target | numeric | % | n=2131, missing=1095, range 0.029–2.42, mean 0.2527 ± 0.2063 |
| Phosphorus | target | numeric | mg/kg | n=2131, missing=488, range 1–1624, mean 112.9 ± 136.7 |
| pH_CaCl2 | target | numeric | *Not specified.* | n=2131, missing=214, range 3.18–7.93, mean 6.917 ± 0.8477 |
| pH_Acetate | target | numeric | *Not specified.* | n=2131, missing=1827, range 5.59–7.42, mean 6.532 ± 0.3906 |
| CEC | target | numeric | cmolc/kg | n=2131, missing=1490, range 2.88–85.45, mean 20.91 ± 8.753 |
| Sand | target | numeric | % | n=2131, missing=1569, range 5.6–92.5, mean 36.25 ± 18.69 |
| Silt | target | numeric | % | n=2131, missing=1569, range 5–75.7, mean 45.71 ± 14.26 |
| Clay | target | numeric | % | n=2131, missing=1597, range 1.5–47.1, mean 18.01 ± 9.053 |
| Clay_in_suspension | target | numeric | % | n=2131, missing=1750, range 10–40, mean 21.42 ± 5.19 |
| record_type | metadata | categorical | *Not specified.* | n=2131, missing=0, classes=2, top soil (×2129) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Legacy soils with elemental assays and two standards.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset to: Austrian NIR Soil Spectral Library for Soil Health Assessments — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17941270/files/Austrian%20NIR%20Soil%20Spectral%20Library_V4.xlsx?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Separate the two standards before soil analyses. Preserve site and experiment groups.
- **Curated views:** M: 13 fields, Y: 13 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Fohrafellner, Julia; Lippl, Maximilian; Bajraktarevic, Armin; Baumgarten, Andreas; Spiegel, Heide; Körner, Robert; Sandén, Taru (2025). Dataset to: Austrian NIR Soil Spectral Library for Soil Health Assessments. Version v4. https://doi.org/10.5281/zenodo.17941270
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *No related publication.*

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `0b3de28b3ed94f1b83a0f9180a8902a0d8e78071beb9e42c38164285d22e4cc7`
- **Processing hash:** `1f2f7a2bd1f9a4816f7a41a736bdc6a83b9062f1ab8bbb8ed049e529b4f5caee` | **metadata hash:** `b5580355de6fa55189fee8818fd121e9c9e1028b4a5cc94ceeb6a8c7b1d08a14`
