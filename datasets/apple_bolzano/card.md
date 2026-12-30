# Datasheet — Bolzano apple chamber experiment

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Agriculture
- **Description:** Leaf reflectance, logged leaf temperature and date-matched midday stem pressure.
- **Keywords:** Agriculture, VSWIR
- **Contributor:** Cameron Cullinan; Nicola Giuliani; Katrin Janik; massimo tagliavini

## Composition

- **Alignment:** sample level; 12 sample(s), 1200 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 100–100 (mean 100).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | leaf | SR-3500 | VSWIR | 350–2500 nm | 1200 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Date | metadata | categorical | *Not specified.* | n=1200, missing=0, classes=5, top 2023-07-19 (×240) |
| scan | metadata | numeric | *Not specified.* | n=1200, missing=0, range 1–314, mean 144.4 ± 84.56 |
| sed_time | metadata | categorical | *Not specified.* | n=1200, missing=0, classes=1200, top 10:51:41.73 (×1) |
| file | metadata | categorical | *Not specified.* | n=1200, missing=0, classes=314, top SR-3500_SN22C80Y4_00010.sed (×5) |
| foreoptic | metadata | categorical | *Not specified.* | n=1200, missing=0, classes=2, top Probe (Contact) {DN}, Probe (Contact) {DN} (×720) |
| instrument | metadata | categorical | *Not specified.* | n=1200, missing=0, classes=1, top SR-3500_SN22C80Y4 [3] (×1200) |
| integration | metadata | categorical | *Not specified.* | n=1200, missing=0, classes=6, top 10,32,30,20,50,30 (×760) |
| averages | metadata | categorical | *Not specified.* | n=1200, missing=0, classes=1, top 10,10 (×1200) |
| Time | metadata | categorical | *Not specified.* | n=1200, missing=0, classes=252, top 16:00:00 (×18) |
| Chamber | metadata | numeric | *Not specified.* | n=1200, missing=0, range 1–4, mean 2.5 ± 1.119 |
| TreeID | metadata | numeric | *Not specified.* | n=1200, missing=0, range 2–17, mean 9.083 ± 4.993 |
| Treatment | metadata | categorical | *Not specified.* | n=1200, missing=0, classes=4, top SS (×300) |
| LeafID | metadata | numeric | *Not specified.* | n=1200, missing=0, range 1–10, mean 5.499 ± 2.873 |
| Temp | target | numeric | °C | n=1200, missing=0, range 17.1–40.3, mean 26.05 ± 4.413 |
| Error | metadata | categorical | *Not specified.* | n=1200, missing=0, classes=1, top False (×1200) |
| sampling | metadata | numeric | *Not specified.* | n=1200, missing=480, range 2–15, mean 7 ± 5.719 |
| hour | metadata | numeric | *Not specified.* | n=1200, missing=480, range 14–15, mean 14.39 ± 0.4878 |
| minute | metadata | numeric | *Not specified.* | n=1200, missing=480, range 0–58, mean 29.31 ± 15.74 |
| hour_shifted | metadata | numeric | *Not specified.* | n=1200, missing=480, range 12–15, mean 13.67 ± 0.8504 |
| minute_shifted | metadata | numeric | *Not specified.* | n=1200, missing=480, range 0–56, mean 27.64 ± 16.52 |
| timing | metadata | categorical | *Not specified.* | n=1200, missing=480, classes=1, top midday (×720) |
| pressure | target | numeric | *Not specified.* | n=1200, missing=480, range 6.6–19.6, mean 12.49 ± 3.664 |
| offset_minutes | metadata | numeric | *Not specified.* | n=1200, missing=480, range -326–110.5, mean -78.28 ± 137.4 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Leaf reflectance, logged leaf temperature and date-matched midday stem pressure.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset accompanying "Optical Reflectance and Thermal Radiation Responses to Combined Drought and Heat Stress in Apple" — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/jw3jc4x4mv/files/2b9ec0ba-2718-44a4-bcec-9ea5d79cf9d6/file_downloaded`
- Dataset accompanying "Optical Reflectance and Thermal Radiation Responses to Combined Drought and Heat Stress in Apple" — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-api/zip/jw3jc4x4mv/download/1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Pressure is repeated by tree and date. Acquisition and pressure times differ. Keep tree groups and optics.
- **Curated views:** M: 16 fields, Y: 2 fields, passport: 6 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Cameron Cullinan; Nicola Giuliani; Katrin Janik; massimo tagliavini (2026). Dataset accompanying "Optical Reflectance and Thermal Radiation Responses to Combined Drought and Heat Stress in Apple". Version 1. https://doi.org/10.17632/jw3jc4x4mv.1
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
- **Content hash:** `71ee78604f88e69d16e636401781a6e93a858c387f0f0b6bcf83266ff1d9401a`
- **Processing hash:** `cfb973898c18ba2df07d3fcbe3a422fb66f653774c8e66423f171b8c6e01f0a5` | **metadata hash:** `c63825a5edeb6436c929feff3148fa831b9995a2918118bed1d68a68bfc9259e`
