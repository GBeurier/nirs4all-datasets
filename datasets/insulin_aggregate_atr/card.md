# Datasheet — Baseline-matched ATR-FTIR spectra (4000–400 cm−1) of human recombinant insulin aggregates formed with Cu2+ or Ca2+ in the presence and absence of egg-yolk phospholipid vesicles

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry and biochemistry
- **Description:** MIR · Chemistry and biochemistry. 2 spectral block(s) in the reviewed conversion of S0457. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0457, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 169 sample(s), 338 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | raw | PerkinElmer Frontier T | MIR | 400–4000 cm-1 | 169 | 3601 |
| X2 | corrected | PerkinElmer Frontier T | MIR | 400–4000 cm-1 | 169 | 3601 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| native_preparation | metadata | categorical | *Not specified.* | n=169, missing=0, classes=167, — |
| state | target | categorical | *Not specified.* | n=169, missing=0, classes=2, — |
| metal_ion | metadata | categorical | *Not specified.* | n=169, missing=25, classes=2, — |
| concentration_uM | metadata | numeric | µM | n=169, missing=25, range —, mean *Not specified.* ± *Not specified.* |
| SUV | metadata | categorical | *Not specified.* | n=169, missing=23, classes=2, — |
| n_scans_averaged | metadata | categorical | *Not specified.* | n=169, missing=0, classes=3, — |
| source_columns | metadata | categorical | *Not specified.* | n=169, missing=0, classes=169, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Baseline-matched ATR-FTIR spectra (4000–400 cm−1) of human recombinant insulin aggregates formed with Cu2+ or Ca2+ in the presence and absence of egg-yolk phospholipid vesicles — kind `url`, access `open`, license *Not specified.*: `https://data.mendeley.com/datasets/2w8hnzrd3w/1`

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
- **Processing hash:** `bcdcb88c3be46425a2e5aed817062eb1fa982915df9e936a5e37de17216cf7d8` | **metadata hash:** `50d6bc58919f3129abfc9b64fc51c47b2960025e0801c6e3dc5c2d462c72520a`
