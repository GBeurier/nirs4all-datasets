# Datasheet — Kiruna altarpiece and references

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Kiruna altarpiece and references. Measured source exports on separate native grids.
- **Keywords:** Polymers & manufactured materials, MIR
- **Contributor:** Canosa, Elyse; Hinrichs Degerblad, Kathrin

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 7 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | ftir_abs_3401 | *Not specified.* | MIR | 600–4000 cm-1 | 7 | 3401 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| export_scale | metadata | categorical | *Not specified.* | n=7, missing=0, classes=1, top A (×7) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Kiruna altarpiece and references. Measured source exports on separate native grids.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- FORS, FTIR, SEM-EDS and microscopy data from the project "Moving of the alter painting in Kiruna church", project identifier RAÄ-2023-2199 — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18432054/files/FTIR%20data.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Retain acquisition groups and the original signal convention. Experimental settings are not independent reference assays.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 0 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Canosa, Elyse; Hinrichs Degerblad, Kathrin (2026). FORS, FTIR, SEM-EDS and microscopy data from the project "Moving of the alter painting in Kiruna church", project identifier RAÄ-2023-2199. Version v1. https://doi.org/10.5281/zenodo.18432054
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
- **Content hash:** `fed5d57bcb83bdc11d54d5e22cbc05a54176c5f7e60c22aa363cfe21063b2d39`
- **Processing hash:** `2f9ff1f11046fe6a72b535d22a79aa6d765a93a960dd76652d3b7b136fa6bddf` | **metadata hash:** `2f12c2eb9395909f9a5519c8088ee2ae0091f539588ef9113a5a8d21173666e9`
