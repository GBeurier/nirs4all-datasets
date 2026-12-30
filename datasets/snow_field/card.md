# Datasheet — Snow and snow-free field targets

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** Mean reflectance in 2010 and 2011 with field records and original atmospheric bands.
- **Keywords:** Soil science, VSWIR
- **Contributor:** Heinilä, Kirsikka; Böttcher, Kristin; Mattila, Olli-Pekka

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 87 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | snow | Field Spec Pro JR | VSWIR | 350–2500 nm | 82 | 2151 |
| X2 | bare | Field Spec Pro JR | VSWIR | 350–2500 nm | 5 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Lat | metadata | numeric | *Not specified.* | n=87, missing=0, range 60.31–67.4, mean 65.82 ± 2.931 |
| Lon | metadata | numeric | *Not specified.* | n=87, missing=0, range 24.53–26.83, mean 26.23 ± 0.9083 |
| Date | metadata | numeric | *Not specified.* | n=87, missing=0, range 2.01e+07–2.011e+07, mean 2.01e+07 ± 3524 |
| Hours | metadata | numeric | *Not specified.* | n=87, missing=0, range 10–17, mean 13.15 ± 1.695 |
| Minutes | metadata | numeric | *Not specified.* | n=87, missing=0, range 2–59, mean 27.26 ± 16.97 |
| TargetType | metadata | numeric | *Not specified.* | n=87, missing=0, range 1–7, mean 1.448 ± 1.076 |
| cloudiness | target | numeric | octas | n=87, missing=0, range 0–7, mean 1.632 ± 1.792 |
| SnowDepth | target | numeric | cm | n=87, missing=4, range 0–87, mean 46.73 ± 29.37 |
| SnowTemp5cm | target | numeric | °C | n=87, missing=1, range -15–0.7, mean -5.402 ± 4.855 |
| SnowTempHalf | target | numeric | °C | n=87, missing=63, range -16–0, mean -3.333 ± 6.638 |
| SoilTemp | metadata | numeric | *Not specified.* | n=87, missing=68, range 0–0, mean 0 ± 0 |
| AirTemp | target | numeric | °C | n=87, missing=0, range -13–11.7, mean -0.9184 ± 6.809 |
| GrainSize | target | numeric | mm | n=87, missing=5, range 0.125–3, mean 1.119 ± 0.9467 |
| GrainType | metadata | numeric | *Not specified.* | n=87, missing=1, range 1–4, mean 2.163 ± 0.8382 |
| SnowWater | metadata | numeric | *Not specified.* | n=87, missing=1, range 1–4, mean 1.919 ± 1.294 |
| SnowPatch | target | numeric | % | n=87, missing=0, range 0–70, mean 12.41 ± 20.4 |
| Impurities | metadata | numeric | *Not specified.* | n=87, missing=1, range 1–2, mean 1.349 ± 0.4794 |
| LandCover | metadata | numeric | *Not specified.* | n=87, missing=0, range 2–9, mean 6.023 ± 2.556 |
| surface | target | categorical | *Not specified.* | n=87, missing=0, classes=6, top snow (×71) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Mean reflectance in 2010 and 2011 with field records and original atmospheric bands.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Spectrometer measurements of snow and bare ground targets and simultaneous measurements of snow conditions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/2653629/files/reflectance_spectra_field_2010_2011.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Each record averages thirty scans. Nearby targets and same-site readings need not be independent.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 11 fields, Y: 7 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Heinilä, Kirsikka; Böttcher, Kristin; Mattila, Olli-Pekka (2019). Spectrometer measurements of snow and bare ground targets and simultaneous measurements of snow conditions. Version 1.0.0. https://doi.org/10.5281/zenodo.2653629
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
- **Content hash:** `38ef3302c3a357fc7fe291f472eb6d9a6e7ca1281ce484dafcb434d2cc106f99`
- **Processing hash:** `fc41e10e56662ebad2de5dc4ea93d3e535612edfa010538e6b3515369df10307` | **metadata hash:** `9e2278f05b6018ac430062fe74635ad73279b2df0843d4aad4ec072a30058a20`
