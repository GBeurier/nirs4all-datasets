# Datasheet — Ralstonia biodegradable copolymer

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Microbiology and bioprocessing
- **Description:** Raman · Microbiology and bioprocessing. 1 spectral block(s) in the reviewed conversion of S0607. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0607, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 82 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Raman spectra | Tec5 Multi-Spec Raman | Raman | 405–3180 none | 82 | 2776 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Cell Dry Weight [g/L] | metadata | numeric | *Not specified.* | n=82, missing=1, range —, mean *Not specified.* ± *Not specified.* |
| Fructose HPLC [g/L] | metadata | numeric | *Not specified.* | n=82, missing=2, range —, mean *Not specified.* ± *Not specified.* |
| Hhx [g/L] | metadata | numeric | *Not specified.* | n=82, missing=3, range —, mean *Not specified.* ± *Not specified.* |
| HB [g/L] | metadata | numeric | *Not specified.* | n=82, missing=4, range —, mean *Not specified.* ± *Not specified.* |
| Residual CDW [g/L] | metadata | numeric | *Not specified.* | n=82, missing=4, range —, mean *Not specified.* ± *Not specified.* |
| Urea kit [g/L] | metadata | numeric | *Not specified.* | n=82, missing=5, range —, mean *Not specified.* ± *Not specified.* |
| partition | metadata | text | *Not specified.* | *Not specified.* |
| source_row | metadata | numeric | *Not specified.* | n=82, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| first_observation_id | metadata | text | *Not specified.* | *Not specified.* |
| first_sample_id | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- Ralstonia biodegradable copolymer — kind `url`, access `manual`, license *Not specified.*: `https://huggingface.co/datasets/HTW-KI-Werkstatt/RamanSpectraRalstoniaFermentations/tree/refs/convert/parquet`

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
- **Processing hash:** `f02bc1a65a0acc6982c75d39d3c29646022e9cb09b58685dcf36103d58af9cd1` | **metadata hash:** `cba7fc1e6112844c9b544aa0375eb17b2a0d0820235e3286ef4f6021898004c9`
