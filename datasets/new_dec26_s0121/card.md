# Datasheet — Primpke and Birch microplastics

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers and microplastics
- **Description:** MIR · Polymers and microplastics. 9 spectral block(s) in the reviewed conversion of S0121. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0121, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; *Not specified.* sample(s), 380 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | X1 | *Not specified.* | MIR | 401.2–3993 none | 321 | 1863 |
| X2 | X2 | *Not specified.* | MIR | 997.2–3896 none | 2 | 1504 |
| X3 | X3 | *Not specified.* | MIR | 399.2–3998 none | 13 | 1867 |
| X4 | X4 | *Not specified.* | MIR | 449.4–3998 none | 16 | 1841 |
| X5 | X5 | *Not specified.* | MIR | 497.6–3998 none | 9 | 1816 |
| X6 | X6 | *Not specified.* | MIR | 497.6–3998 none | 2 | 1816 |
| X7 | X7 | *Not specified.* | MIR | 497.6–3998 none | 13 | 1816 |
| X8 | X8 | *Not specified.* | MIR | 432–3998 none | 1 | 1850 |
| X9 | X9 | *Not specified.* | MIR | 433.9–3998 none | 3 | 1849 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| sg_label | metadata | text | *Not specified.* | *Not specified.* |
| sg_method | metadata | text | *Not specified.* | *Not specified.* |
| sg_natural_synthetic | target | categorical | *Not specified.* | n=380, missing=0, classes=5, — |
| sg_plastic_other | target | categorical | *Not specified.* | n=380, missing=0, classes=6, — |
| sg_class | target | categorical | *Not specified.* | n=380, missing=0, classes=17, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- Primpke and Birch microplastics — kind `url`, access `manual`, license *Not specified.*: `https://effemm2.de/spectragryph/down_databases.html`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The source review covers a subset of the original material.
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
- **Processing hash:** `e7f277bd7cf774cbd87ad1425e9e985495a93820ac66ef5f5ab9e317cb9fdb19` | **metadata hash:** `c2982703ebfc9a78710f84f7d160e163583ecbae4bb1a49f2d0e4ffe1f9241f0`
