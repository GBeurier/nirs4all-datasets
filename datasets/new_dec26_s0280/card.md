# Datasheet — JchemoData • cassav

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Agriculture and livestock
- **Description:** NIR · Agriculture and livestock. 1 spectral block(s) in the reviewed conversion of S0280. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0280, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; 280 sample(s), 280 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | S0280 | FOSS NiRSystem | NIR | 400–2498 nm | 280 | 1050 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| instrument | metadata | text | *Not specified.* | *Not specified.* |
| r_row_name | metadata | text | *Not specified.* | *Not specified.* |
| year | metadata | numeric | *Not specified.* | n=280, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| tbc | target | numeric | µg/g | n=280, missing=0, range 0.001–15.44, mean 6.436 ± 3.503 |
| split_original | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- JchemoData • cassav — kind `url`, access `manual`, license *Not specified.*: `https://github.com/mlesnoff/JchemoData.jl/tree/main/data`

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
- **Processing hash:** `9732660f78d3b12c09f4bec3be92d884162505ac9cf725b01c781fc0f24d182e` | **metadata hash:** `b219a7aed51d64115b4d8242635d0d550e55d03d67f3d1b7fdca5cd294670787`
