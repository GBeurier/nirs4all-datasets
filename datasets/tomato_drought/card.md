# Datasheet — Hyperspectral and Fluorescence Imaging Dataset of Solanum lycopersicum L. (cv. Moneymaker) Canopies Under drought

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Agriculture and livestock
- **Description:** NIR · Agriculture and livestock. 1 spectral block(s) in the reviewed conversion of S0691. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0691, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 80 sample(s), 11035 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | canopy | *Not specified.* | hyperspectral | 347.2–904 nm | 11035 | 480 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| date | metadata | categorical | *Not specified.* | *Not specified.* |
| clock | metadata | categorical | *Not specified.* | *Not specified.* |
| round_order | metadata | numeric | *Not specified.* | *Not specified.* |
| tray | metadata | categorical | *Not specified.* | *Not specified.* |
| plant | metadata | categorical | *Not specified.* | *Not specified.* |
| position | metadata | categorical | *Not specified.* | *Not specified.* |
| fluorescence_tray | metadata | categorical | *Not specified.* | *Not specified.* |
| qy_max | target | numeric | *Not specified.* | n=11035, missing=1584, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Hyperspectral and Fluorescence Imaging Dataset of Solanum lycopersicum L. (cv. Moneymaker) Canopies Under drought — kind `url`, access `open`, license *Not specified.*: `https://zenodo.org/records/15915150`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The source review covers a subset of the original material.; Additional reference data require separate access. They may be absent from the source download.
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
- **Processing hash:** `9b2946f93f3c27fa1d0e06902d73cf7cd2e2a95436c66f039fe109c251e4d69c` | **metadata hash:** `5ba1424804c9c4510c25f0394b6bf4fb49b751e63c2cbe98b9ec5916eacb10f3`
