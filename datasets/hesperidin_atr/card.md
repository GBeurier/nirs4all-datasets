# Datasheet — Hesperidin extraction ATR spectra

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Moroccan immature citrus extraction runs and purity-corrected hesperidin yields.
- **Keywords:** Chemistry, MIR
- **Contributor:** hafsa elyoubi; Aimen El Orche; Nourridin Bamou; Abderrahim Afqir; Miloud El Karbane; Khalid Karrouchi; Mustapha Bouatia

## Composition

- **Alignment:** sample level; 28 sample(s), 84 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 3–3 (mean 3).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | atr | *Not specified.* | MIR | 399.3–4000 cm-1 | 84 | 1868 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| mass_g | metadata | numeric | *Not specified.* | n=28, missing=0, range 10–28, mean 19 ± 7.348 |
| extraction_minutes | metadata | numeric | *Not specified.* | n=28, missing=0, range 30–120, mean 75 ± 36.74 |
| extraction_ph | metadata | numeric | *Not specified.* | n=28, missing=0, range 11–12, mean 11.5 ± 0.4082 |
| neutralisation_ph | metadata | numeric | *Not specified.* | n=28, missing=0, range 4–5.5, mean 4.75 ± 0.6124 |
| corrected_yield | target | numeric | % | n=28, missing=0, range 12.46–30.66, mean 23.2 ± 5.19 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Moroccan immature citrus extraction runs and purity-corrected hesperidin yields.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Raw data for: Optimisation of Hesperidin Extraction from Moroccan Fructus Aurantii Immaturus Using Response Surface Methodology and Validated HPLC-UV/FTIR Characterisation — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/p5wypkggdp/files/031ed4a4-ae6d-45cc-88ee-7d0847b8dcd0/file_downloaded`
- Raw data for: Optimisation of Hesperidin Extraction from Moroccan Fructus Aurantii Immaturus Using Response Surface Methodology and Validated HPLC-UV/FTIR Characterisation — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/p5wypkggdp/files/bff3fced-651c-4658-ba24-94b6434d88b6/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Three analytical replicates share the yield of one extraction.
- **Curated views:** M: 4 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. hafsa elyoubi; Aimen El Orche; Nourridin Bamou; Abderrahim Afqir; Miloud El Karbane; Khalid Karrouchi; Mustapha Bouatia (2026). Raw data for: Optimisation of Hesperidin Extraction from Moroccan Fructus Aurantii Immaturus Using Response Surface Methodology and Validated HPLC-UV/FTIR Characterisation. Version 1. https://doi.org/10.17632/p5wypkggdp.1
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
- **Content hash:** `0b5e3c10f5a72721efd380b797a1136e8431e9e0b4a30cf73b561b00b0ca6e2d`
- **Processing hash:** `ddce6812f198b438ff1ffe76b501a0013791a16f3ea3389be2c7aff4016a1047` | **metadata hash:** `4510a9a69571f137030424ef462df7373d266e8ee41f4ab3f22bdf0f2178cb69`
