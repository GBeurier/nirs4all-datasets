# Datasheet — Wheat flour in turmeric powder

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** ATR spectra and HunterLab reflectance of turmeric powder prepared with nominal wheat flour fractions.
- **Keywords:** Food & beverages, MIR
- **Contributor:** Guru Prasad M S; Ashwini Yeole; Santosh Kumar

## Composition

- **Alignment:** sample level; 350 sample(s), 700 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | atr | *Not specified.* | MIR | 399.5–3996 cm-1 | 350 | 2522 |
| X2 | hunterlab | *Not specified.* | UV-Vis | 360–780 nm | 350 | 43 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| series | metadata | categorical | *Not specified.* | n=700, missing=0, classes=1, top T (×700) |
| adulterant | metadata | categorical | *Not specified.* | n=700, missing=0, classes=2, top wheat_flour (×600) |
| fraction_pct | target | numeric | wt.% | n=700, missing=0, range 0–9, mean 3.857 ± 3.046 |
| cie_L | metadata | numeric | *Not specified.* | n=700, missing=350, range 62.52–66.74, mean 64.8 ± 1.127 |
| cie_a | metadata | numeric | *Not specified.* | n=700, missing=350, range 20.47–23.38, mean 21.92 ± 0.7699 |
| cie_b | metadata | numeric | *Not specified.* | n=700, missing=350, range 45.09–49.34, mean 47.48 ± 1.135 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** ATR spectra and HunterLab reflectance of turmeric powder prepared with nominal wheat flour fractions.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Multimodal Dataset for Turmeric Adulteration Detection Using Imaging, ATR-FTIR Spectroscopy, and Color Measurements — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-api/zip/cb5kbt7bgv/download/1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Nominal mass fractions. Shared identifiers across views. Batch independence unknown. ATR signal scale unspecified.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 5 fields, Y: 0 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Guru Prasad M S; Ashwini Yeole; Santosh Kumar (2026). Multimodal Dataset for Turmeric Adulteration Detection Using Imaging, ATR-FTIR Spectroscopy, and Color Measurements. Version 1. https://doi.org/10.17632/cb5kbt7bgv.1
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
- **Content hash:** `d7a96da85e80cfd1fddee8d1bcdbc16b62ef8f2d6e0599b06574351e3216ecad`
- **Processing hash:** `3b9f87745bce3265711b55ed9533e8ab8c98fef87752ecb1f3062acac61cf707` | **metadata hash:** `7b3c1a06c71ee5e9f74ce5b746f2bc203dd051f7035b5259f28c80e22eebc0ab`
