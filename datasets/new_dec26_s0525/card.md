# Datasheet — Fermentation analytes with Kaiser

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Microbiology and bioprocessing
- **Description:** Raman · Microbiology and bioprocessing. 1 spectral block(s) in the reviewed conversion of S0525. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0525, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 134 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Raman spectra | Kaiser RXN1 | Raman | 300–1941 cm-1 | 134 | 5472 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Glucose | target | numeric | g/L | n=134, missing=6, range —, mean *Not specified.* ± *Not specified.* |
| Acetate | target | numeric | g/L | n=134, missing=6, range —, mean *Not specified.* ± *Not specified.* |
| MagnesiumSulfate | target | numeric | g/L | n=134, missing=6, range —, mean *Not specified.* ± *Not specified.* |
| partition | metadata | text | *Not specified.* | *Not specified.* |
| source_row | metadata | numeric | *Not specified.* | n=134, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| first_observation_id | metadata | text | *Not specified.* | *Not specified.* |
| first_sample_id | metadata | text | *Not specified.* | *Not specified.* |
| contradictory_reference | metadata | numeric | *Not specified.* | n=134, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| archive_Glucose | metadata | numeric | *Not specified.* | n=134, missing=128, range —, mean *Not specified.* ± *Not specified.* |
| archive_Acetate | metadata | numeric | *Not specified.* | n=134, missing=128, range —, mean *Not specified.* ± *Not specified.* |
| archive_MagnesiumSulfate | metadata | numeric | *Not specified.* | n=134, missing=128, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- Fermentation analytes with Kaiser — kind `url`, access `manual`, license *Not specified.*: `https://huggingface.co/datasets/chlange/RamanSpectraBioprocessAnalystesKaiser/tree/refs/convert/parquet`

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
- **Processing hash:** `e555cea0d6317d57674354a4bd3992c1c336fe5cfbc90aa2fcc438cc985872e9` | **metadata hash:** `02d412b700e5fd21d68138d2c476d760d69898d41ef508dddad68868877238ac`
