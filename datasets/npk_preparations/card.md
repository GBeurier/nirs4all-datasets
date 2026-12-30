# Datasheet — Nitrogen and potassium across soil preparations

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** Paired diffuse Vis-NIR and ATR-MIR exports for six preparation conditions of sandy and clayey soils.
- **Keywords:** Soil science, VSWIR
- **Contributor:** Lucas Rios do Amaral; Marcos Antonio Neris Coutinho; Fernando de Oliveira Alari; Márcia Miguel Castro Ferreira

## Composition

- **Alignment:** sample level; 200 sample(s), 2400 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 6–6 (mean 6).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | vis_nir | FieldSpec 4 Std-Res | VSWIR | 450–2500 nm | 1200 | 2051 |
| X2 | atr | Cary 630 FTIR | MIR | 400.8–4000 cm-1 | 1200 | 1932 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| id | metadata | numeric | *Not specified.* | n=2400, missing=0, range 1–100, mean 50.5 ± 28.87 |
| N_reported | metadata | numeric | *Not specified.* | n=2400, missing=0, range 231–1169, mean 694.9 ± 313.2 |
| P_reported | metadata | numeric | *Not specified.* | n=2400, missing=0, range 1–540, mean 120.9 ± 145.1 |
| potassium | target | numeric | mmolc/dm3 | n=2400, missing=0, range 0.4–18.8, mean 4.8 ± 4.133 |
| texture | metadata | categorical | *Not specified.* | n=2400, missing=0, classes=2, top Clayey (×1200) |
| drying_c | metadata | numeric | *Not specified.* | n=2400, missing=0, range 45–105, mean 75 ± 30.01 |
| sieve_mm | metadata | numeric | *Not specified.* | n=2400, missing=0, range 0.25–2, mean 0.9867 ± 0.7409 |
| sheet | metadata | categorical | *Not specified.* | n=2400, missing=0, classes=7, top 105°C-0.71mm (×400) |
| P_available | target | numeric | mg/dm3 | n=2400, missing=60, range 4–540, mean 124 ± 145.7 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Paired diffuse Vis-NIR and ATR-MIR exports for six preparation conditions of sandy and clayey soils.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Data for: Influence of soil sample preparation on the quantification of NPK content through spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/ny6ks93bnp/files/51ea57ee-4ae3-49c7-8cbc-5aa705d96574/file_downloaded`
- Data for: Influence of soil sample preparation on the quantification of NPK content through spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/ny6ks93bnp/files/6dbc69f3-51cd-4822-a41d-238754e33cde/file_downloaded`
- Data for: Influence of soil sample preparation on the quantification of NPK content through spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/ny6ks93bnp/files/90169604-5812-4d82-8389-3f92ef571d0c/file_downloaded`
- Data for: Influence of soil sample preparation on the quantification of NPK content through spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/ny6ks93bnp/files/a1e71a9c-ed80-424f-a400-c6fe9d62f9d9/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Sandy 45 C, 2 and 0.25 mm Vis-NIR curves are identical. Five conflicting P values are masked. Reported N units are suspect and N is metadata.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 7 fields, Y: 2 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Lucas Rios do Amaral; Marcos Antonio Neris Coutinho; Fernando de Oliveira Alari; Márcia Miguel Castro Ferreira (2018). Data for: Influence of soil sample preparation on the quantification of NPK content through spectroscopy. Version 1. https://doi.org/10.17632/ny6ks93bnp.1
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
- **Content hash:** `8658d7163aebdb7d77e0d1ae9c1c1c237f75fa58b808544320c7dff1a4ff0893`
- **Processing hash:** `41f6d78c848047214b755f3d32320f67db847528f1aca4fa0c7acfbfadcfe0d5` | **metadata hash:** `72541d121bc5e2fb1b0c8a12b54580a6c0cf95c297bd05e1ea6f244d59fd36aa`
