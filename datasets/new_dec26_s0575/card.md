# Datasheet — chlange/HTRamanBioCatalysisAXP at refs/convert/parquet

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Microbiology and bioprocessing
- **Description:** Raman · Microbiology and bioprocessing. 1 spectral block(s) in the reviewed conversion of S0575. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0575, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 344 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Raman spectra | Metrohm i-Raman Plus | Raman | -32.15–3385 none | 344 | 2048 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Adenosin | target | numeric | g/L | n=344, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| ADP | target | numeric | g/L | n=344, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| AMP | target | numeric | g/L | n=344, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| ATP | target | numeric | g/L | n=344, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| partition | metadata | text | *Not specified.* | *Not specified.* |
| source_row | metadata | numeric | *Not specified.* | n=344, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| first_observation_id | metadata | text | *Not specified.* | *Not specified.* |
| first_sample_id | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- chlange/HTRamanBioCatalysisAXP at refs/convert/parquet — kind `url`, access `manual`, license *Not specified.*: `https://huggingface.co/datasets/chlange/HTRamanBioCatalysisAXP/tree/refs/convert/parquet`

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
- **Processing hash:** `37ec6c65f5de1d3cd7f8ff43422ecaff4cfd94f48fda3deba795988db8c70433` | **metadata hash:** `d596988ae5cb92a938dfa9728357b3a11c6ea1b3480167a638cfd8e2b8e2f2a1`
