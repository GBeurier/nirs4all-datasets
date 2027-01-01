# Datasheet — DRIFT-NIR lignin

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plants and forests
- **Description:** NIR · Plants and forests. 7 spectral block(s) in the reviewed conversion of S0290. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0290, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; *Not specified.* sample(s), 7 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | DRIFT-NIR_OL_Flax_2020-01.CSV | Nicolet 6700 | NIR | 4000–1.24e+04 cm-1 | 1 | 4357 |
| X2 | DRIFT-NIR_OL_Flax_2020-02.CSV | Nicolet 6700 | NIR | 4000–1.24e+04 cm-1 | 1 | 4357 |
| X3 | DRIFT-NIR_OL_Miscanthus_ 2016.CSV | Nicolet 6700 | NIR | 4000–1.24e+04 cm-1 | 1 | 4357 |
| X4 | DRIFT-NIR_OL_Pine_2018.CSV | Nicolet 6700 | NIR | 4000–1.24e+04 cm-1 | 1 | 4357 |
| X5 | DRIFT-NIR_OL_Poplar_2016.CSV | Nicolet 6700 | NIR | 4000–1.24e+04 cm-1 | 1 | 4357 |
| X6 | DRIFT-NIR_OL_Switchgrass_2018.CSV | Nicolet 6700 | NIR | 4000–1.24e+04 cm-1 | 1 | 4357 |
| X7 | DRIFT-NIR_OL_Wheat_2016.CSV | Nicolet 6700 | NIR | 4000–1.24e+04 cm-1 | 1 | 4357 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| source | metadata | text | *Not specified.* | *Not specified.* |
| plant | target | categorical | *Not specified.* | n=7, missing=0, classes=6, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- DRIFT-NIR lignin — kind `url`, access `open`, license *Not specified.*: `https://entrepot.recherche.data.gouv.fr/dataset.xhtml?persistentId=doi%3A10.57745%2FFPUTBI`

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
- **Processing hash:** `cf70b72339ca7329a67950b049410d10b6056a3bff8372e0695bf08c5690633b` | **metadata hash:** `82397c5357c60e076d3f321805616cc0a738aec65c1eccc80584d4d21510a68c`
