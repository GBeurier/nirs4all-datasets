# Datasheet — Maaninka raw cow milk by MEMS NIR

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Paired Spectral Engines MEMS exports from 295 cow milkings at the Luke research farm in Finland. Three transmission modules and one reflectance module, 20 scans per sample and module.
- **Keywords:** Food & beverages, NIR
- **Contributor:** Uusitalo, Sanna; Diaz-Olivares, Jose; Sumen, Juha; Hietala, Eero; Adriaens, Ines; Saeys, Wouter; Utriainen, Mikko; Frondelius, Lilli; Pastell, Matti; Aernouts, Ben

## Composition

- **Alignment:** sample level; 295 sample(s), 47200 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 20–20 (mean 20).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Multi SE14 txt | NIRONE 1.4 | NIR | 1100–1350 nm | 5900 | 126 |
| X2 | Multi SE14 sbm | NIRONE 1.4 | NIR | 1100–1350 nm | 5900 | 126 |
| X3 | Multi_new SE20 txt | NIRONE 2.0 | NIR | 1550–1950 nm | 5900 | 201 |
| X4 | Multi_new SE20 sbm | NIRONE 2.0 | NIR | 1550–1950 nm | 5900 | 201 |
| X5 | Multi SE25 txt | NIRONE 2.5 | NIR | 2000–2450 nm | 5900 | 226 |
| X6 | Multi SE25 sbm | NIRONE 2.5 | NIR | 2000–2450 nm | 5900 | 226 |
| X7 | Reflection SE20 txt | NIRONE 2.0 | NIR | 1550–1950 nm | 5900 | 201 |
| X8 | Reflection SE20 sbm | NIRONE 2.0 | NIR | 1550–1950 nm | 5900 | 201 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| session | metadata | categorical | *Not specified.* | n=23600, missing=0, classes=6, top 16092019_2 (×4400) |
| cow | metadata | categorical | *Not specified.* | n=23600, missing=0, classes=71, top N1414 (×480) |
| fat | target | numeric | % w/w | n=23600, missing=0, range 1.71–7.7, mean 4.712 ± 1.102 |
| crude_protein | target | numeric | % w/w | n=23600, missing=0, range 2.99–5.07, mean 3.904 ± 0.4147 |
| lactose | target | numeric | % w/w | n=23600, missing=0, range 4.09–5.1, mean 4.619 ± 0.1533 |
| total_solids | metadata | numeric | % | n=23600, missing=0, range 10.29–18.37, mean 14.29 ± 1.358 |
| urea | metadata | numeric | mg/100 mL | n=23600, missing=0, range 5–41, mean 19.47 ± 5.465 |
| cell_count | metadata | numeric | 1000/mL | n=23600, missing=0, range 7–7212, mean 249.2 ± 733.9 |
| measurement_number | metadata | categorical | *Not specified.* | n=23600, missing=0, classes=106, top 31.0 (×400) |
| incubation_start | metadata | categorical | *Not specified.* | n=23600, missing=0, classes=36, top 16:04:00 (×1600) |
| measurement_start | metadata | categorical | *Not specified.* | n=23600, missing=0, classes=203, top 16:23:00 (×240) |
| lamp_temp | metadata | categorical | *Not specified.* | n=23600, missing=14880, classes=14, top 66.0 (×2400) |
| reference_time | metadata | categorical | *Not specified.* | n=23600, missing=21840, classes=14, top Long incubation (×640) |
| replicate_order | metadata | categorical | *Not specified.* | n=23600, missing=0, classes=20, top 1 (×1180) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Valio, Seinäjoki laboratory, ISO 9622. Match cow number, milking date and session across the laboratory workbook, measurement notes and spectral archive. One laboratory measurement per cow-milking sample.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Evaluation of MEMS NIR spectrometers for on-farm analysis of raw milk composition — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/5525748/files/Measurement%20notes.zip?download=1`
- Evaluation of MEMS NIR spectrometers for on-farm analysis of raw milk composition — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/5525748/files/Spectra_16092019_2.zip?download=1`
- Evaluation of MEMS NIR spectrometers for on-farm analysis of raw milk composition — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/5525748/files/Spectra_17092019_1.zip?download=1`
- Evaluation of MEMS NIR spectrometers for on-farm analysis of raw milk composition — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/5525748/files/Spectra_17092019_2.zip?download=1`
- Evaluation of MEMS NIR spectrometers for on-farm analysis of raw milk composition — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/5525748/files/Spectra_18092019_1.zip?download=1`
- Evaluation of MEMS NIR spectrometers for on-farm analysis of raw milk composition — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/5525748/files/Spectra_18092019_2.zip?download=1`
- Evaluation of MEMS NIR spectrometers for on-farm analysis of raw milk composition — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/5525748/files/Spectra_19092019_1.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Partial release. Three unmatched samples are excluded. TXT and SBM represent the same scans. SBM intensity units are unknown. The published sample count differs from the verified support.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 11 fields, Y: 3 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Uusitalo, Sanna; Diaz-Olivares, Jose; Sumen, Juha; Hietala, Eero; Adriaens, Ines; Saeys, Wouter; Utriainen, Mikko; Frondelius, Lilli; Pastell, Matti; Aernouts, Ben (2021). Evaluation of MEMS NIR spectrometers for on-farm analysis of raw milk composition. Version v1. https://doi.org/10.5281/zenodo.5525748
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.3390/foods10112686](https://doi.org/10.3390/foods10112686)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `5e5fbebbca2f882a7361ae05e4bfaf4b4969a5bea49726f40a64876d986a89a1`
- **Processing hash:** `ecd9c14fb8fe3fb5eb496fd43d1e82eceaf43cc04846151270930e9ea79060d8` | **metadata hash:** `5c390b00829a118c6f16562f4904980fae0ea3b1152ebba7e2d01dcb2d47a2c0`
