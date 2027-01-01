# Datasheet — JchemoData • forages2

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Agriculture and livestock
- **Description:** NIR · Agriculture and livestock. 1 spectral block(s) in the reviewed conversion of S0281. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0281, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 485 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | X | NiRSystem | NIR | 1100–2498 nm | 485 | 700 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| dm | target | numeric | *Not specified.* | n=485, missing=0, range 80.9–96.27, mean 92.1 ± 1.988 |
| ndf | target | numeric | *Not specified.* | n=485, missing=0, range 18.42–85.72, mean 50.74 ± 13.2 |
| typ | target | categorical | *Not specified.* | n=485, missing=0, classes=3, — |
| test | metadata | numeric | *Not specified.* | n=485, missing=0, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- JchemoData • forages2 — kind `url`, access `manual`, license *Not specified.*: `https://github.com/mlesnoff/JchemoData.jl/tree/main/data`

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
- **Processing hash:** `ec445ef207cb03534c754d1b529b35eadf857d46f632ee999dd18e4720715964` | **metadata hash:** `d18ff38306d0b9258924fe5db8411826793a41cd4237a671e42ae2092b636327`
