# Datasheet — HyRANK Hyperion scenes

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Remote sensing
- **Description:** NIR · Remote sensing. 1 spectral block(s) in the reviewed conversion of S0269. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0269, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 2 sample(s), 26 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 12–14 (mean 13).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | hyperion | Hyperion | hyperspectral | 1–176 index | 26 | 176 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| pixels | metadata | numeric | *Not specified.* | n=26, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| land_cover_code | target | categorical | *Not specified.* | n=26, missing=0, classes=14, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- HyRANK Hyperion scenes — kind `url`, access `open`, license *Not specified.*: `https://zenodo.org/records/1222202`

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
- **Processing hash:** `001ec4e73ad4e999aedb5f7b089248de85fdd8c89d3157c163aa648864f3509e` | **metadata hash:** `b7b464c7c6038f59b5dac9beadfe2f2e642f49654b6d63c007d6ccf7b8a0c57d`
