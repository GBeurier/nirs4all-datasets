# Datasheet — OSF ocean polymers

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers and microplastics
- **Description:** Raman · Polymers and microplastics. 3 spectral block(s) in the reviewed conversion of S0602. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0602, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 79 sample(s), 133 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Raman | *Not specified.* | Raman | 200–3400 cm-1 | 79 | 3201 |
| X2 | Raman | *Not specified.* | Raman | 76.55–3419 cm-1 | 41 | 3467 |
| X3 | Raman | *Not specified.* | Raman | 200.5–3700 cm-1 | 13 | 2700 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| particle | metadata | text | *Not specified.* | *Not specified.* |
| source_id_label | metadata | text | *Not specified.* | *Not specified.* |
| polymer | target | categorical | *Not specified.* | n=133, missing=0, classes=59, — |
| version | metadata | text | *Not specified.* | *Not specified.* |
| reversed_axis | metadata | numeric | *Not specified.* | n=133, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| member | metadata | text | *Not specified.* | *Not specified.* |
| also_named | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- OSF ocean polymers — kind `url`, access `manual`, license *Not specified.*: `https://osf.io/7cqv4`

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
- **Processing hash:** `3e6c73db5185877bab39ec384fb2949488bcc5b666561e8618806883c81bb457` | **metadata hash:** `9569e1995d997c18c51ce26a36f855d3e3f9550220b87b4aa24d191c25d48f4a`
