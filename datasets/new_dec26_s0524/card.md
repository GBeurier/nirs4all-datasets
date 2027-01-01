# Datasheet — Fermentation analytes with Anton 785 nm

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Microbiology and bioprocessing
- **Description:** Raman · Microbiology and bioprocessing. 1 spectral block(s) in the reviewed conversion of S0524. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0524, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 270 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Raman spectra | Anton Paar Cora 5001 (785 nm) | Raman | 300–2300 cm-1 | 270 | 1001 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Glucose | target | numeric | g/L | n=270, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| Acetate | target | numeric | g/L | n=270, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| MagnesiumSulfate | target | numeric | g/L | n=270, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| partition | metadata | text | *Not specified.* | *Not specified.* |
| source_row | metadata | numeric | *Not specified.* | n=270, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| first_observation_id | metadata | text | *Not specified.* | *Not specified.* |
| first_sample_id | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- Fermentation analytes with Anton 785 nm — kind `url`, access `manual`, license *Not specified.*: `https://huggingface.co/datasets/chlange/RamanSpectraBioprocessAnalystesAnton785/tree/refs/convert/parquet`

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
- **Processing hash:** `82c32100318f98c3159bfd2de6fb4b576a80481af990a77623e21a9babbfc0d4` | **metadata hash:** `af6d039f1d7f1c5824dd41cc85e1e32c5bffd96034f81a501cedea8effae8ec2`
