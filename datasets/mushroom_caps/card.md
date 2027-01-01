# Datasheet — SpectroFood dataset Mushroom

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food and beverages
- **Description:** NIR · Food and beverages. 5 spectral block(s) in the reviewed conversion of S0381. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0381, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 250 sample(s), 250 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | caps_1 | IQ | VSWIR | 400–998 nm | 50 | 204 |
| X2 | caps_2 | IQ | VSWIR | 400–998 nm | 50 | 204 |
| X3 | caps_3 | IQ | VSWIR | 400–998 nm | 50 | 204 |
| X4 | caps_4 | IQ | VSWIR | 400–998 nm | 50 | 204 |
| X5 | caps_5 | IQ | VSWIR | 400–998 nm | 50 | 204 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| rows | metadata | numeric | *Not specified.* | n=250, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| columns | metadata | numeric | *Not specified.* | n=250, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| row_start | metadata | numeric | *Not specified.* | n=250, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| row_stop | metadata | numeric | *Not specified.* | n=250, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| column_start | metadata | numeric | *Not specified.* | n=250, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| column_stop | metadata | numeric | *Not specified.* | n=250, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| pixel_count | metadata | numeric | *Not specified.* | n=250, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| dry_matter_fraction | target | numeric | *Not specified.* | n=250, missing=0, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- SpectroFood dataset Mushroom — kind `url`, access `open`, license *Not specified.*: `https://zenodo.org/records/10302438`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The source review covers a subset of the original material.; Additional reference data require separate access. They may be absent from the source download.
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
- **Processing hash:** `c8fe71f76a9608dad6ce3a98d4fd5929d186246993b3614f1ef7798aa684ee9a` | **metadata hash:** `de3202e291566bedaa6c9448e452621e8cbebae778ce34cf458409b302f324f1`
