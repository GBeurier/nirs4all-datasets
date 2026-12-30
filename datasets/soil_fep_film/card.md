# Datasheet — Direct and FEP-covered soil scans

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** Handheld mid-infrared scans paired by soil depth code with laboratory results and two film controls.
- **Keywords:** Soil science, MIR
- **Contributor:** Erika Liguori

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 262 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | direct | *Not specified.* | MIR | 650.4–3999 cm-1 | 130 | 1798 |
| X2 | indirect | *Not specified.* | MIR | 650.4–3999 cm-1 | 130 | 1798 |
| X3 | film | *Not specified.* | MIR | 650.4–3999 cm-1 | 2 | 1798 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| DOC | target | numeric | *Not specified.* | n=28, missing=4, range 0.5939–12.47, mean 2.038 ± 2.531 |
| acidity | target | numeric | *Not specified.* | n=28, missing=2, range 0.07953–13.32, mean 2.094 ± 3.107 |
| Al | target | numeric | *Not specified.* | n=28, missing=2, range 0.1173–1.385, mean 0.6304 ± 0.3738 |
| Ca | target | numeric | *Not specified.* | n=28, missing=2, range 0.07231–16.89, mean 4.892 ± 6.643 |
| H | target | numeric | *Not specified.* | n=28, missing=2, range -0.3426–12.39, mean 1.464 ± 2.915 |
| Mg | target | numeric | *Not specified.* | n=28, missing=2, range 0.01705–16.39, mean 2.762 ± 4.24 |
| K | target | numeric | *Not specified.* | n=28, missing=2, range 0.01578–2.674, mean 0.374 ± 0.5674 |
| Na | target | numeric | *Not specified.* | n=28, missing=2, range 0.00483–1.142, mean 0.09923 ± 0.2244 |
| LOI | target | numeric | *Not specified.* | n=28, missing=2, range 0.7061–85.24, mean 5.893 ± 17.75 |
| pH_CaCl2 | target | numeric | *Not specified.* | n=28, missing=2, range 2.9–5.183, mean 4.069 ± 0.6805 |
| pH_water | target | numeric | *Not specified.* | n=28, missing=2, range 3.33–5.47, mean 4.443 ± 0.7241 |
| moisture | target | numeric | *Not specified.* | n=28, missing=2, range 92.92–99.8, mean 98.83 ± 1.386 |
| total_carbon | target | numeric | *Not specified.* | n=28, missing=2, range 0.06409–38.75, mean 2.546 ± 8.514 |
| total_nitrogen | target | numeric | *Not specified.* | n=28, missing=2, range 0–1.816, mean 0.115 ± 0.3922 |
| client | metadata | categorical | *Not specified.* | n=28, missing=2, classes=26, top MSC 1 (×1) |
| site | metadata | categorical | *Not specified.* | n=28, missing=2, classes=1, top Luga (×26) |
| horizon | metadata | categorical | *Not specified.* | n=28, missing=2, classes=1, top B (×26) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Handheld mid-infrared scans paired by soil depth code with laboratory results and two film controls.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- FEP / MIR soil spectroscopy - chemometric analysis — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20692826/files/Direct%20original%20scans.xlsx?download=1`
- FEP / MIR soil spectroscopy - chemometric analysis — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20692826/files/FEP_scan.csv?download=1`
- FEP / MIR soil spectroscopy - chemometric analysis — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20692826/files/Indirect%20original%20scans.xlsx?download=1`
- FEP / MIR soil spectroscopy - chemometric analysis — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20692826/files/Reference%20lab%20results.xlsx?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Five readings per mode and depth, with separate film controls. No paired scan number across modes. Units of soil assays not specified.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 14 fields, passport: 3 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Erika Liguori (2026). FEP / MIR soil spectroscopy - chemometric analysis. Version v1. https://doi.org/10.5281/zenodo.20692826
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
- **Content hash:** `3b1a4abb3da245db9e2ecd7be566a30c25645c980aa6fd35d48485975ca79ee6`
- **Processing hash:** `81c21e9c57df0f7a9ca1dce93bac51796b337ff35d66f3cf4d87f92665055acc` | **metadata hash:** `603b2d7a34e1bb9758bd47de86c2e1e708d255cbea2a95a8271619fb40b57813`
