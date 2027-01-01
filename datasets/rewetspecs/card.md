# Datasheet — Vegetation survey data and field spectral libraries from fen peatlands in north-east Germany (2023-2024)

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plants and forests
- **Description:** NIR · Plants and forests. 5 spectral block(s) in the reviewed conversion of S0343. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0343, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 407 sample(s), 587 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–5 (mean 1.205).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | hyplant | HyPlant | hyperspectral | 373.1–2475 nm | 80 | 63 |
| X2 | asd | *Not specified.* | VSWIR | 350–2500 nm | 80 | 2151 |
| X3 | plot | FieldSpec 4 | VSWIR | 350–2500 nm | 41 | 2151 |
| X4 | species | FieldSpec 4 | VSWIR | 350–2500 nm | 286 | 2151 |
| X5 | enmap | EnMAP | hyperspectral | 424–2438 nm | 100 | 195 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| fid | metadata | numeric | *Not specified.* | n=587, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| Date | metadata | categorical | *Not specified.* | n=587, missing=0, classes=26, — |
| measurement_id | metadata | categorical | *Not specified.* | n=587, missing=427, classes=80, — |
| species | metadata | categorical | *Not specified.* | n=587, missing=0, classes=41, — |
| plant_part | metadata | categorical | *Not specified.* | n=587, missing=100, classes=8, — |
| measurement_type | metadata | categorical | *Not specified.* | n=587, missing=180, classes=3, — |
| share_NPV | metadata | numeric | *Not specified.* | n=587, missing=404, range —, mean *Not specified.* ± *Not specified.* |
| location | metadata | categorical | *Not specified.* | n=587, missing=0, classes=6, — |
| comment | metadata | categorical | *Not specified.* | n=587, missing=508, classes=50, — |
| relevance | metadata | categorical | *Not specified.* | n=587, missing=507, classes=2, — |
| asd_start | metadata | categorical | *Not specified.* | n=587, missing=507, classes=80, — |
| asd_duration_sec | metadata | numeric | *Not specified.* | n=587, missing=507, range —, mean *Not specified.* ± *Not specified.* |
| asd_count | metadata | numeric | *Not specified.* | n=587, missing=507, range —, mean *Not specified.* ± *Not specified.* |
| sensor | metadata | categorical | *Not specified.* | n=587, missing=327, classes=3, — |
| id | metadata | categorical | *Not specified.* | n=587, missing=0, classes=487, — |
| geometry_hex | metadata | categorical | *Not specified.* | n=587, missing=0, classes=129, — |
| asd_n | metadata | numeric | *Not specified.* | n=587, missing=260, range —, mean *Not specified.* ± *Not specified.* |
| asd_min_start | metadata | categorical | *Not specified.* | n=587, missing=260, classes=324, — |
| asd_max_start | metadata | categorical | *Not specified.* | n=587, missing=260, classes=323, — |
| asd_duration | metadata | numeric | *Not specified.* | n=587, missing=260, range —, mean *Not specified.* ± *Not specified.* |
| survey_cover_pct | metadata | categorical | *Not specified.* | n=587, missing=546, classes=40, — |
| pixel | metadata | numeric | *Not specified.* | n=587, missing=487, range —, mean *Not specified.* ± *Not specified.* |
| npv_cover_class | target | categorical | *Not specified.* | n=587, missing=404, classes=5, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Vegetation survey data and field spectral libraries from fen peatlands in north-east Germany (2023-2024) — kind `url`, access `open`, license *Not specified.*: `https://zenodo.org/records/20932472`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Additional reference data require separate access. They may be absent from the source download.
- **Curated views:** *Not specified.*. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** *Not specified.*
- **Access policy:** Consult the original provider for its terms. The local conversion is restricted.

### Related publications

- *No related publication.*

## Distribution

- **License:** LicenseRef-LocalOnly
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** No redistribution grant for the assembled material.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `*Not specified.*`
- **Processing hash:** `91231bc6f0bc9a4b0b2b2595dac435d4d61c5a33c0e82d32c468130944e6e41d` | **metadata hash:** `196598612d3c5e2fa2afc55dff63b0ce5ddd0e405abf6076822120f055815dbf`
