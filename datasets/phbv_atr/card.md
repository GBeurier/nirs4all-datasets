# Datasheet — PHBV fermentation and substrate screening

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** ATR-FTIR rows and offline concentrations from four experimental series.
- **Keywords:** Chemistry, MIR
- **Contributor:** Kok, Rudolph Louis; Neumann, Anna-Sophie; Kienle, Achim; Duvigneau, Stefanie

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 218 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | da | ReactIR 15 | MIR | 650.6–4000 cm-1 | 55 | 1798 |
| X2 | db | ReactIR 15 | MIR | 650.6–4000 cm-1 | 72 | 1798 |
| X3 | dc | ReactIR 15 | MIR | 650.6–4000 cm-1 | 19 | 1798 |
| X4 | dd | ReactIR 15 | MIR | 650.6–4000 cm-1 | 72 | 1798 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| fructose | target | numeric | g/L | n=218, missing=0, range 0–24.78, mean 6.681 ± 8.271 |
| propionic_acid | target | numeric | g/L | n=218, missing=0, range 0–2.496, mean 0.1845 ± 0.5163 |
| nh4cl | target | numeric | g/L | n=218, missing=0, range 0–2.119, mean 0.3399 ± 0.6093 |
| series | metadata | categorical | *Not specified.* | n=218, missing=0, classes=4, top DB (×72) |
| u_fructose | metadata | numeric | *Not specified.* | n=218, missing=55, range 0–0.332, mean 0.04973 ± 0.06712 |
| u_propionic_acid | metadata | numeric | *Not specified.* | n=218, missing=55, range 0–0.005841, mean 0.0004582 ± 0.00109 |
| u_nh4cl | metadata | numeric | *Not specified.* | n=218, missing=55, range 0–0.05999, mean 0.00806 ± 0.01512 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** ATR-FTIR rows and offline concentrations from four experimental series.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- ATR-FTIR Spectroscopic and Analytical Reference Dataset for Multi-Component Fed-Batch PHBV Fermentations — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/23724434/files/Chemometric_Grid_Search_120_Pipelines_Performance_Matrix.xlsx?download=1`
- ATR-FTIR Spectroscopic and Analytical Reference Dataset for Multi-Component Fed-Batch PHBV Fermentations — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/23724434/files/PHBV_Fermentation_ATR-FTIR_and_HPLC_Dataset.xlsx?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The experimental workbook contains no timestamp column. Do not infer independence from row count.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 4 fields, Y: 3 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Kok, Rudolph Louis; Neumann, Anna-Sophie; Kienle, Achim; Duvigneau, Stefanie (2026). ATR-FTIR Spectroscopic and Analytical Reference Dataset for Multi-Component Fed-Batch PHBV Fermentations. Version v1. https://doi.org/10.5281/zenodo.23724434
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
- **Content hash:** `2aee1a8f1716ad5892b34e9507328d9fa06e131df62c413ed8c8c3e38033b8be`
- **Processing hash:** `c7b39487298fab713402027e60b557f21fae1745dcc3f4ac1c4a0b4230faaf49` | **metadata hash:** `df70be600c0cad619089d56a360239be7230d65e9d32fd2b45fd1be1e2bd5e0a`
