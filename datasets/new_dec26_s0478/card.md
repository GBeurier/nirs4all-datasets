# Datasheet — PCUK2023 FTIR Prostate TMA Dataset

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Medicine and biology
- **Description:** MIR · Medicine and biology. 1 spectral block(s) in the reviewed conversion of S0478. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0478, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; 1045 sample(s), 1045 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | S0478 | *Not specified.* | MIR | 949.1–3800 cm-1 | 1045 | 1479 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| slide | metadata | text | *Not specified.* | *Not specified.* |
| patient_group | metadata | text | *Not specified.* | *Not specified.* |
| valid_pixels | metadata | text | *Not specified.* | *Not specified.* |
| mask_differences | metadata | text | *Not specified.* | *Not specified.* |
| nonfinite_pixels_bands | metadata | text | *Not specified.* | *Not specified.* |
| t_or_n | target | categorical | *Not specified.* | n=1045, missing=0, classes=2, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- PCUK2023 FTIR Prostate TMA Dataset — kind `url`, access `manual`, license *Not specified.*: `https://zenodo.org/records/18671069`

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
- **Tier:** private — Private material is not openly redistributable. Check access conditions with the original provider.
- **Redistribution rights:** No redistribution grant for the assembled material.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `*Not specified.*`
- **Processing hash:** `fdc0437c2547a48cc966284e925a087a66807136131ff21ad01ff7fc95dfc3a6` | **metadata hash:** `808053ac5ec3ac9bc0e70fe8e44f58c08ccf5fa61bc707e68e6f2555a85fb39c`
