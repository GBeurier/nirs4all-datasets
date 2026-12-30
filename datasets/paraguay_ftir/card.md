# Datasheet — Paraguayan commercial analgesics

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Pharmaceutical & forensic
- **Description:** FTIR profiles labeled by declared active ingredient.
- **Keywords:** Pharmaceutical & forensic, MIR
- **Contributor:** Herrera, Edher Zacarias; Mello Román, Julio César

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 150 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | ftir | *Not specified.* | MIR | 400.2–4000 cm-1 | 150 | 7468 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| ingredient | target | categorical | *Not specified.* | n=150, missing=0, classes=3, top Aspirin (×50) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** FTIR profiles labeled by declared active ingredient.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Fourier Transform Infrared Spectroscopy Dataset of Commercial Pharmaceutical Samples Containing Aspirin, Ibuprofen, and Paracetamol in Paraguay — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20517832/files/analgesics.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Column-level identity only. No independent assay or product batch code.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 0 fields, Y: 1 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Herrera, Edher Zacarias; Mello Román, Julio César (2026). Fourier Transform Infrared Spectroscopy Dataset of Commercial Pharmaceutical Samples Containing Aspirin, Ibuprofen, and Paracetamol in Paraguay. Version v1. https://doi.org/10.5281/zenodo.20517832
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
- **Content hash:** `358e89a3bad5192148156d38a86c7da1dc9349fc92a50b08bedc87f01fbceab9`
- **Processing hash:** `74671d632140aba5e1608dc6ed1b04ba018de598fb49155de0c1497b9fbd1379` | **metadata hash:** `22fc29d8ddf69c536e6d39404a733782b67590fbee8d2db65908c9ae44a4763b`
