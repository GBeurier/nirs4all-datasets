# Datasheet — Cellulose lacquer conservation samples

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Cellulose lacquer conservation samples. Measured source exports on separate native grids.
- **Keywords:** Polymers & manufactured materials, MIR
- **Contributor:** Canosa, Elyse; Bylund Melin, Charlotta

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 149 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | ftir_trans_3501 | *Not specified.* | MIR | 500–4000 cm-1 | 101 | 3501 |
| X2 | ftir_trans_3601 | *Not specified.* | MIR | 400–4000 cm-1 | 3 | 3601 |
| X3 | ftir_trans_3451 | *Not specified.* | MIR | 550–4000 cm-1 | 3 | 3451 |
| X4 | ftir_refl_3401 | *Not specified.* | MIR | 600–4000 cm-1 | 42 | 3401 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| export_scale | metadata | categorical | *Not specified.* | n=149, missing=0, classes=2, top %T (×107) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Cellulose lacquer conservation samples. Measured source exports on separate native grids.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Data for project "Cellulose nitrate lacquer on silver objects", RAÄ-2021-3131 — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/7355017/files/FTIR%20data.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Retain acquisition groups and the original signal convention. Experimental settings are not independent reference assays.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Canosa, Elyse; Bylund Melin, Charlotta (2024). Data for project "Cellulose nitrate lacquer on silver objects", RAÄ-2021-3131. Version v1. https://doi.org/10.5281/zenodo.7355017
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
- **Content hash:** `8893b4fc8ee00a4b9544cad4bd3b011977c2d557be4a21d2b49498073e31e735`
- **Processing hash:** `605533bf90512d716fb28647c18769cf7b2189230c941065cb33bc65cb22e3f3` | **metadata hash:** `3476780c875571d25c318d7a5bd61f535662faa68d09237579cd71cf03671afa`
