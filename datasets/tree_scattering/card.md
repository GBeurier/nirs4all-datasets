# Datasheet — European tree scattering and tissue optics

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plant ecology & vegetation
- **Description:** Directional tree spectra with leaf, needle and bark measurements.
- **Keywords:** Plant ecology & vegetation, VSWIR
- **Contributor:** Aarne Hovi; Petri R. Forsström; Giulia Ghielmetti; Michael E. Schaepman; Miina Rautiainen

## Composition

- **Alignment:** sample level; 19 sample(s), 2171 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 5–54 (mean 29.74).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | raw | FieldSpec 3 | VSWIR | 350–2500 nm | 972 | 2151 |
| X2 | filtered | FieldSpec 3 | VSWIR | 350–2500 nm | 972 | 2151 |
| X3 | reflectance | FieldSpec 3 | VSWIR | 350–2500 nm | 119 | 2151 |
| X4 | transmittance | FieldSpec 3 | VSWIR | 350–2500 nm | 108 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| tree_ID | metadata | categorical | *Not specified.* | n=2171, missing=0, classes=19, top Pine3 (×123) |
| azimuth | metadata | numeric | *Not specified.* | n=2171, missing=227, range 0–165, mean 81.67 ± 52.19 |
| zenith | metadata | numeric | *Not specified.* | n=2171, missing=227, range -76.2–76.2, mean -2.311 ± 48.97 |
| species | target | categorical | *Not specified.* | n=2171, missing=0, classes=3, top oak (×725) |
| bark_measured | metadata | numeric | *Not specified.* | n=2171, missing=0, range 0–1, mean 0.1156 ± 0.3198 |
| other_measured | metadata | numeric | *Not specified.* | n=2171, missing=0, range 0–1, mean 0.9977 ± 0.04795 |
| date | metadata | categorical | *Not specified.* | n=2171, missing=0, classes=16, top 04-Sep-2018 (×240) |
| canvas_height | metadata | numeric | *Not specified.* | n=2171, missing=5, range 60–73.8, mean 68.42 ± 5.584 |
| tree_height | target | numeric | *Not specified.* | n=2171, missing=0, range 38–72, mean 53.22 ± 10.62 |
| FM | metadata | numeric | *Not specified.* | n=2171, missing=5, range 4.455–116.6, mean 46.59 ± 31.05 |
| PA_to_FM | metadata | numeric | *Not specified.* | n=2171, missing=5, range 1.548–9.485, mean 3.595 ± 2.159 |
| TA_to_PA | metadata | numeric | *Not specified.* | n=2171, missing=5, range 2–3.074, mean 2.551 ± 0.407 |
| TA_foliage | metadata | numeric | *Not specified.* | n=2171, missing=5, range 0.08451–0.5912, mean 0.3061 ± 0.143 |
| TA_wood | metadata | numeric | *Not specified.* | n=2171, missing=5, range 0.003835–0.08935, mean 0.03693 ± 0.02785 |
| TA_all | metadata | numeric | *Not specified.* | n=2171, missing=5, range 0.08835–0.6361, mean 0.343 ± 0.1613 |
| sph_avg_S_tree_all | metadata | numeric | *Not specified.* | n=2171, missing=5, range 0.0177–0.08586, mean 0.04665 ± 0.01814 |
| sph_avg_S_tree_wood | metadata | numeric | *Not specified.* | n=2171, missing=5, range 0.0009588–0.02234, mean 0.009233 ± 0.006962 |
| STAR_foliage | target | numeric | *Not specified.* | n=2171, missing=5, range 0.1142–0.2094, mean 0.1623 ± 0.03122 |
| STAR_all | target | numeric | *Not specified.* | n=2171, missing=5, range 0.09922–0.2003, mean 0.1465 ± 0.03251 |
| element | metadata | categorical | *Not specified.* | n=2171, missing=1944, classes=2, top foliage (×216) |
| sample_nr | metadata | numeric | *Not specified.* | n=2171, missing=1944, range 1–5, mean 2.022 ± 0.849 |
| side | metadata | categorical | *Not specified.* | n=2171, missing=1944, classes=2, top A (×119) |
| quantity | metadata | categorical | *Not specified.* | n=2171, missing=1944, classes=2, top R (×119) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Directional tree spectra with leaf, needle and bark measurements.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Spectral libraries of trees, leaves, needles and bark of three common European tree species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/7myhzwz6w9/files/309a7b5b-80fc-41a1-b9e4-0f35127c2cdf/file_downloaded`
- Spectral libraries of trees, leaves, needles and bark of three common European tree species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/7myhzwz6w9/files/3c76f74b-2ca4-4320-bfde-bbe8f1e2f8a3/file_downloaded`
- Spectral libraries of trees, leaves, needles and bark of three common European tree species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/7myhzwz6w9/files/669b2603-d281-4fde-b955-d737a7d949fa/file_downloaded`
- Spectral libraries of trees, leaves, needles and bark of three common European tree species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/7myhzwz6w9/files/74a8a635-0fb7-40dd-92f9-8f1851ffe734/file_downloaded`
- Spectral libraries of trees, leaves, needles and bark of three common European tree species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/7myhzwz6w9/files/9b97de6d-00fc-45f2-8884-d72413ccaf7a/file_downloaded`
- Spectral libraries of trees, leaves, needles and bark of three common European tree species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/7myhzwz6w9/files/ee7f5eb5-3d99-4df8-b14a-307e5b9f116b/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Keep all angles, tissues and derived views of one tree together.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 19 fields, Y: 4 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Aarne Hovi; Petri R. Forsström; Giulia Ghielmetti; Michael E. Schaepman; Miina Rautiainen (2021). Spectral libraries of trees, leaves, needles and bark of three common European tree species. Version 1. https://doi.org/10.17632/7myhzwz6w9.1
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.dib.2021.106820](https://doi.org/10.1016/j.dib.2021.106820)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `6999698d0cc6a331314369b7169e9cf7066d3d4aff10052b0dc50689decdda14`
- **Processing hash:** `b8b851e5d9afd9d96de99300a86f2ede80358c55796ffc57886b517470086a0d` | **metadata hash:** `cc4603e4755fefbccbdd364ec3e3ef5014341d912aa025a83957c8429575dbe3`
