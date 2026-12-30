# Datasheet — Brejui scheelite mine Technosols

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** Linked NIR and MIR spectra of mine soils with metal concentrations, oxide composition and pH.
- **Keywords:** Soil science, NIR
- **Contributor:** Angelo Maia

## Composition

- **Alignment:** sample level; 120 sample(s), 240 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | nir | *Not specified.* | NIR | 800.1–2500 nm | 120 | 13769 |
| X2 | mir | *Not specified.* | MIR | 2500–1.818e+04 nm | 120 | 3451 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| id | metadata | categorical | *Not specified.* | n=120, missing=0, classes=120, top S10-01 (×1) |
| area | metadata | categorical | *Not specified.* | n=120, missing=0, classes=3, top s10 (×40) |
| pH_H2O | target | numeric | *Not specified.* | n=120, missing=0, range 7.7–8.9, mean 8.309 ± 0.2837 |
| pH_KCl | target | numeric | *Not specified.* | n=120, missing=0, range 7.15–8.5, mean 7.754 ± 0.3058 |
| Na2O | target | numeric | % | n=120, missing=0, range 0.09–1.02, mean 0.4009 ± 0.1445 |
| MgO | target | numeric | % | n=120, missing=0, range 1.57–4.33, mean 3.134 ± 0.3664 |
| Al2O3 | target | numeric | % | n=120, missing=0, range 4.32–15.07, mean 8.389 ± 2.503 |
| SiO2 | target | numeric | % | n=120, missing=0, range 20.08–43, mean 27.76 ± 4.11 |
| P2O5 | target | numeric | % | n=120, missing=0, range 0.02–0.49, mean 0.2236 ± 0.08576 |
| SO3 | target | numeric | % | n=120, missing=0, range 0.06–1.57, mean 0.2167 ± 0.2137 |
| K2O | target | numeric | % | n=120, missing=0, range 0.64–2.49, mean 1.247 ± 0.3374 |
| CaO | target | numeric | % | n=120, missing=0, range 14.68–45.94, mean 32.68 ± 7.534 |
| TiO2 | target | numeric | % | n=120, missing=0, range 0.24–0.65, mean 0.4309 ± 0.08362 |
| MnO | target | numeric | % | n=120, missing=0, range 0.19–0.59, mean 0.3566 ± 0.09478 |
| Fe2O3T | target | numeric | % | n=120, missing=0, range 4.37–9.79, mean 6.068 ± 1.139 |
| CuO | target | numeric | % | n=120, missing=0, range 0.01–0.24, mean 0.04117 ± 0.0367 |
| ZnO | target | numeric | % | n=120, missing=0, range 0–0.04, mean 0.02167 ± 0.005397 |
| Cd | target | numeric | mg/kg | n=120, missing=0, range 0–2, mean 0.7229 ± 0.3122 |
| Co | target | numeric | mg/kg | n=120, missing=0, range 5.25–37.5, mean 11.69 ± 4.929 |
| Cr | target | numeric | mg/kg | n=120, missing=0, range 60–249, mean 137.5 ± 37.24 |
| Cu | target | numeric | mg/kg | n=120, missing=0, range 64.25–1704, mean 289.6 ± 270.8 |
| Ni | target | numeric | mg/kg | n=120, missing=0, range 14.5–64.75, mean 27.76 ± 7.676 |
| Pb | target | numeric | mg/kg | n=120, missing=0, range 4.5–23, mean 11.68 ± 3.445 |
| Sn | target | numeric | mg/kg | n=120, missing=0, range 8.5–47.25, mean 22.87 ± 8.263 |
| Sr | target | numeric | mg/kg | n=120, missing=0, range 418.2–1422, mean 911.3 ± 230.6 |
| Ti | target | numeric | mg/kg | n=120, missing=0, range 1269–3688, mean 2520 ± 487.8 |
| V | target | numeric | mg/kg | n=120, missing=0, range 43.25–123.5, mean 78.17 ± 14.58 |
| Zn | target | numeric | mg/kg | n=120, missing=0, range 88.75–285.2, mean 153.6 ± 35.72 |
| years_of_accumulation | metadata | numeric | *Not specified.* | n=120, missing=0, range 2–40, mean 17.33 ± 16.43 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Linked NIR and MIR spectra of mine soils with metal concentrations, oxide composition and pH.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Infrared spectra with metal concentrations and geochemical data for scheelite-derived Technosols (Brejuí Mine, Northeastern Brazil) — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/cjnj5k47nk/files/4ec62456-6cce-4bbc-8ee5-ac2716a080ee/file_downloaded`
- Infrared spectra with metal concentrations and geochemical data for scheelite-derived Technosols (Brejuí Mine, Northeastern Brazil) — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/cjnj5k47nk/files/5801402d-552d-4a0f-903b-4b29d4617246/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Three sites coincide with the three durations. Exported spectral axes are retained. The value scale is unspecified.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 3 fields, Y: 26 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Angelo Maia (2026). Infrared spectra with metal concentrations and geochemical data for scheelite-derived Technosols (Brejuí Mine, Northeastern Brazil). Version 1. https://doi.org/10.17632/cjnj5k47nk.1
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
- **Content hash:** `613e97570e42ceba23b9b4d19fef0c849b143eb59615df55f2e01a4403d1a984`
- **Processing hash:** `1dd540a2baca55cbae92a2358e338a9519f442f4128b1ca52e1f265e43d1875f` | **metadata hash:** `5ff3f22ab90cc1a9cd72698f514a28a3088d0a6dcb1230814627f7c46c51b945`
