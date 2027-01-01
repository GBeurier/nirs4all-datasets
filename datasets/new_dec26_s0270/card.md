# Datasheet — I+NIR-SC-UFES: a multimodal image and Near-Infrared (NIR) spectroscopy dataset for skin cancer

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Medicine and biology
- **Description:** NIR · Medicine and biology. 1 spectral block(s) in the reviewed conversion of S0270. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0270, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 774 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | clinical_csv | *Not specified.* | NIR | 908.1–1676 nm | 774 | 125 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| diagnosis | target | categorical | *Not specified.* | n=774, missing=0, classes=6, — |
| label | target | categorical | *Not specified.* | n=774, missing=0, classes=2, — |
| image_group | metadata | numeric | *Not specified.* | n=774, missing=0, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- I+NIR-SC-UFES: a multimodal image and Near-Infrared (NIR) spectroscopy dataset for skin cancer — kind `url`, access `open`, license *Not specified.*: `https://data.mendeley.com/datasets/fttnv8x2t5/1`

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
- **Processing hash:** `11bc4cbc53b06332dfc920b6d39f455c84874462fca090d0bcfb9e74bf4be7e7` | **metadata hash:** `cd2a0fc2ad74ae5eaf8d4aa63f41f4c3d7ca78dc254d29a20e9f1e5863700a8d`
