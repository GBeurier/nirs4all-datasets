# Datasheet — E. coli W3110 supernatant with Kaiser

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Microbiology and bioprocessing
- **Description:** Raman · Microbiology and bioprocessing. 1 spectral block(s) in the reviewed conversion of S0561. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0561, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 14 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Raman | Kaiser | Raman | 301–1999 none | 14 | 1699 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| time_h | metadata | numeric | *Not specified.* | n=14, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| OD600 | target | numeric | 1 | n=14, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| Glucose | target | numeric | g/L | n=14, missing=4, range —, mean *Not specified.* ± *Not specified.* |
| Acetate | target | numeric | g/L | n=14, missing=3, range —, mean *Not specified.* ± *Not specified.* |
| partition | metadata | text | *Not specified.* | *Not specified.* |
| record | metadata | numeric | *Not specified.* | n=14, missing=0, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- E. coli W3110 supernatant with Kaiser — kind `url`, access `manual`, license *Not specified.*: `https://huggingface.co/datasets/chlange/kaiser_raman_ecoli_fermentation_supernatant/tree/refs/convert/parquet`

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
- **Processing hash:** `effb9ce0826713dc3b944152c0e403e5518342d75e6dcbaa1f644dac1c263b93` | **metadata hash:** `324e0e211ec7a4a4f7b28ec30abc9d7dc06b8ec8eb891f9e56f36bc0881660a5`
