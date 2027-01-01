# Datasheet — Code and Data for the publication on "Spectroscopic Analysis; a machine learning workflow for raw food classification in a future industry"

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food and beverages
- **Description:** MIR · Food and beverages. 1 spectral block(s) in the reviewed conversion of S0480. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0480, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 2055 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | X | JASCO FTIR-6200 | MIR | 0–3735 index | 2055 | 3736 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| food | target | categorical | *Not specified.* | n=2055, missing=0, classes=7, — |
| native_split | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- Code and Data for the publication on "Spectroscopic Analysis; a machine learning workflow for raw food classification in a future industry" — kind `url`, access `manual`, license *Not specified.*: `https://zenodo.org/records/3240419`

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
- **Processing hash:** `5fc003e1216dc285a94b211a1681f3f7241426fde2252f786637c9cc4dd2dc33` | **metadata hash:** `b0c84f50b904821a4fa4c22ed58ec0d9b36c336d937854fe45d0e64c151220ac`
