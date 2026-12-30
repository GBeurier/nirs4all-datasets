# Datasheet — Metformin blend variography

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Pharmaceutical & forensic
- **Description:** Unprocessed near-infrared spectra of metformin blends across three calibration sets and one shared validation set.
- **Keywords:** Pharmaceutical & forensic, NIR
- **Contributor:** Rodolfo Romañach; Kim Esbensen; Nobel Sierra; Rafael Mendez; Vanessa Cardenas; Adriluz Sanchez-Paternina

## Composition

- **Alignment:** sample level; 19 sample(s), 1900 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 100–100 (mean 100).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | model1 | *Not specified.* | NIR | 4000–1.2e+04 cm-1 | 500 | 4148 |
| X2 | model2 | *Not specified.* | NIR | 4000–1.2e+04 cm-1 | 500 | 4148 |
| X3 | model3 | *Not specified.* | NIR | 4000–1.2e+04 cm-1 | 500 | 4148 |
| X4 | validation | *Not specified.* | NIR | 4000–1.2e+04 cm-1 | 400 | 4148 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| primary_id | metadata | categorical | *Not specified.* | n=1900, missing=0, classes=1000, top Cal 1_1 (×3) |
| partition_name | metadata | categorical | *Not specified.* | n=1900, missing=0, classes=4, top model1 (×500) |
| metformin_pct | target | numeric | % w/w | n=1900, missing=0, range 65.5–100, mean 91.18 ± 8.981 |
| acquisition_order | metadata | numeric | *Not specified.* | n=1900, missing=0, range 1–500, mean 240 ± 140.3 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Unprocessed near-infrared spectra of metformin blends across three calibration sets and one shared validation set.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Data for: Variographic analysis: A new methodology for quality assurance of pharmaceutical blending processes — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3nzwcbxgsr/files/0ae6eb1d-852a-4835-96f1-5d455f4fb7bd/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Keep the common validation set once and group repeated measurements by blend.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 4 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Rodolfo Romañach; Kim Esbensen; Nobel Sierra; Rafael Mendez; Vanessa Cardenas; Adriluz Sanchez-Paternina (2019). Data for: Variographic analysis: A new methodology for quality assurance of pharmaceutical blending processes. Version 1. https://doi.org/10.17632/3nzwcbxgsr.1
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
- **Content hash:** `80c0070857dd994999b9f7da43f5a5a0c1ce32b329f5b6352ad6ac58ba2ec230`
- **Processing hash:** `548828c6a6cadbe47667f2f1f055fa7dc45e76e9ba96fde974078fc86dcfeb58` | **metadata hash:** `a9733197c1e25ae18809c4869437b62c86d62c6cc6768f0f08f53f236c378a1b`
