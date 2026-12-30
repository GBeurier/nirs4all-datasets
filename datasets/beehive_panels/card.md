# Datasheet — Hyperspectral images of the beehive panel from Slovenia

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Cultural heritage
- **Description:** NIR + MIR · Cultural heritage. 4 spectral block(s) in the reviewed conversion of S0311. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0311, NIR, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 4 sample(s), 4398 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 604–1663 (mean 1100).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | fx10 | *Not specified.* | hyperspectral | 397–1005 nm | 1663 | 448 |
| X2 | fx17 | *Not specified.* | hyperspectral | 935.6–1720 nm | 916 | 224 |
| X3 | mwir | *Not specified.* | hyperspectral | 1569–5958 nm | 1215 | 512 |
| X4 | swir | *Not specified.* | hyperspectral | 962.2–2545 nm | 604 | 288 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| scan_line | metadata | numeric | *Not specified.* | n=4398, missing=0, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Hyperspectral images of the beehive panel from Slovenia — kind `url`, access `open`, license *Not specified.*: `https://zenodo.org/records/4399186`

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
- **Tier:** private — Private material is not openly redistributable. Check access conditions with the original provider.
- **Redistribution rights:** No redistribution grant for the assembled material.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `*Not specified.*`
- **Processing hash:** `1b14b5fc14b3c2dcdf22a973cd97d989f004f4bced7882d28850a661be19ec79` | **metadata hash:** `5524df281087aa73033fa6275043285125c2810946aa1a0545003dafa70918c8`
