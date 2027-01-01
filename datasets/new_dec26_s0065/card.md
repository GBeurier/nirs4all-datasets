# Datasheet — Checkpoints and experimental data for: Language Model Enabled Structure Prediction from Infrared Spectra of Mixtures

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry and biochemistry
- **Description:** MIR · Chemistry and biochemistry. 1 spectral block(s) in the reviewed conversion of S0065. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0065, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 41 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | X | *Not specified.* | MIR | 400–4000 cm-1 | 41 | 3601 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| component1_id | target | categorical | *Not specified.* | n=41, missing=12, classes=10, — |
| component2_id | target | categorical | *Not specified.* | n=41, missing=12, classes=10, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- Checkpoints and experimental data for: Language Model Enabled Structure Prediction from Infrared Spectra of Mixtures — kind `url`, access `manual`, license *Not specified.*: `https://zenodo.org/records/18785306`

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
- **Processing hash:** `83511d34da958d108ed5728eacf4d9f87795cc33a5c6044d01165153a98f86f2` | **metadata hash:** `c74dfa0f202f7afec7f04fe1eeb6274b9ecdc8bb314bad04fbdeb98b123484dd`
