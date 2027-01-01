# Datasheet — chlange/SubstrateMixRaman at refs/convert/parquet

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Microbiology and bioprocessing
- **Description:** Raman · Microbiology and bioprocessing. 1 spectral block(s) in the reviewed conversion of S0625. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0625, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 6960 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Raman | *Not specified.* | Raman | 390.6–3385 none | 6960 | 1870 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Glucose | target | numeric | *Not specified.* | n=6960, missing=488, range —, mean *Not specified.* ± *Not specified.* |
| Glycerol | target | numeric | *Not specified.* | n=6960, missing=272, range —, mean *Not specified.* ± *Not specified.* |
| Acetate | target | numeric | *Not specified.* | n=6960, missing=498, range —, mean *Not specified.* ± *Not specified.* |
| EnPump | target | numeric | *Not specified.* | n=6960, missing=66, range —, mean *Not specified.* ± *Not specified.* |
| Nitrate | target | numeric | *Not specified.* | n=6960, missing=130, range —, mean *Not specified.* ± *Not specified.* |
| Yeast_Extract | target | numeric | *Not specified.* | n=6960, missing=76, range —, mean *Not specified.* ± *Not specified.* |
| total_phosphate | target | numeric | *Not specified.* | n=6960, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| total_sulfate | target | numeric | *Not specified.* | n=6960, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| partition | metadata | text | *Not specified.* | *Not specified.* |
| record | metadata | numeric | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- chlange/SubstrateMixRaman at refs/convert/parquet — kind `url`, access `manual`, license *Not specified.*: `https://huggingface.co/datasets/chlange/SubstrateMixRaman/tree/refs/convert/parquet`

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
- **Processing hash:** `baf9f21d204da999495e1f6cdd8edd84592113e880a2cdb7c53a4df36450c17f` | **metadata hash:** `41b50fe28239e8c3a24eaa8708f13d7a224796830dd152a8b51fadbbae91792a`
