# Datasheet — An Extensive SWIR Hyperspectral Dataset of Porous Stones with Moisture Maps at Varying Saturation Levels

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Materials and textiles
- **Description:** NIR · Materials and textiles. 1 spectral block(s) in the reviewed conversion of S0323. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0323, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 36 sample(s), 432 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 12–12 (mean 12).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | stone | Snapscan SWIR | NIR | 1120–1675 nm | 432 | 100 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| specimen_size | metadata | categorical | *Not specified.* | n=432, missing=0, classes=2, — |
| material | metadata | categorical | *Not specified.* | n=432, missing=0, classes=6, — |
| replicate | metadata | numeric | *Not specified.* | n=432, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| nominal_saturation_pct | target | numeric | % | n=432, missing=0, range 0–100, mean 56.67 ± 35.59 |
| rows | metadata | numeric | *Not specified.* | n=432, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| columns | metadata | numeric | *Not specified.* | n=432, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| map_shape_match | metadata | categorical | *Not specified.* | n=432, missing=0, classes=2, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- An Extensive SWIR Hyperspectral Dataset of Porous Stones with Moisture Maps at Varying Saturation Levels — kind `url`, access `open`, license *Not specified.*: `https://zenodo.org/records/17398900`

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
- **Processing hash:** `b5dfceee569e19fdedce9945e68db162790f55fd3511de87d1a320912560572c` | **metadata hash:** `6bcb9c2f505bbab0b8033eff6a95aa6dc0809ffc5a8c802ab23b9e06fe74f287`
