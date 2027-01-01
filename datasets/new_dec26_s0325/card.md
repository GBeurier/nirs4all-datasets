# Datasheet — Near-infrared spectra of herbarium accessions of Pistacia leaves - UMR Selmet

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plants and forests
- **Description:** NIR · Plants and forests. 2 spectral block(s) in the reviewed conversion of S0325. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0325, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 160 sample(s), 7543 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | pistacia_raw_X.csv | *Not specified.* | NIR | 350–2500 nm | 7389 | 2151 |
| X2 | pistacia_agg_X.csv | *Not specified.* | NIR | 550–2450 nm | 154 | 1901 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| id | metadata | text | *Not specified.* | *Not specified.* |
| typleaf | metadata | text | *Not specified.* | *Not specified.* |
| Barcode (for H) | metadata | text | *Not specified.* | *Not specified.* |
| Type of material | metadata | text | *Not specified.* | *Not specified.* |
| Institution | metadata | text | *Not specified.* | *Not specified.* |
| Species code | metadata | text | *Not specified.* | *Not specified.* |
| Family | metadata | text | *Not specified.* | *Not specified.* |
| Genus | metadata | text | *Not specified.* | *Not specified.* |
| Specie | target | categorical | *Not specified.* | *Not specified.* |
| Autor | metadata | text | *Not specified.* | *Not specified.* |
| Country | metadata | text | *Not specified.* | *Not specified.* |
| ISO code | metadata | text | *Not specified.* | *Not specified.* |
| Locality | metadata | text | *Not specified.* | *Not specified.* |
| Localisation verbatim | metadata | text | *Not specified.* | *Not specified.* |
| Century | metadata | numeric | *Not specified.* | *Not specified.* |
| Year | metadata | text | *Not specified.* | *Not specified.* |
| Month | metadata | numeric | *Not specified.* | *Not specified.* |
| Day | metadata | numeric | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- Near-infrared spectra of herbarium accessions of Pistacia leaves - UMR Selmet — kind `url`, access `open`, license *Not specified.*: `https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FJ1TZZN`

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
- **Processing hash:** `310291eefa764edf3e7da4b7981ed7e079f120d20545a5c084731f3e74b8d8a3` | **metadata hash:** `a615cb45539b1595db78869af4db9d7497b027f7b920b1f4bd2d3b62abcb450a`
