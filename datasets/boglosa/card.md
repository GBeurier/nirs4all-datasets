# Datasheet — Boglosa church door finishes

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Boglosa church door finishes. Measured source exports on separate native grids.
- **Keywords:** Polymers & manufactured materials, MIR
- **Contributor:** Canosa, Elyse; Berg, Helena; Jagare, Kajsa; Hansson, Ann-Sofie

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 62 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | ftir_abs_3401 | *Not specified.* | MIR | 600–4000 cm-1 | 39 | 3401 |
| X2 | ftir_abs_3501 | *Not specified.* | MIR | 500–4000 cm-1 | 10 | 3501 |
| X3 | ftir_trans_3401 | *Not specified.* | MIR | 600–4000 cm-1 | 13 | 3401 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| export_scale | metadata | categorical | *Not specified.* | n=62, missing=0, classes=2, top A (×49) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Boglosa church door finishes. Measured source exports on separate native grids.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- XRF, FTIR, SEM-EDS and microscopy data from the project 'Boglösa church door', RAÄ-2025-0134 — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18350876/files/FTIR%20data%20and%20instrument%20report.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Retain acquisition groups and the original signal convention. Experimental settings are not independent reference assays.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Canosa, Elyse; Berg, Helena; Jagare, Kajsa; Hansson, Ann-Sofie (2026). XRF, FTIR, SEM-EDS and microscopy data from the project 'Boglösa church door', RAÄ-2025-0134. Version v1. https://doi.org/10.5281/zenodo.18350876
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
- **Content hash:** `9a3fec1ae7dfca78f3b5cde9c3a5763f21de2863b3237b63abf103af83f89b66`
- **Processing hash:** `58046ec4e7b9f606baaec91d2481707ad67e664b313b7bec33003b95fd6b029a` | **metadata hash:** `bedc3a4422caa1de50d2385e75cceca8b78dfc76c36c63898f4728b72018dba9`
