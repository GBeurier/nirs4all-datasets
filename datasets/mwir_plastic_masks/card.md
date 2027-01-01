# Datasheet — MWIR-4-Plastic

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers and microplastics
- **Description:** NIR + MIR · Polymers and microplastics. 2 spectral block(s) in the reviewed conversion of S0303. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0303, NIR, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 11 sample(s), 22 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | FX50 | *Not specified.* | hyperspectral | 2708–5279 nm | 11 | 308 |
| X2 | FENIX | *Not specified.* | hyperspectral | 378.2–2502 nm | 11 | 450 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| pixel_count | metadata | numeric | *Not specified.* | n=11, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| polymer | target | categorical | *Not specified.* | n=11, missing=0, classes=4, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- MWIR-4-Plastic — kind `url`, access `open`, license *Not specified.*: `https://zenodo.org/records/22142947`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The source review covers a subset of the original material.
- **Curated views:** *Not specified.*. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** *Not specified.*
- **Access policy:** Consult the original provider for its terms. The local conversion is restricted.

### Related publications

- *No related publication.*

## Distribution

- **License:** LicenseRef-LocalOnly
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** No redistribution grant for the assembled material.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `*Not specified.*`
- **Processing hash:** `b3bd8f65e2efadc142c8095e379d01c6f83197bba7b26a2e2c791fd2e1df9fe9` | **metadata hash:** `ece38db0223d2d5a445eb1c67ed62b026df0132a0a18fb64aeec564466617280`
