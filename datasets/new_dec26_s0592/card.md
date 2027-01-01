# Datasheet — GitHub - MoWenbo19/Coronavirus-Raman: Source code and data for "Rapid classification of coronaviruses by Raman spectroscopy based on deep learning" · GitHub

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry and biochemistry
- **Description:** Raman · Chemistry and biochemistry. 4 spectral block(s) in the reviewed conversion of S0592. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0592, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; *Not specified.* sample(s), 8640 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Raman | *Not specified.* | Raman | 399.6–1750 none | 20 | 895 |
| X2 | Raman | *Not specified.* | Raman | 399.4–1749 none | 5010 | 895 |
| X3 | Raman | *Not specified.* | Raman | 401.1–1749 none | 3600 | 895 |
| X4 | Raman | *Not specified.* | Raman | 399.4–1749 none | 10 | 895 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| archive_index | metadata | numeric | *Not specified.* | *Not specified.* |
| member_number | metadata | numeric | *Not specified.* | *Not specified.* |
| experiment | metadata | text | *Not specified.* | *Not specified.* |
| group | target | categorical | *Not specified.* | n=8640, missing=0, classes=5, — |
| series | metadata | numeric | *Not specified.* | *Not specified.* |
| reversed_axis | metadata | numeric | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- GitHub - MoWenbo19/Coronavirus-Raman: Source code and data for "Rapid classification of coronaviruses by Raman spectroscopy based on deep learning" · GitHub — kind `url`, access `manual`, license *Not specified.*: `https://github.com/MoWenbo19/Coronavirus-Raman`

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
- **Processing hash:** `52456345e5648cf27ce38bfa9c755aa04f0a4c77d9194221aa1f1dfdab10c7ac` | **metadata hash:** `0f28758b5c92ce88db80d6e1400377d1b626bc19f27497cbda73e7ac10ff737c`
