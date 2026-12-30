# Datasheet — Peatland vegetation of Finland and Estonia

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plant ecology & vegetation
- **Description:** Hemispherical-conical raw and smoothed reflectance for georeferenced plots, water content and fractional cover.
- **Keywords:** Plant ecology & vegetation, VSWIR
- **Contributor:** Sini-Selina Salko; Aarne Hovi; Iuliia Burdun; Jussi Juola; Miina Rautiainen

## Composition

- **Alignment:** sample level; 446 sample(s), 892 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | smoothed | FieldSpec 4 Standard-Res | VSWIR | 350–2500 nm | 446 | 2151 |
| X2 | raw | FieldSpec 4 Standard-Res | VSWIR | 350–2500 nm | 446 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Plot_ID | metadata | categorical | *Not specified.* | n=446, missing=0, classes=446, top Halssiaapa_10a (×1) |
| Country | metadata | categorical | *Not specified.* | n=446, missing=0, classes=2, top Finland (×323) |
| Site | metadata | categorical | *Not specified.* | n=446, missing=0, classes=13, top Kurjenrahka (×54) |
| Date | metadata | categorical | *Not specified.* | n=446, missing=0, classes=32, top 06/07/2023 (×33) |
| Coordinate_y | metadata | categorical | *Not specified.* | n=446, missing=0, classes=145, top 67.36758 (×6) |
| Coordinate_x | metadata | numeric | *Not specified.* | n=446, missing=0, range 21.05–30.69, mean 25.14 ± 2.481 |
| Finnish_peatland_type | metadata | categorical | *Not specified.* | n=446, missing=0, classes=38, top Rame (×66) |
| BA_Pine_living | metadata | numeric | *Not specified.* | n=446, missing=0, range 0–29, mean 2.15 ± 4.472 |
| BA_Pine_dead | metadata | numeric | *Not specified.* | n=446, missing=0, range 0–2, mean 0.09417 ± 0.3734 |
| BA_Spruce_living | metadata | numeric | *Not specified.* | n=446, missing=0, range 0–10, mean 0.2803 ± 1.195 |
| BA_Spruce_dead | metadata | numeric | *Not specified.* | n=446, missing=0, range 0–1, mean 0.01345 ± 0.1153 |
| BA_Deciduous_living | metadata | numeric | *Not specified.* | n=446, missing=0, range 0–18, mean 0.8744 ± 3.048 |
| BA_Deciduous_dead | metadata | numeric | *Not specified.* | n=446, missing=0, range 0–2, mean 0.02018 ± 0.1825 |
| Moisture_point_1 | target | numeric | % | n=446, missing=10, range 0–100, mean 41.79 ± 34.81 |
| Moisture_point_2 | target | numeric | % | n=446, missing=4, range 0–100, mean 40.71 ± 33.64 |
| Moisture_point_3 | target | numeric | % | n=446, missing=8, range 0–100, mean 43 ± 35.49 |
| Moisture_point_4 | target | numeric | % | n=446, missing=5, range 0–100, mean 43.03 ± 34.52 |
| Moisture_point_5 | target | numeric | % | n=446, missing=5, range 0–100, mean 42.31 ± 34.63 |
| PFT_bare_peat | target | numeric | % | n=446, missing=0, range 0–61, mean 1.076 ± 5.936 |
| PFT_brown_mosses | target | numeric | % | n=446, missing=0, range 0–61, mean 0.9798 ± 5.109 |
| PFT_graminoids | target | numeric | % | n=446, missing=0, range 0–88, mean 10.41 ± 15.91 |
| PFT_herbaceous | target | numeric | % | n=446, missing=0, range 0–88, mean 9.464 ± 17.65 |
| PFT_lichen | target | numeric | % | n=446, missing=0, range 0–40, mean 0.6592 ± 3.598 |
| PFT_litter | target | numeric | % | n=446, missing=0, range 0–85, mean 27.48 ± 17.07 |
| PFT_other_mosses | target | numeric | % | n=446, missing=0, range 0–75, mean 1.224 ± 7.322 |
| PFT_sphagnum_mosses | target | numeric | % | n=446, missing=0, range 0–89, mean 21.52 ± 22.43 |
| PFT_woody_stemmed | target | numeric | % | n=446, missing=0, range 0–87, mean 16.98 ± 19.29 |
| PFT_water | target | numeric | % | n=446, missing=0, range 0–9, mean 0.1188 ± 0.6978 |
| PFT_unidentified | target | numeric | % | n=446, missing=0, range 0–37, mean 10.09 ± 6.695 |
| SWIR_class | metadata | numeric | *Not specified.* | n=446, missing=0, range 0–2, mean 0.2848 ± 0.6617 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Hemispherical-conical raw and smoothed reflectance for georeferenced plots, water content and fractional cover.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Geographically extensive spectral library of peatland vegetation from 13 hemiboreal, boreal, sub-Arctic and Arctic peatland sites — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3866tj3w8v/files/188c19ac-3502-4cbe-b283-2596f7bf716b/file_downloaded`
- Geographically extensive spectral library of peatland vegetation from 13 hemiboreal, boreal, sub-Arctic and Arctic peatland sites — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3866tj3w8v/files/ec56107e-dc0a-4222-a578-14b25784649c/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Paired plots in sets of three. SWIR flags and native NA regions must remain attached to both views.
- **Curated views:** M: 13 fields, Y: 16 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Sini-Selina Salko; Aarne Hovi; Iuliia Burdun; Jussi Juola; Miina Rautiainen (2025). Geographically extensive spectral library of peatland vegetation from 13 hemiboreal, boreal, sub-Arctic and Arctic peatland sites. Version 2. https://doi.org/10.17632/3866tj3w8v.2
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.ecoinf.2024.102772](https://doi.org/10.1016/j.ecoinf.2024.102772)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `8a838574002f4c05e5926b94e8c302f607882b54f0f019f28f201bfcc23a3384`
- **Processing hash:** `67ce7d85cdbc08e1d4fb6bc44f01f2cb6a5d03e2d99a63d98282ebd4a7e50d20` | **metadata hash:** `f1e2393d2f629194c24f14cd2754e8d06c585511d93ab613195bfda1e609020f`
