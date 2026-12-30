# Datasheet — Irradiation of formaldehyde and carbon dioxide ices

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Infrared absorbance series of two irradiated ice films.
- **Keywords:** Chemistry, MIR
- **Contributor:** FAURE, Mathilde; Bacmann, Aurore; Quirico, Eric

## Composition

- **Alignment:** sample level; 2 sample(s), 118 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 45–73 (mean 59).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | h2co | Vertex 70v | MIR | 599.7–6999 cm-1 | 73 | 13276 |
| X2 | co2 | Vertex 70v | MIR | 599.7–6999 cm-1 | 45 | 13276 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| ice | target | categorical | *Not specified.* | n=2, missing=0, classes=2, top h2co (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Infrared absorbance series of two irradiated ice films.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- SHI irradiated H2CO and CO2 interstellar analog ices — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13383307/files/2021_05_15_W1_H2COpure_data.csv?download=1`
- SHI irradiated H2CO and CO2 interstellar analog ices — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13383307/files/CO2_Abs_Wavenumber_Fluence.csv?download=1`
- SHI irradiated H2CO and CO2 interstellar analog ices — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13383307/files/QMS_CO2_irradiated.csv?download=1`
- SHI irradiated H2CO and CO2 interstellar analog ices — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13383307/files/QMS_H2CO_Irradiated.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** One series per ice. Fluence values lack explicit scan keys.
- **Curated views:** M: 0 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. FAURE, Mathilde; Bacmann, Aurore; Quirico, Eric (2024). SHI irradiated H2CO and CO2 interstellar analog ices. Version v1. https://doi.org/10.5281/zenodo.13383307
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
- **Content hash:** `dcd5408cc9f0d1fe2e1b005629412e0761c47cdbd0d2c46c3dc33ae6b5bdba31`
- **Processing hash:** `57233be0bd1a3b22c11ff1af1921e593ffad7c40191e7773887fbd66f7cffb68` | **metadata hash:** `9a24611bb0fdc40d822965c3dfdca4cdd257cb7568e2700d1fafba2bdcf8ebb6`
