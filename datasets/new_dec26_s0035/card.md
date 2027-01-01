# Datasheet — Oregano and herb authentication

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food and beverages
- **Description:** NIR · Food and beverages. 1 spectral block(s) in the reviewed conversion of S0035. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0035, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 233 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | X | Nicolet 6700 | NIR | 4000–8998 cm-1 | 233 | 649 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Name | metadata | text | *Not specified.* | *Not specified.* |
| Class | metadata | text | *Not specified.* | *Not specified.* |
| source_set | metadata | text | *Not specified.* | *Not specified.* |
| group_id | metadata | text | *Not specified.* | *Not specified.* |
| duplicate_test_export | metadata | numeric | *Not specified.* | n=233, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| identity_label | target | categorical | *Not specified.* | n=233, missing=114, classes=2, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- Oregano and herb authentication — kind `url`, access `manual`, license *Not specified.*: `https://github.com/mlesnoff/JchemoData.jl`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** *Not specified.*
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
- **Processing hash:** `6e85265ea2e451114f39797e6d02a08a923ac39a8eea79764e0c413dd5fcaaa2` | **metadata hash:** `4f4d3052a943ccb8f60ddfcb33872241f753fbb7f36b3ae72a7c0acd9584f624`
