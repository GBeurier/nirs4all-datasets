# Datasheet — GitHub - mteranm/ramanbiolib: A Raman spectral search library for biological molecules identification, over a database of 140 components, including lipids, proteins, carbohydrates, amino acids,…

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry and biochemistry
- **Description:** Raman · Chemistry and biochemistry. 1 spectral block(s) in the reviewed conversion of S0608. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0608, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 202 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Raman | *Not specified.* | Raman | 450–1800 none | 202 | 1351 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| library_id | metadata | numeric | *Not specified.* | n=202, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| component | target | categorical | *Not specified.* | n=202, missing=0, classes=141, — |
| reversed_axis | metadata | numeric | *Not specified.* | n=202, missing=0, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- GitHub - mteranm/ramanbiolib: A Raman spectral search library for biological molecules identification, over a database of 140 components, including lipids, proteins, carbohydrates, amino acids,… — kind `url`, access `open`, license *Not specified.*: `https://github.com/mteranm/ramanbiolib`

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
- **Processing hash:** `acd389a5b101b8686f475bea9c82c9262c0118489bc64fe4f038ff0afafb7c90` | **metadata hash:** `b080b74fc63166f305c02fe57ff7c2d075b7f05dddcfea8392ea742a1dc3f571`
