# Datasheet — Huang liver cancer

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Medicine and biology
- **Description:** Raman · Medicine and biology. 1 spectral block(s) in the reviewed conversion of S0576. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0576, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 6000 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Raman | *Not specified.* | Raman | 0–888 none | 6000 | 889 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| partition | metadata | text | *Not specified.* | *Not specified.* |
| class_code | target | categorical | *Not specified.* | n=6000, missing=0, classes=2, — |
| source_row | metadata | numeric | *Not specified.* | *Not specified.* |
| extra_1 | metadata | numeric | *Not specified.* | *Not specified.* |
| extra_2 | metadata | numeric | *Not specified.* | *Not specified.* |
| extra_3 | metadata | numeric | *Not specified.* | *Not specified.* |
| source_block | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- Huang liver cancer — kind `url`, access `manual`, license *Not specified.*: `https://github.com/AzyroSH/CNN_liver-cancer_Raman`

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
- **Processing hash:** `d7ed4a4e1b719a3a007c42ee8183dee03ac080ac2f2424a8e424b02b4553bb98` | **metadata hash:** `12f844dc63161c13439457fa0a20a57990e1dbde01e86536b3899ef391d0a678`
