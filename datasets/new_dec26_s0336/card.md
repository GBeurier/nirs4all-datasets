# Datasheet — PP Additives NIR Hyperspectral Image

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers and microplastics
- **Description:** NIR · Polymers and microplastics. 1 spectral block(s) in the reviewed conversion of S0336. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0336, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; 41 sample(s), 41 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | FX17e | Specim FX17e | hyperspectral | 935.6–1720 nm | 41 | 224 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| PE | target | numeric | % | n=41, missing=0, range 0–100, mean 6.585 ± 16.64 |
| PP | target | numeric | % | n=41, missing=0, range 0–100, mean 83.1 ± 16.68 |
| TALC | target | numeric | % | n=41, missing=0, range 0–40, mean 7.659 ± 9.838 |
| B631C | target | numeric | % | n=41, missing=0, range 0–25, mean 2.659 ± 5.547 |
| capture | metadata | text | *Not specified.* | *Not specified.* |
| material_group | metadata | text | *Not specified.* | *Not specified.* |
| pixels | metadata | numeric | *Not specified.* | n=41, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| copies | metadata | numeric | *Not specified.* | n=41, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| mask | metadata | text | *Not specified.* | *Not specified.* |
| member | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- PP Additives NIR Hyperspectral Image — kind `url`, access `manual`, license *Not specified.*: `https://data.mendeley.com/datasets/2mwvhfn26w/1`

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
- **Processing hash:** `f6b9deec137097c7057af12b3a456ad3148129f6a562799e14612410f5bdab55` | **metadata hash:** `86419c66a6af2e569bfdefce888b6637ecb478211b7e191e22f4aade7e3b854e`
