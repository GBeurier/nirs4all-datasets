# Datasheet — GitHub - danikagupta/DeepTextile · GitHub

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Materials and textiles
- **Description:** NIR · Materials and textiles. 1 spectral block(s) in the reviewed conversion of S0238. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0238, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 5 sample(s), 10499 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | group_5_10_10 | Specim FX17 | hyperspectral | 0–223 index | 10499 | 224 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| i | metadata | numeric | *Not specified.* | *Not specified.* |
| j | metadata | numeric | *Not specified.* | *Not specified.* |
| fab_name | metadata | text | *Not specified.* | *Not specified.* |
| fab_id | metadata | numeric | *Not specified.* | *Not specified.* |
| start | metadata | numeric | *Not specified.* | *Not specified.* |
| end | metadata | numeric | *Not specified.* | *Not specified.* |
| export | metadata | text | *Not specified.* | *Not specified.* |
| fabric_class | target | categorical | *Not specified.* | n=10499, missing=0, classes=5, — |
| blend_ratio | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- GitHub - danikagupta/DeepTextile · GitHub — kind `url`, access `manual`, license *Not specified.*: `https://github.com/danikagupta/DeepTextile`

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
- **Processing hash:** `99eaeb00d42e1ce4c5b5af11056c1d9a754d76efab2850033213ee9cf4fc20bc` | **metadata hash:** `daee544165dba380c603461900ae798af3b36715a0b58a6fd0e5faf917221b51`
