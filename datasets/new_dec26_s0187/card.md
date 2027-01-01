# Datasheet — RaSPI plastic classification

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers and microplastics
- **Description:** Raman · Polymers and microplastics. 1 spectral block(s) in the reviewed conversion of S0187. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0187, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 402 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | X | *Not specified.* | Raman | 225–3949 cm-1 | 402 | 3725 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Colour | metadata | text | *Not specified.* | *Not specified.* |
| Origin | metadata | text | *Not specified.* | *Not specified.* |
| Additional Information | metadata | text | *Not specified.* | *Not specified.* |
| Plastic Type | target | categorical | *Not specified.* | n=402, missing=8, classes=14, — |
| Laser (nm) | metadata | numeric | *Not specified.* | n=402, missing=8, range —, mean *Not specified.* ± *Not specified.* |
| Diffraction Grating (mm/line) | metadata | numeric | *Not specified.* | n=402, missing=8, range —, mean *Not specified.* ± *Not specified.* |
| source_spectrum | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- RaSPI plastic classification — kind `url`, access `open`, license *Not specified.*: `https://doi.org/10.5683/sp3/8uqqqn`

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
- **Processing hash:** `c6aa2176edfa2c1873f01b2350e339391d02ffc678d3d7cf1243fa97fcc965f5` | **metadata hash:** `3137aa4338b82f71827430ce81ea9acab67c0cfcac6da7562205ace0b7586212`
