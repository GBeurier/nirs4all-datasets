# Datasheet — Interest of phenomic prediction as an alternative to genomic prediction in grapevine - data and R scripts - Data INRAE

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Agriculture and livestock
- **Description:** NIR · Agriculture and livestock. 8 spectral block(s) in the reviewed conversion of S0337. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0337, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; *Not specified.* sample(s), 30197 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | diallel_leaves_2020.zip | ASD FieldSpec | NIR | 350–2500 nm | 5543 | 2151 |
| X2 | p279_wood_2020.zip | ASD FieldSpec | NIR | 350–2500 nm | 1896 | 2151 |
| X3 | diallel_wood_2021.zip | ASD FieldSpec | NIR | 350–2500 nm | 5466 | 2151 |
| X4 | diallel_leaves_2021.zip | ASD FieldSpec | NIR | 350–2500 nm | 5929 | 2151 |
| X5 | p279_leaves_2021.zip | ASD FieldSpec | NIR | 350–2500 nm | 1720 | 2151 |
| X6 | p279_leaves_2020.zip | ASD FieldSpec | NIR | 350–2500 nm | 1836 | 2151 |
| X7 | p279_wood_2021.zip | ASD FieldSpec | NIR | 350–2500 nm | 1806 | 2151 |
| X8 | diallel_wood_2020_all.zip | ASD FieldSpec | NIR | 350–2500 nm | 6001 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| asd_member | metadata | text | *Not specified.* | *Not specified.* |
| folder | metadata | text | *Not specified.* | *Not specified.* |
| scan | metadata | numeric | *Not specified.* | *Not specified.* |
| Bloc | metadata | text | *Not specified.* | *Not specified.* |
| Rang | metadata | text | *Not specified.* | *Not specified.* |
| Plac | metadata | text | *Not specified.* | *Not specified.* |
| replicate | metadata | text | *Not specified.* | *Not specified.* |
| worksheet | metadata | text | *Not specified.* | *Not specified.* |
| population | metadata | text | *Not specified.* | *Not specified.* |
| genotype | target | categorical | *Not specified.* | *Not specified.* |
| campaign | metadata | text | *Not specified.* | *Not specified.* |
| group_id | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- Interest of phenomic prediction as an alternative to genomic prediction in grapevine - data and R scripts - Data INRAE — kind `url`, access `open`, license *Not specified.*: `https://entrepot.recherche.data.gouv.fr/dataset.xhtml?persistentId=doi%3A10.15454%2FBICRFX`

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
- **Processing hash:** `0c243a5c83b2fb3d3703c096ec6c23440be53e525e2fe966ecc7e57793120e56` | **metadata hash:** `0dc51808c6b0d05dadceda78284c7c81f4408313d26dd0e395bae58fc40f164c`
