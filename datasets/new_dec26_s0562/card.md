# Datasheet — E. coli W3110 cells with TimeGate

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Microbiology and bioprocessing
- **Description:** Raman · Microbiology and bioprocessing. 1 spectral block(s) in the reviewed conversion of S0562. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0562, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 12 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Raman spectra | TimeGate TGMI | Raman | 604.3–1508 cm-1 | 12 | 114 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| time_h | metadata | numeric | *Not specified.* | n=12, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| OD600 | target | numeric | 1 | n=12, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| Glucose | target | numeric | g/L | n=12, missing=4, range —, mean *Not specified.* ± *Not specified.* |
| Acetate | target | numeric | g/L | n=12, missing=3, range —, mean *Not specified.* ± *Not specified.* |
| partition | metadata | text | *Not specified.* | *Not specified.* |
| source_row | metadata | numeric | *Not specified.* | n=12, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| first_observation_id | metadata | text | *Not specified.* | *Not specified.* |
| first_sample_id | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- E. coli W3110 cells with TimeGate — kind `url`, access `manual`, license *Not specified.*: `https://huggingface.co/datasets/chlange/tg_raman_ecoli_fermentation/tree/refs/convert/parquet`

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
- **Processing hash:** `94c4be2ed6adc18abd58aa8e97ef987d8b8f6bc93f2ec35de9eea8d3db4af4ea` | **metadata hash:** `ab63809addb27d7fa5d0fed249ed6a1ca7aaf14f8c87f6aff7ed3780d2f2357e`
