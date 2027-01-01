# Datasheet — Scots pine wood powder

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plants and forests
- **Description:** NIR · Plants and forests. 1 spectral block(s) in the reviewed conversion of S0324. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0324, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 1114 sample(s), 1245 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | FT-NIR | *Not specified.* | NIR | 4000–1e+04 cm-1 | 1245 | 3001 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| ID | metadata | text | *Not specified.* | *Not specified.* |
| GCU | target | categorical | *Not specified.* | n=1245, missing=0, classes=14, — |
| Country | target | categorical | *Not specified.* | n=1245, missing=0, classes=13, — |
| Species | metadata | text | *Not specified.* | *Not specified.* |
| sample_type | metadata | text | *Not specified.* | *Not specified.* |
| NIRS_id | metadata | numeric | *Not specified.* | *Not specified.* |
| NIRS_date | metadata | text | *Not specified.* | *Not specified.* |
| Project | metadata | text | *Not specified.* | *Not specified.* |
| Remarks | metadata | text | *Not specified.* | *Not specified.* |
| dataset | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- Scots pine wood powder — kind `url`, access `open`, license *Not specified.*: `https://entrepot.recherche.data.gouv.fr/dataset.xhtml?persistentId=doi%3A10.57745%2FJ2OJPN`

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
- **Processing hash:** `49e4631d7b27e2005ac02eb15ac5bb284831d6c57d4db41c53cd637ccd842926` | **metadata hash:** `9debc1e3472066ebc4e69ce722f2656da5afe19a8409032700032e1786f831a9`
