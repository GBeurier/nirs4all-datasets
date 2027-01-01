# Datasheet — Philpot_soil-drying-time-series

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** NIR · Soil science. 2 spectral block(s) in the reviewed conversion of S0320. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0320, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 4 sample(s), 771 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 116–257 (mean 192.8).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | soil_001 | FieldSpec 4 | VSWIR | 350–2499 nm | 210 | 2150 |
| X2 | soil_002 | FieldSpec 4 | VSWIR | 350–2500 nm | 561 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| source_column | metadata | numeric | *Not specified.* | n=771, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| total_mass_g | target | numeric | g | n=771, missing=331, range 355.9–405.3, mean 374.4 ± 13.33 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Philpot_soil-drying-time-series — kind `url`, access `open`, license *Not specified.*: `https://data.mendeley.com/datasets/s8bnnvhnvp/2`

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
- **Processing hash:** `1dd4be9ca0140f010dfb4d842c2232eb4f0805e04687c5f0217b9325afcdadf0` | **metadata hash:** `c924b8cbf12625ceb8f30c49a7f6a4fc6f474524a9d1700227eb27b382481662`
