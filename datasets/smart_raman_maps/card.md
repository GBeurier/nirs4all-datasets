# Datasheet — System transferability of a Raman-based oesophageal tissue classification

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Medicine and biology
- **Description:** Raman · Medicine and biology. 1 spectral block(s) in the reviewed conversion of S0623. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0623, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 61 sample(s), 183 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 3–3 (mean 3).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | smart | RA816 | Raman | 392–2107 cm-1 | 183 | 891 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| subject_group | metadata | categorical | *Not specified.* | n=183, missing=0, classes=50, — |
| centre | metadata | categorical | *Not specified.* | n=183, missing=0, classes=3, — |
| pixel_count | metadata | numeric | *Not specified.* | n=183, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| study_class | target | categorical | *Not specified.* | n=183, missing=0, classes=5, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- System transferability of a Raman-based oesophageal tissue classification — kind `url`, access `manual`, license *Not specified.*: `https://zenodo.org/records/10405264`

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
- **Processing hash:** `d871cddbbac459a8529f2ac4beaf4e8f9eb4098890ff1ca0cfcb5db44282d6e6` | **metadata hash:** `d4bb9c4e4f25a62147e98bc42bf689da3d939c3ec5bdab4d96f26445d4ec6986`
