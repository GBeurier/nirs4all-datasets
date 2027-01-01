# Datasheet — Chemometrics Challenge 2021 °Brix

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food and beverages
- **Description:** NIR · Food and beverages. 3 spectral block(s) in the reviewed conversion of S0011. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0011, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 2304 sample(s), 3774 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–7 (mean 1.638).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | CALSET | *Not specified.* | NIR | 0–255 index | 1066 | 256 |
| X2 | STD_SETS | *Not specified.* | NIR | 0–255 index | 1715 | 256 |
| X3 | VALSET | *Not specified.* | NIR | 0–255 index | 993 | 256 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| instrument | metadata | text | *Not specified.* | *Not specified.* |
| source_sample | metadata | text | *Not specified.* | *Not specified.* |
| partition | metadata | text | *Not specified.* | *Not specified.* |
| brix | target | numeric | °Brix | n=3774, missing=2708, range 8.9–18.3, mean 13.1 ± 1.739 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- Chemometrics Challenge 2021 °Brix — kind `url`, access `manual`, license *Not specified.*: `https://github.com/mlesnoff/JchemoData.jl`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The source review covers a subset of the original material.; External evaluation references are reserved for the evaluator.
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
- **Processing hash:** `f9773fd5ef548d859bb01ec4b0e42a2e1f141cbca0f6bf75ba662b4ed530462a` | **metadata hash:** `1578a2144ef5422cc62ba02e87c5f3f8e3c4daacc87b5350fb6d766267c0d4d4`
