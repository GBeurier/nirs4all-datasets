# Datasheet — Kristianopel church samples

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Kristianopel church samples. Measured source exports on separate native grids.
- **Keywords:** Polymers & manufactured materials, MIR
- **Contributor:** Canosa, Elyse

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 7 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | ftir_abs_3451 | *Not specified.* | MIR | 550–4000 cm-1 | 7 | 3451 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| export_scale | metadata | categorical | *Not specified.* | n=7, missing=0, classes=1, top A (×7) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Kristianopel church samples. Measured source exports on separate native grids.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Data from the project "Pink coloring on the walls of Kristianopels kyrka", RAÄ-2024-1941 — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14754940/files/FTIR%20data.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Retain acquisition groups and the original signal convention. Experimental settings are not independent reference assays.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 0 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Canosa, Elyse (2025). Data from the project "Pink coloring on the walls of Kristianopels kyrka", RAÄ-2024-1941. Version v1. https://doi.org/10.5281/zenodo.14754940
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
- **Content hash:** `59c2f2d673ba2b040dda1ee75691990f3a6d20d6b450f5f81984b7e009171bd1`
- **Processing hash:** `4ffac37bf3c58479f9021a628300189d695b181540efcafb820f262416f5f78e` | **metadata hash:** `aadfc92341595c7be5fe07ba21a71ce2cb831b119be6b731ba705571d960b23d`
