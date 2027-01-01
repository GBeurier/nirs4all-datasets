# Datasheet — Arcadia-Science/raman-batch-effects-yeast: v1.0

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Microbiology and bioprocessing
- **Description:** Raman · Microbiology and bioprocessing. 3 spectral block(s) in the reviewed conversion of S0141. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0141, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 30 sample(s), 750 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 25–25 (mean 25).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | 2025-08-07 | *Not specified.* | Raman | 235.7–3654 none | 250 | 2048 |
| X2 | 2025-08-06 | *Not specified.* | Raman | 235.7–3654 none | 250 | 2048 |
| X3 | 2025-08-12 | *Not specified.* | Raman | 235.7–3654 none | 250 | 2048 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| acquisition_date | metadata | text | *Not specified.* | *Not specified.* |
| source_well | metadata | text | *Not specified.* | *Not specified.* |
| strain | target | categorical | *Not specified.* | n=750, missing=75, classes=9, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- Arcadia-Science/raman-batch-effects-yeast: v1.0 — kind `url`, access `manual`, license *Not specified.*: `https://zenodo.org/records/19226627`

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
- **Processing hash:** `96e931dd94c1d1c8a7586fc545784b061f4e1630dde34a7ef9aef6dfcc0f7786` | **metadata hash:** `1b90ae592e8943e3e467c3eec05ea083e3ade2903194ee25e6397c886007e98a`
