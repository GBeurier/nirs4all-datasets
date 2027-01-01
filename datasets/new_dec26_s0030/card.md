# Datasheet — Spectral library of maize leaves under nitrogen deficiency stress

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plants and forests
- **Description:** NIR · Plants and forests. 3 spectral block(s) in the reviewed conversion of S0030. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0030, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; *Not specified.* sample(s), 5122 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | V3 | FLAME S VIR NIR | NIR | 450.2–949.9 nm | 1051 | 1485 |
| X2 | V7 | FLAME S VIR NIR | NIR | 450.2–949.9 nm | 2038 | 1485 |
| X3 | V10 | FLAME S VIR NIR | NIR | 450.2–949.9 nm | 2033 | 1485 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| genotype | target | categorical | *Not specified.* | n=5122, missing=0, classes=10, — |
| treatment | target | categorical | *Not specified.* | n=5122, missing=0, classes=4, — |
| stage | metadata | text | *Not specified.* | *Not specified.* |
| label_column | metadata | numeric | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- Spectral library of maize leaves under nitrogen deficiency stress — kind `url`, access `manual`, license *Not specified.*: `https://zenodo.org/records/7272041`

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
- **Processing hash:** `ed61255cf7f0ac477a164533d4a0c79110ef5ac6cc612af39ac2600f8e59fe8f` | **metadata hash:** `22fa524c0bcae88b745a868b12df2f65feab2bae4b9e151074345c1b7bca5af1`
