# Datasheet — SpectroFood dataset

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food and beverages
- **Description:** NIR · Food and beverages. 4 spectral block(s) in the reviewed conversion of S0054. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0054, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; *Not specified.* sample(s), 1028 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Leek | FX10 + FX17 | NIR | 397.7–1717 nm | 288 | 421 |
| X2 | Mush No | SpecimIQ | NIR | 400–998 nm | 250 | 204 |
| X3 | Broccoli | Snapscan | NIR | 470–900 nm | 250 | 150 |
| X4 | Apple | ULTRIS S20 | NIR | 430–990 nm | 240 | 141 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| product | metadata | text | *Not specified.* | *Not specified.* |
| dry_matter | target | numeric | *Not specified.* | n=1028, missing=0, range 0.05648–0.8686, mean 0.1764 ± 0.1606 |
| split_group | metadata | numeric | *Not specified.* | n=1028, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| profile_across_views | metadata | numeric | *Not specified.* | n=1028, missing=0, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- SpectroFood dataset — kind `url`, access `open`, license *Not specified.*: `https://zenodo.org/records/8362947`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The source review covers a subset of the original material.; Source documents report conflicting units. Preserve the native scale and check the analytical basis before comparison.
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
- **Processing hash:** `97944ee6e125de38eb6e4df63724fc35c0ca8a03c81462bcb726e672b3d1f783` | **metadata hash:** `c220a866741310eabb99e551f579b958fe190f86ddae2a61815320bcf28e1f87`
