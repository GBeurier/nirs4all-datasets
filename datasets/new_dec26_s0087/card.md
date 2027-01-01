# Datasheet — aaf431/FTIR_and_Machine_Learning: Machine Learning Enhanced Spectroscopic Analysis

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry and biochemistry
- **Description:** MIR · Chemistry and biochemistry. 3 spectral block(s) in the reviewed conversion of S0087. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0087, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; *Not specified.* sample(s), 269 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | data_0208_0211 | *Not specified.* | MIR | 1000–2700 cm-1 | 54 | 3526 |
| X2 | data_0215_0216 | *Not specified.* | MIR | 1000–2700 cm-1 | 44 | 3526 |
| X3 | X3 | *Not specified.* | MIR | 649.9–4000 cm-1 | 171 | 6950 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| glycerol % | target | numeric | g/g | n=269, missing=171, range 0.0008667–0.07675, mean 0.03343 ± 0.01786 |
| IPA % | target | numeric | g/g | n=269, missing=171, range 0.002333–0.1498, mean 0.05881 ± 0.03047 |
| 1-butanol % | target | numeric | g/g | n=269, missing=171, range 0.0003339–0.06043, mean 0.0236 ± 0.01292 |
| F water | metadata | numeric | *Not specified.* | n=269, missing=240, range —, mean *Not specified.* ± *Not specified.* |
| F glycerol | metadata | numeric | *Not specified.* | n=269, missing=166, range —, mean *Not specified.* ± *Not specified.* |
| batch | metadata | text | *Not specified.* | *Not specified.* |
| F AN | metadata | numeric | *Not specified.* | n=269, missing=128, range —, mean *Not specified.* ± *Not specified.* |
| F ADN | metadata | numeric | *Not specified.* | n=269, missing=128, range —, mean *Not specified.* ± *Not specified.* |
| F PN | metadata | numeric | *Not specified.* | n=269, missing=128, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- aaf431/FTIR_and_Machine_Learning: Machine Learning Enhanced Spectroscopic Analysis — kind `url`, access `manual`, license *Not specified.*: `https://zenodo.org/records/5498197`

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
- **Processing hash:** `9e3fdeb35185c66a8d18deb705173b352c8e481e70e8a41de678d46d4f49b7d7` | **metadata hash:** `10af1b9c4aae1b3f255d85172216165b802d5ca70e0bc02c65aedc86eb897b26`
