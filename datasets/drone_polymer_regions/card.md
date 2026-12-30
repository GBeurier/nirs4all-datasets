# Datasheet — SWIR hyperspectral data cubes for plastics detection in the environment

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers and microplastics
- **Description:** NIR · Polymers and microplastics. 1 spectral block(s) in the reviewed conversion of S0218. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0218, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 5 sample(s), 28 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 3–10 (mean 5.6).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | drone | *Not specified.* | NIR | 940–1670 nm | 28 | 63 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| scene | metadata | categorical | *Not specified.* | n=28, missing=0, classes=8, — |
| pixels | metadata | numeric | *Not specified.* | n=28, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| polymer | target | categorical | *Not specified.* | n=28, missing=0, classes=5, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- SWIR hyperspectral data cubes for plastics detection in the environment — kind `url`, access `open`, license *Not specified.*: `https://data.mendeley.com/datasets/nmpjzrky3r/1`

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
- **Tier:** private — Private material is not openly redistributable. Check access conditions with the original provider.
- **Redistribution rights:** No redistribution grant for the assembled material.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `*Not specified.*`
- **Processing hash:** `7e0f66ece9774aa3daa3b67bb1be46f66b9bb0c52b0023618ca54de999c21843` | **metadata hash:** `4b30630f0eed47ff28645e4e2eca0dbd0631293a6137cb8f9336b90d094af1e0`
