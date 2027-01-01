# Datasheet — SWIR hyperspectral data cubes for plastics detection in the environment

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers and microplastics
- **Description:** NIR · Polymers and microplastics. 1 spectral block(s) in the reviewed conversion of S0212. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0212, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 4 sample(s), 16 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 3–5 (mean 4).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | context | *Not specified.* | NIR | 940–1670 nm | 16 | 63 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| scene | metadata | categorical | *Not specified.* | n=16, missing=0, classes=5, — |
| mask_file | metadata | categorical | *Not specified.* | n=16, missing=0, classes=10, — |
| mask_role | target | categorical | *Not specified.* | n=16, missing=0, classes=4, — |
| pixels | metadata | numeric | *Not specified.* | n=16, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| edge_1680_nm_dn | metadata | numeric | *Not specified.* | n=16, missing=3, range —, mean *Not specified.* ± *Not specified.* |
| edge_1690_nm_dn | metadata | numeric | *Not specified.* | n=16, missing=3, range —, mean *Not specified.* ± *Not specified.* |
| edge_1700_nm_dn | metadata | numeric | *Not specified.* | n=16, missing=12, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- SWIR hyperspectral data cubes for plastics detection in the environment — kind `url`, access `open`, license *Not specified.*: `https://data.mendeley.com/datasets/y8cvcs8tt5/1`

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
- **Processing hash:** `da628660038c11434d66869aa8f601100c760f4a9c56ddb4a7904ec080130ff0` | **metadata hash:** `5b6b8cc794582e98a6908a986db0097e32db743df9a02dfdaed21285699268b4`
