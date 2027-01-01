# Datasheet — Normalized Raman spectra dataset of toxic cyanobacteria: train/validation and unseen samples

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Microbiology and bioprocessing
- **Description:** Raman · Microbiology and bioprocessing. 2 spectral block(s) in the reviewed conversion of S0160. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0160, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 308 sample(s), 45929 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | X1 | *Not specified.* | Raman | 935–1575 none | 38751 | 641 |
| X2 | X2 | *Not specified.* | Raman | 935–1575 none | 7178 | 641 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| X | metadata | numeric | *Not specified.* | *Not specified.* |
| Y | metadata | numeric | *Not specified.* | *Not specified.* |
| name | metadata | text | *Not specified.* | *Not specified.* |
| date | metadata | numeric | *Not specified.* | *Not specified.* |
| t_exp | metadata | text | *Not specified.* | *Not specified.* |
| medium | metadata | text | *Not specified.* | *Not specified.* |
| especie | target | categorical | *Not specified.* | n=45929, missing=0, classes=4, — |
| partition | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- Normalized Raman spectra dataset of toxic cyanobacteria: train/validation and unseen samples — kind `url`, access `manual`, license *Not specified.*: `https://zenodo.org/records/14524676`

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
- **Processing hash:** `18b21cbda1872d4441cfa4d29c8e1076d7e2cd0d5bcaea415ad2df58e6458176` | **metadata hash:** `e46018b3f6e94050c91902c6db1260ab26ef5ec349f6fb7370b8fa0dcb8a37c1`
