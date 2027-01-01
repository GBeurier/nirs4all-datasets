# Datasheet — Tecator ground meat

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food and beverages
- **Description:** NIR · Food and beverages. 1 spectral block(s) in the reviewed conversion of S0057. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0057, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 240 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | X | Tecator Infratec Food and Feed Analyzer | NIR | 0–99 index | 240 | 100 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| PC1 | metadata | text | *Not specified.* | *Not specified.* |
| PC2 | metadata | text | *Not specified.* | *Not specified.* |
| PC3 | metadata | text | *Not specified.* | *Not specified.* |
| PC4 | metadata | text | *Not specified.* | *Not specified.* |
| PC5 | metadata | text | *Not specified.* | *Not specified.* |
| PC6 | metadata | text | *Not specified.* | *Not specified.* |
| PC7 | metadata | text | *Not specified.* | *Not specified.* |
| PC8 | metadata | text | *Not specified.* | *Not specified.* |
| PC9 | metadata | text | *Not specified.* | *Not specified.* |
| PC10 | metadata | text | *Not specified.* | *Not specified.* |
| PC11 | metadata | text | *Not specified.* | *Not specified.* |
| PC12 | metadata | text | *Not specified.* | *Not specified.* |
| PC13 | metadata | text | *Not specified.* | *Not specified.* |
| PC14 | metadata | text | *Not specified.* | *Not specified.* |
| PC15 | metadata | text | *Not specified.* | *Not specified.* |
| PC16 | metadata | text | *Not specified.* | *Not specified.* |
| PC17 | metadata | text | *Not specified.* | *Not specified.* |
| PC18 | metadata | text | *Not specified.* | *Not specified.* |
| PC19 | metadata | text | *Not specified.* | *Not specified.* |
| PC20 | metadata | text | *Not specified.* | *Not specified.* |
| PC21 | metadata | text | *Not specified.* | *Not specified.* |
| PC22 | metadata | text | *Not specified.* | *Not specified.* |
| moisture | target | numeric | % | n=240, missing=0, range 32.8–76.6, mean 62.85 ± 11.04 |
| fat | target | numeric | % | n=240, missing=0, range 0.9–58.5, mean 18.5 ± 14.36 |
| protein | target | numeric | % | n=240, missing=0, range 8.8–23.2, mean 17.76 ± 3.476 |
| partition | metadata | text | *Not specified.* | *Not specified.* |
| group_id | metadata | text | *Not specified.* | *Not specified.* |
| cross_partition | metadata | numeric | *Not specified.* | n=240, missing=0, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- Tecator ground meat — kind `url`, access `manual`, license *Not specified.*: `https://github.com/mlesnoff/JchemoData.jl`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Check for repeated spectra across partitions before evaluating a model.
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
- **Processing hash:** `7c2cc30652fe58595965cf8cc7869b4aff7fe9844a405f8ab0e881b3598416ba` | **metadata hash:** `ec85da7ff34868d489ccb087c7f02e2368f9548f42f9cc9b6e33d1aae0351e52`
