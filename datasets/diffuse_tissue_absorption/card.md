# Datasheet — Muscle and adipose tissue in adults

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Medicine and biology
- **Description:** NIR · Medicine and biology. 2 spectral block(s) in the reviewed conversion of S0678. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0678, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 102 sample(s), 612 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 3–3 (mean 3).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | mua_1 | *Not specified.* | VSWIR | 600–990 nm | 306 | 40 |
| X2 | mua_2 | *Not specified.* | VSWIR | 950–1100 nm | 306 | 16 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| subject_group | metadata | categorical | *Not specified.* | n=102, missing=0, classes=26, — |
| position | metadata | categorical | *Not specified.* | n=102, missing=0, classes=4, — |
| sat_mm | target | numeric | mm | n=102, missing=33, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Muscle and adipose tissue in adults — kind `url`, access `manual`, license *Not specified.*: `https://zenodo.org/records/21416105`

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
- **Processing hash:** `5716eb61574f60c0955325cfc8737956e3009d1244d245f2f40d3602be7f274a` | **metadata hash:** `27deef81683d24b430101354904fdadfe88a940ddd9416fa1abf8fe5ff0f28f3`
