# Datasheet — Chemometrics Challenge 2018 protein

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Agriculture and livestock
- **Description:** NIR · Agriculture and livestock. 2 spectral block(s) in the reviewed conversion of S0010. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0010, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; *Not specified.* sample(s), 4337 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | cal | *Not specified.* | NIR | 1120–2478 nm | 3908 | 680 |
| X2 | val | *Not specified.* | NIR | 1120–2478 nm | 429 | 680 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| partition | metadata | text | *Not specified.* | *Not specified.* |
| protein | target | numeric | *Not specified.* | n=4337, missing=429, range 3.061–76.6, mean 31.25 ± 20.04 |
| split_group | metadata | numeric | *Not specified.* | *Not specified.* |
| profile_across_views | metadata | numeric | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- Chemometrics Challenge 2018 protein — kind `url`, access `manual`, license *Not specified.*: `https://github.com/mlesnoff/JchemoData.jl`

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
- **Processing hash:** `7dccb4af7fc9edd1c9bffb0bf89e15602cef1c6b5c57b72e7a560055a28d4a6a` | **metadata hash:** `1a333f3dcf770d4f00c1b1e8991ebb65011ed02eb825641853aa80d84b2bc34c`
