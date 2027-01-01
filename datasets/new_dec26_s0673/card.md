# Datasheet — Rodent identification

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Medicine and biology
- **Description:** NIR · Medicine and biology. 2 spectral block(s) in the reviewed conversion of S0673. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0673, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 559 sample(s), 1391 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | individual | *Not specified.* | VSWIR | 350–2500 nm | 83 | 2151 |
| X2 | repeated | *Not specified.* | VSWIR | 350–2500 nm | 1308 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Wavelength | metadata | text | *Not specified.* | *Not specified.* |
| ID | metadata | text | *Not specified.* | *Not specified.* |
| species | target | categorical | *Not specified.* | n=1391, missing=0, classes=6, — |
| sex | metadata | text | *Not specified.* | *Not specified.* |
| lem01 | metadata | text | *Not specified.* | *Not specified.* |
| ruf01 | metadata | text | *Not specified.* | *Not specified.* |
| oec01 | metadata | text | *Not specified.* | *Not specified.* |
| ruti01 | metadata | text | *Not specified.* | *Not specified.* |
| species01 | metadata | text | *Not specified.* | *Not specified.* |
| species007 | metadata | text | *Not specified.* | *Not specified.* |
| genus | metadata | text | *Not specified.* | *Not specified.* |
| myomic | metadata | text | *Not specified.* | *Not specified.* |
| microtus | metadata | text | *Not specified.* | *Not specified.* |
| myodes | metadata | text | *Not specified.* | *Not specified.* |
| body.mass..g. | target | numeric | g | n=1391, missing=1308, range —, mean *Not specified.* ± *Not specified.* |
| age_field | metadata | text | *Not specified.* | *Not specified.* |
| pregnant | metadata | text | *Not specified.* | *Not specified.* |
| date.of.capture | metadata | text | *Not specified.* | *Not specified.* |
| area | metadata | text | *Not specified.* | *Not specified.* |
| rep.stat | metadata | text | *Not specified.* | *Not specified.* |
| series | metadata | text | *Not specified.* | *Not specified.* |
| Group.1 | metadata | text | *Not specified.* | *Not specified.* |
| agr01 | metadata | text | *Not specified.* | *Not specified.* |
| fs | metadata | text | *Not specified.* | *Not specified.* |
| ls | metadata | text | *Not specified.* | *Not specified.* |
| sex01 | metadata | text | *Not specified.* | *Not specified.* |
| week | metadata | text | *Not specified.* | *Not specified.* |
| lem0lem | metadata | text | *Not specified.* | *Not specified.* |
| age | metadata | text | *Not specified.* | *Not specified.* |
| year | metadata | text | *Not specified.* | *Not specified.* |
| season | metadata | text | *Not specified.* | *Not specified.* |
| grid.id | metadata | text | *Not specified.* | *Not specified.* |
| habitat | metadata | text | *Not specified.* | *Not specified.* |
| sick | metadata | text | *Not specified.* | *Not specified.* |
| diet_rra_family_1 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_2 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_3 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_4 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_5 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_6 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_7 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_8 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_9 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_10 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_11 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_12 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_13 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_14 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_15 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_16 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_17 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_18 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_19 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_20 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_21 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_22 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_23 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_24 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_25 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_26 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_27 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_28 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_29 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_30 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_31 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_32 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_33 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_34 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_35 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_36 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_37 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_38 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_39 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_40 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_41 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_42 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_43 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_44 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_45 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_46 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_47 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_48 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_49 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_50 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_51 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_52 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_53 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_54 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_55 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_56 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_57 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_58 | metadata | numeric | *Not specified.* | *Not specified.* |
| diet_rra_family_59 | metadata | numeric | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- Rodent identification — kind `url`, access `manual`, license *Not specified.*: `https://doi.org/10.18710/9qkuiq`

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
- **Processing hash:** `68b899a78cecb9cff86850f7d88341ca31b7547013ca6bea55b9ad710c2822a0` | **metadata hash:** `61255ca126dc8dba6533d9af1a51693032c0c66cf7b8f7c47dd1a268ca1b8334`
