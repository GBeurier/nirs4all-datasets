# Datasheet — A Proximal Near-Infrared Hyperspectral Imaging Dataset of Cryptogamic Communities

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plants and forests
- **Description:** NIR · Plants and forests. 1 spectral block(s) in the reviewed conversion of S0230. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0230, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 29 sample(s), 47 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–4 (mean 1.621).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | roi | FX17e | NIR | 900–1696 nm | 47 | 224 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| cube_index | metadata | numeric | *Not specified.* | n=47, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| roi_pixels | metadata | numeric | *Not specified.* | n=47, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| cover_class | target | categorical | *Not specified.* | n=47, missing=0, classes=4, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- A Proximal Near-Infrared Hyperspectral Imaging Dataset of Cryptogamic Communities — kind `url`, access `open`, license *Not specified.*: `https://data.mendeley.com/datasets/p6pjkjpvxw/1`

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
- **Processing hash:** `f8207285a0f996ab4f84940ee08e55c1de74a5a191a10b74cdc8f7495a8e7f01` | **metadata hash:** `a27cb3b5913285d2140f682a63435acc7f0895bf4dd9d72925e5f0d9d304c86a`
