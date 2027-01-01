# Datasheet — RWTH DMAPs VCL, pVCL and water

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers and microplastics
- **Description:** Raman · Polymers and microplastics. 1 spectral block(s) in the reviewed conversion of S0189. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0189, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 30 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | X | *Not specified.* | Raman | 99.9–3425 cm-1 | 30 | 11084 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| H2O | target | numeric | mol/mol | n=30, missing=0, range 0.9752–1, mean 0.9903 ± 0.006905 |
| VCL | target | numeric | mol/mol | n=30, missing=0, range 0–0.01468, mean 0.002957 ± 0.00429 |
| pVCL | target | numeric | mol/mol | n=30, missing=0, range 0–0.0222, mean 0.00669 ± 0.005486 |
| alignment | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- RWTH DMAPs VCL, pVCL and water — kind `url`, access `manual`, license *Not specified.*: `https://gitlab.git.nrw/rwth-avt-svt/public/manifold-learning-dmaps-and-target-determination-with-y-ae`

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
- **Processing hash:** `bd67f10cea9cab95f95ab7a2c83c53ca7924a5c57df6e9cb04cfe43f79e44909` | **metadata hash:** `127635c9dd04a1b2e7e6ae3ac3a05b97916f111cc7112ec8d10ee817b6ede748`
