# Datasheet — Beijing directional leaf reflectance and transmittance

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plant ecology & vegetation
- **Description:** Two directional optical exports from the PROSPECT-DP deposit. The first column holds wavelengths and each remaining column is one exported curve. Simulation code excluded.
- **Keywords:** Plant ecology & vegetation, VSWIR
- **Contributor:** Liu, Liangyun; Du, Shanshan

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 1706 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | reflectance | FieldSpec 3 | VSWIR | 400–2400 nm | 853 | 2001 |
| X2 | transmittance | FieldSpec 3 | VSWIR | 400–2400 nm | 853 | 2001 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| worksheet_column | metadata | numeric | *Not specified.* | n=1706, missing=0, range 2–854, mean 428 ± 246.3 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Two directional optical exports from the PROSPECT-DP deposit. The first column holds wavelengths and each remaining column is one exported curve. Simulation code excluded.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- A novel ChlF-free leaf spectra dataset and the PROSPECT-DP model code — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/12564322/files/PROSPECT-DP_Matlab.zip?download=1`
- A novel ChlF-free leaf spectra dataset and the PROSPECT-DP model code — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/12564322/files/Reflectance.xlsx?download=1`
- A novel ChlF-free leaf spectra dataset and the PROSPECT-DP model code — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/12564322/files/Transmittance.xlsx?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The notice reports 849 leaves from 95 species, yet each workbook has 853 distinct numeric curves without IDs. Do not count columns across views as independent or match them by order.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Liu, Liangyun; Du, Shanshan (2024). A novel ChlF-free leaf spectra dataset and the PROSPECT-DP model code. Version V1.0. https://doi.org/10.5281/zenodo.12564322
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
- **Content hash:** `b247e4187faa3cae7dd009b5a81c7174bfee6a037c2cb86cd8c13820734701b3`
- **Processing hash:** `27ac6ae7210ca35d39475da035396f11b1bcf74328c2fd81951c2e2cc9b58614` | **metadata hash:** `f00b9d6b615991a5dfcda2cd2512f1b7c03f2b656604f76f9332d27373571d52`
