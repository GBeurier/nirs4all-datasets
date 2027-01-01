# Datasheet — Data from Riotinto rocks (VNIR and TG)

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Geology and minerals
- **Description:** NIR · Geology and minerals. 1 spectral block(s) in the reviewed conversion of S0684. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0684, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 32 sample(s), 64 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 2–2 (mean 2).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | rocks | *Not specified.* | VSWIR | 320–2550 nm | 64 | 1116 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| site | metadata | categorical | *Not specified.* | n=64, missing=0, classes=4, — |
| preparation | target | categorical | *Not specified.* | n=64, missing=0, classes=2, — |
| illite | target | numeric | % | n=64, missing=22, range 0–100, mean 68.22 ± 30.54 |
| smectite | target | numeric | % | n=64, missing=26, range 0–7.8, mean 1.295 ± 2.276 |
| kaolinite | target | numeric | % | n=64, missing=30, range 1.2–100, mean 29.77 ± 27.9 |
| chlorite | target | numeric | % | n=64, missing=50, range 0–95, mean 20.66 ± 32.58 |
| vermiculite | target | numeric | % | n=64, missing=36, range 0–12.1, mean 2.007 ± 3.797 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Data from Riotinto rocks (VNIR and TG) — kind `url`, access `open`, license *Not specified.*: `https://data.mendeley.com/datasets/kgr57wrrgc/2`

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
- **Processing hash:** `24f1b8b1b7e0010e774dd4fd224ab298484a39198d250d929b82ed0e2f0e74fd` | **metadata hash:** `27f02eba198b2ef574062ff3dccde5b335dc34263072897aa04a809402fc799a`
