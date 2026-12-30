# Datasheet — Raman spectra of biased graphene

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Raman spectra of biased graphene. Measured source exports on separate native grids.
- **Keywords:** Polymers & manufactured materials, Raman
- **Contributor:** Sobola, Dinara; Kaspar, Pavel

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 5 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | raman | alpha300 R | Raman | -104.8–3651 cm-1 | 5 | 1600 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| bias_v | target | numeric | V | n=5, missing=0, range 0–15, mean 5.6 ± 6.107 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Raman spectra of biased graphene. Measured source exports on separate native grids.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Data for the manuscript "Fermi-Level Modulation in Graphene Sensors Revealed by Voltage-Dependent Raman Spectroscopy and 3D Waterfall Response Mapping" — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/21321257/files/ACS%20Omega%20dataset.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Retain acquisition groups and the original signal convention. Experimental settings are not independent reference assays.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Sobola, Dinara; Kaspar, Pavel (2026). Data for the manuscript "Fermi-Level Modulation in Graphene Sensors Revealed by Voltage-Dependent Raman Spectroscopy and 3D Waterfall Response Mapping". Version v1. https://doi.org/10.5281/zenodo.21321257
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1021/acsomega.5c10687](https://doi.org/10.1021/acsomega.5c10687)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `94763941993dbbaa49668971509b8f08436bda8e1fa48d6b8a2c6a73d26d4e41`
- **Processing hash:** `0b4f4338442e7b54d36c9f22ef432f2d807afcda00835f010a7de6fafe1fd15c` | **metadata hash:** `798363f41d283621306e086829cf056d63a61d2730669acf560d468cf8af1e09`
