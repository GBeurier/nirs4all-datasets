# Datasheet — Fuglerud aqueous glucose

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry and biochemistry
- **Description:** NIR · Chemistry and biochemistry. 1 spectral block(s) in the reviewed conversion of S0253. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0253, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 393 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | X | *Not specified.* | NIR | 400–2500 none | 393 | 4200 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Glucose (mM) | target | numeric | mM | n=393, missing=0, range 0–50, mean 21.79 ± 17.56 |
| Lactate (mM) | target | numeric | mM | n=393, missing=0, range 0–46.15, mean 13.44 ± 11.32 |
| Acetaminophen (mM) | target | numeric | mM | n=393, missing=0, range 0–0.3, mean 0.1541 ± 0.1138 |
| Caffeine (mM) | target | numeric | mM | n=393, missing=0, range 0–0.11, mean 0.04377 ± 0.03573 |
| Ethanol (mM) | target | numeric | mM | n=393, missing=0, range 0–69, mean 32.51 ± 24.33 |
| Temperature (C) | metadata | text | *Not specified.* | *Not specified.* |
| Kuvette | metadata | text | *Not specified.* | *Not specified.* |
| Day | metadata | text | *Not specified.* | *Not specified.* |
| Run | metadata | text | *Not specified.* | *Not specified.* |
| partition | metadata | text | *Not specified.* | *Not specified.* |
| group_id | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- Fuglerud aqueous glucose — kind `url`, access `open`, license *Not specified.*: `https://doi.org/10.18710/nshfak`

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
- **Processing hash:** `5e76fc7ebcc72a01695c20d09bdb3a28bc323a947305bff78c0aff651d51d64e` | **metadata hash:** `5b3aff9f0b9f58adb7e3232467816e1e50f8fe8d17b8813c672bb95279aa4463`
