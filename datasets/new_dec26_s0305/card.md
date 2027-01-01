# Datasheet — Continental-scale Hyperspectral tree species classification in the National Ecological Observatory Network

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plants and forests
- **Description:** NIR · Plants and forests. 1 spectral block(s) in the reviewed conversion of S0305. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0305, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 5867 sample(s), 29153 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | features_0411 | *Not specified.* | hyperspectral | 11–357 index | 29153 | 347 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| individualID | metadata | text | *Not specified.* | *Not specified.* |
| siteID | metadata | text | *Not specified.* | *Not specified.* |
| plotID | metadata | text | *Not specified.* | *Not specified.* |
| taxonID | target | categorical | *Not specified.* | n=29153, missing=0, classes=83, — |
| groupID | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- Continental-scale Hyperspectral tree species classification in the National Ecological Observatory Network — kind `url`, access `manual`, license *Not specified.*: `https://zenodo.org/records/7187242`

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
- **Processing hash:** `6f563649c503e2997a1a01c3baad3b11ceda02b413dd6a75aaa4d4d1bf614874` | **metadata hash:** `f59d533bcf8be3fecbf172a38e0b175312303c3d69a45cb8a0fe9550c0243841`
