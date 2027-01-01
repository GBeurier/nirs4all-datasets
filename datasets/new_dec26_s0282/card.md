# Datasheet — JchemoData • grapes

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food and beverages
- **Description:** NIR · Food and beverages. 1 spectral block(s) in the reviewed conversion of S0282. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0282, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 250 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | X | MMS1 | NIR | 303.4–1147 nm | 250 | 256 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| unverified_position_id | metadata | text | *Not specified.* | *Not specified.* |
| unverified_position_y | metadata | numeric | *Not specified.* | n=250, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| unverified_position_lab | metadata | text | *Not specified.* | *Not specified.* |
| unverified_position_variety | metadata | text | *Not specified.* | *Not specified.* |
| unverified_position_date | metadata | text | *Not specified.* | *Not specified.* |
| unverified_position_test | metadata | numeric | *Not specified.* | n=250, missing=0, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- JchemoData • grapes — kind `url`, access `manual`, license *Not specified.*: `https://github.com/mlesnoff/JchemoData.jl/tree/main/data`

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
- **Processing hash:** `25fe321830427a061156ba0c9d68c91a3df3e7e751ed0a7ab38bd803e7d8a201` | **metadata hash:** `e322f2554017d025e70e1f2154ceebb8c124fbceb177cb1f3bea613c4af5cab5`
