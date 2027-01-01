# Datasheet — Leaf-level hyperspectral estimation of foliar nitrogen and phosphorus concentrations in wheat under controlled nutrient supply

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Agriculture and livestock
- **Description:** NIR · Agriculture and livestock. 1 spectral block(s) in the reviewed conversion of S0666. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0666, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 26 sample(s), 78 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 3–3 (mean 3).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | leaf | *Not specified.* | VSWIR | 350–2500 nm | 78 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| log_number | metadata | numeric | *Not specified.* | n=78, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| field_block | metadata | categorical | *Not specified.* | n=78, missing=0, classes=2, — |
| reading | metadata | categorical | *Not specified.* | n=78, missing=0, classes=78, — |
| treatment | metadata | categorical | *Not specified.* | n=78, missing=0, classes=13, — |
| campaign | metadata | categorical | *Not specified.* | n=78, missing=0, classes=1, — |
| nutrient_treatment | target | categorical | *Not specified.* | n=78, missing=0, classes=13, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Leaf-level hyperspectral estimation of foliar nitrogen and phosphorus concentrations in wheat under controlled nutrient supply — kind `url`, access `open`, license *Not specified.*: `https://zenodo.org/records/21989265`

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
- **Processing hash:** `a91154068fc20248c897e5c27729cbcba3d72f05f6e22fbd5f0df31f384f4e95` | **metadata hash:** `207c79e68c7037aebf458fd63c34d22af8767c9d46c24e88f05798a7326b83af`
