# Datasheet — Croscarmellose process transfer

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Pharmaceutical & forensic
- **Description:** NIR spectra by calibration, testing, development and continuous manufacturing line.
- **Keywords:** Pharmaceutical & forensic, NIR
- **Contributor:** Rodolfo Romañach; Andrés D. Román-Ospino; James V. Scicolone; Barbara B. Alvarado-Hernandez; Carlos Ortega-Zuniga

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 3366 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | calibration | *Not specified.* | NIR | 4000–1.2e+04 cm-1 | 615 | 4148 |
| X2 | test | *Not specified.* | NIR | 4000–1.2e+04 cm-1 | 160 | 4148 |
| X3 | development | *Not specified.* | NIR | 4000–1.2e+04 cm-1 | 1362 | 4148 |
| X4 | additional | *Not specified.* | NIR | 4000–1.2e+04 cm-1 | 850 | 4148 |
| X5 | cm_line | *Not specified.* | NIR | 4000–1.2e+04 cm-1 | 379 | 4148 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| primary_id | metadata | categorical | *Not specified.* | n=3366, missing=0, classes=3366, top PREB_CHUTE_VAL_1.0 (×1) |
| partition_name | metadata | categorical | *Not specified.* | n=3366, missing=0, classes=5, top development (×1362) |
| reported_class | metadata | categorical | *Not specified.* | n=3366, missing=1010, classes=46, top Run 1 (×253) |
| cross_level | target | numeric | % | n=3366, missing=2751, range 10–150, mean 85.35 ± 41.94 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** NIR spectra by calibration, testing, development and continuous manufacturing line.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Data for: Method transfer of a near-infrared spectroscopic method for blend uniformity in a poorly flowing and hygroscopic blend. — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/gs3mhnxsr5/files/63fc3aaf-943e-4ace-8d70-9d6172a1f630/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Only the original calibration class percentage is retained. It is relative to the formulation target.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 4 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Rodolfo Romañach; Andrés D. Román-Ospino; James V. Scicolone; Barbara B. Alvarado-Hernandez; Carlos Ortega-Zuniga (2019). Data for: Method transfer of a near-infrared spectroscopic method for blend uniformity in a poorly flowing and hygroscopic blend. Version 1. https://doi.org/10.17632/gs3mhnxsr5.1
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.jpba.2019.113054](https://doi.org/10.1016/j.jpba.2019.113054)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `819add60b88e3b6e53a8062a3a463c83af5acfe57ecf3fbc72c8b898bc73046c`
- **Processing hash:** `0523f34d0b9bd3912f7b94360c4b685a67f2ae860d71dcd5d82839fe33911e0d` | **metadata hash:** `f27d5820dd39567455eeec77efbd4761872af47270e719d5d946497e16eb453b`
