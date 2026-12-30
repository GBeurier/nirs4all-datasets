# Datasheet — Chitin membranes with and without laccase

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Two DPT profiles, one for each treatment. Native grid and ordinate values preserved.
- **Keywords:** Polymers & manufactured materials, MIR
- **Contributor:** Wysokowski, Marcin

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 2 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | ftir | *Not specified.* | MIR | 599.4–5998 cm-1 | 2 | 3072 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| treatment | target | categorical | *Not specified.* | n=2, missing=0, classes=2, top Chit-LAC (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Two DPT profiles, one for each treatment. Native grid and ordinate values preserved.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- FTIR Microscopy data — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15012049/files/Chit-LAC.dpt?download=1`
- FTIR Microscopy data — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15012049/files/Chit.dpt?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** No replication. The DPT exports lack a definitive ordinate label.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Wysokowski, Marcin (2024). FTIR Microscopy data. Version v1. https://doi.org/10.5281/zenodo.15012049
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
- **Content hash:** `25e7efadf92cb339637a4b77b35656085d6ad4a8e452f0c36d530bc72ecd6f88`
- **Processing hash:** `c9111f00d1f2cc2877e2f521f50602e8785d6887f0fd2f43300f7362c658299a` | **metadata hash:** `6459cd6780597e6d2c75c3088b0a182acdc264b43f42b08af5566de9ce419b29`
