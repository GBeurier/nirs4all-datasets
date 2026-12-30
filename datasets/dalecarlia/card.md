# Datasheet — Dalecarlia door finishes

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Dalecarlia door finishes. Measured source exports on separate native grids.
- **Keywords:** Polymers & manufactured materials, MIR
- **Contributor:** Canosa, Elyse

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 18 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | ftir_abs_3501 | Spectrum One | MIR | 500–4000 cm-1 | 18 | 3501 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| export_scale | metadata | categorical | *Not specified.* | n=18, missing=0, classes=1, top A (×18) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Dalecarlia door finishes. Measured source exports on separate native grids.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Microscopy, XRF and FTIR data from the project Medieval timber houses in Dalarna, project code RAÄ-2025-1685 — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18430797/files/FTIR%20data.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Retain acquisition groups and the original signal convention. Experimental settings are not independent reference assays.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 0 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Canosa, Elyse (2026). Microscopy, XRF and FTIR data from the project Medieval timber houses in Dalarna, project code RAÄ-2025-1685. Version v1. https://doi.org/10.5281/zenodo.18430797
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
- **Content hash:** `ba269397f7c4fffebcc231462f5c1381c4b536e4360ee000961083dfdebca822`
- **Processing hash:** `c8c19af42b4989099df69d59abab3ef69a9484d400bf10f97fa75d0e2bf734ce` | **metadata hash:** `8281339a3e251141869d8240e052ea7cb34f8a01309b8b69210b28c50d2bd923`
