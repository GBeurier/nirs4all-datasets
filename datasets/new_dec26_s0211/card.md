# Datasheet — GitHub - autonomybot/Near-Infrared-Dataset · GitHub

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Materials and textiles
- **Description:** NIR · Materials and textiles. 3 spectral block(s) in the reviewed conversion of S0211. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0211, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 55 sample(s), 48708 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | spectrum | *Not specified.* | NIR | 740–1070 nm | 16236 | 331 |
| X2 | wr_raw | *Not specified.* | NIR | 740–1070 nm | 16236 | 331 |
| X3 | sample_raw | *Not specified.* | NIR | 740–1070 nm | 16236 | 331 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| id | metadata | numeric | *Not specified.* | *Not specified.* |
| ID | metadata | numeric | *Not specified.* | *Not specified.* |
| hardness | metadata | numeric | *Not specified.* | *Not specified.* |
| label | metadata | numeric | *Not specified.* | *Not specified.* |
| temperature | metadata | numeric | *Not specified.* | *Not specified.* |
| outlier | metadata | text | *Not specified.* | *Not specified.* |
| material | target | categorical | *Not specified.* | n=48708, missing=32472, classes=6, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- GitHub - autonomybot/Near-Infrared-Dataset · GitHub — kind `url`, access `manual`, license *Not specified.*: `https://github.com/autonomybot/Near-Infrared-Dataset`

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
- **Processing hash:** `74de7fe86dc941cfadc45c7808285b4db59c1bcb2714d16af6f9ee6f1fcb113e` | **metadata hash:** `5e0a5019efd10c7065272a9527aac386fc14fc3618b1aa7eae6170a1870118a5`
