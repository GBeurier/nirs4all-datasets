# Datasheet — Fermentation analytes with tec5

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Microbiology and bioprocessing
- **Description:** Raman · Microbiology and bioprocessing. 1 spectral block(s) in the reviewed conversion of S0528. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0528, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 395 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Raman spectra | Tec5 Multi-Spec Raman | Raman | 300–3210 cm-1 | 395 | 2911 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Glucose | target | numeric | g/L | n=395, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| Acetate | target | numeric | g/L | n=395, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| MagnesiumSulfate | target | numeric | g/L | n=395, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| partition | metadata | text | *Not specified.* | *Not specified.* |
| source_row | metadata | numeric | *Not specified.* | n=395, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| first_observation_id | metadata | text | *Not specified.* | *Not specified.* |
| first_sample_id | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- Fermentation analytes with tec5 — kind `url`, access `manual`, license *Not specified.*: `https://huggingface.co/datasets/chlange/RamanSpectraBioprocessAnalystesTec5/tree/refs/convert/parquet`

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
- **Processing hash:** `ee0bdf6dffb1562ced7730a68c4d82dc9ab09ded489e2f0229342ccdb9616004` | **metadata hash:** `283487f48b6d9af8bb9ca95ac1038f5b83943024898b2c9180262d42141b9540`
