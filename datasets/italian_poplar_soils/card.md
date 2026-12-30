# Datasheet — Northern Italian poplar plantation horizons

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** Vis-NIR reflectance and depth-specific properties of air-dried soil from Italian poplar plantations.
- **Keywords:** Soil science, VSWIR
- **Contributor:** Rizza, Daniele; Rocci, Alessandro; Chiarabaglio, Pier Mario; Barbetti, Roberto

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 300 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | soil_library | LabSpec Pro LSP 350-2500P | VSWIR | 350–2500 nm | 300 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| site | metadata | categorical | *Not specified.* | n=300, missing=9, classes=133, top E_191_3 (×5) |
| horizon | metadata | numeric | *Not specified.* | n=300, missing=9, range 1–5, mean 2.127 ± 0.895 |
| depth_cm | metadata | numeric | *Not specified.* | n=300, missing=9, range 10–200, mean 131.7 ± 59.22 |
| LAYER | metadata | numeric | *Not specified.* | n=300, missing=9, range 1–5, mean 2.955 ± 0.8518 |
| MAX_DEPTH | metadata | numeric | *Not specified.* | n=300, missing=9, range 30–200, mean 177.5 ± 37.5 |
| WT_TEMP | metadata | categorical | *Not specified.* | n=300, missing=9, classes=23, top n.d. (×74) |
| WT_PERM | metadata | categorical | *Not specified.* | n=300, missing=13, classes=17, top n.d. (×203) |
| sampling_date | metadata | categorical | *Not specified.* | n=300, missing=9, classes=52, top 28.5.96 (×41) |
| irrigation | metadata | categorical | *Not specified.* | n=300, missing=9, classes=2, top TRUE (×229) |
| longitude | metadata | numeric | *Not specified.* | n=300, missing=9, range 7.538–13.24, mean 9.852 ± 1.342 |
| latitude | metadata | numeric | *Not specified.* | n=300, missing=9, range 44.62–45.85, mean 45.08 ± 0.2063 |
| CLAY | target | numeric | g/kg | n=300, missing=9, range 0–724, mean 201.2 ± 149.6 |
| SILT_F | target | numeric | g/kg | n=300, missing=9, range 11–522, mean 233.9 ± 134.9 |
| SILT_C | target | numeric | g/kg | n=300, missing=9, range 12–547, mean 166.4 ± 97.72 |
| SAND_F | target | numeric | g/kg | n=300, missing=9, range 1–730, mean 204.7 ± 153.5 |
| SAND_C | target | numeric | g/kg | n=300, missing=13, range 0–897, mean 197.6 ± 246.5 |
| CaCO3 | target | numeric | g/kg | n=300, missing=225, range 1–269, mean 98.89 ± 80.61 |
| N_NH4 | target | numeric | mg/kg | n=300, missing=225, range 0.51–40.95, mean 3.986 ± 6.151 |
| N_NO3 | target | numeric | mg/kg | n=300, missing=225, range 0.93–90.69, mean 14.05 ± 16.69 |
| P_P2O5 | target | numeric | g/kg | n=300, missing=225, range 0.01–1076, mean 14.56 ± 124.2 |
| MAT_ORG | target | numeric | g/kg | n=300, missing=225, range 2.4–125.2, mean 19.77 ± 15.54 |
| C_SOIL | target | numeric | g/kg | n=300, missing=225, range 1.4–72.8, mean 11.5 ± 9.037 |
| pH | target | numeric | *Not specified.* | n=300, missing=225, range 5.1–8.9, mean 7.793 ± 0.9864 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Vis-NIR reflectance and depth-specific properties of air-dried soil from Italian poplar plantations.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Soil dataset from poplar cultivation sites in northern Italy plains — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8182624/files/Soil%20Dataset.xlsx?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Chemistry is top-horizon only. Three sand standards and six unmatched spectral codes retain empty references.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 11 fields, Y: 12 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Rizza, Daniele; Rocci, Alessandro; Chiarabaglio, Pier Mario; Barbetti, Roberto (2023). Soil dataset from poplar cultivation sites in northern Italy plains. Version v4. https://doi.org/10.5281/zenodo.8182624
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
- **Content hash:** `6c2aff20b400222ebd32f4f65962a4d1d0d48ab64dbd8b35c4e795180e52c272`
- **Processing hash:** `8b0f93b37c70c203b09f5d389b304363491e761ccec295a09393c96e7d025a4f` | **metadata hash:** `b08ae447ceea26cb29857d2b1d1a293a3c0fa3fe85c573d2e74afca84224a8ff`
