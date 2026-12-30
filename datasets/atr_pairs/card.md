# Datasheet — ATR infrared absorbance and transmission series

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Paired absorbance and transmission columns from nine workbook sheets.
- **Keywords:** Chemistry, MIR
- **Contributor:** Lemos Brettas Carneiro, Marcella

## Composition

- **Alignment:** sample level; 9 sample(s), 62 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 3–6 (mean 3.444).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** Not applicable.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | absorbance | *Not specified.* | MIR | 374.2–4494 cm-1 | 31 | 2137 |
| X2 | transmission | *Not specified.* | MIR | 374.2–4494 cm-1 | 31 | 2137 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| *No variables (X-only dataset).* | | | | |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Paired absorbance and transmission columns from nine workbook sheets.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- FTIR-ATR — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15604585/files/FTIR-ATR.xlsx?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The two views are representations of the same readings. Sheet codes have no documented material identity.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 0 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Lemos Brettas Carneiro, Marcella (2025). FTIR-ATR. Version v1. https://doi.org/10.5281/zenodo.15604585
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
- **Content hash:** `a8934b79b5a2e2216e50e27570f27c7f706b2da874d5370fef3afac7229fcf96`
- **Processing hash:** `eee7309c72da353517869e249c29df4011eb53f26bee988eb3e1845a60a46436` | **metadata hash:** `0272e842de1654642003fd321ed645ec5da952de543ae85d382f0eb6e78429ec`
