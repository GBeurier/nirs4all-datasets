# Datasheet — Peatland Mid-Infrared Database (1.0.0)

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** MIR · Soil science. 17 spectral block(s) in the reviewed conversion of S0484. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0484, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; *Not specified.* sample(s), 2485 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | X1 | *Not specified.* | MIR | 650–4000 cm-1 | 397 | 3351 |
| X2 | X2 | *Not specified.* | MIR | 599.8–4002 cm-1 | 837 | 1765 |
| X3 | X3 | *Not specified.* | MIR | 399.2–4001 cm-1 | 323 | 3736 |
| X4 | X4 | *Not specified.* | MIR | 599.8–4000 cm-1 | 8 | 7054 |
| X5 | X5 | *Not specified.* | MIR | 300.9–4500 cm-1 | 79 | 2178 |
| X6 | X6 | *Not specified.* | MIR | 599.8–4500 cm-1 | 27 | 2023 |
| X7 | X7 | *Not specified.* | MIR | 599.8–4000 cm-1 | 2 | 1764 |
| X8 | X8 | *Not specified.* | MIR | 399.2–4000 cm-1 | 87 | 1868 |
| X9 | X9 | *Not specified.* | MIR | 399.2–4000 cm-1 | 26 | 1868 |
| X10 | X10 | *Not specified.* | MIR | 650–4000 cm-1 | 21 | 1738 |
| X11 | X11 | *Not specified.* | MIR | 599.8–4500 cm-1 | 28 | 2023 |
| X12 | X12 | *Not specified.* | MIR | 300.9–4500 cm-1 | 308 | 2178 |
| X13 | X13 | *Not specified.* | MIR | 300.9–4500 cm-1 | 1 | 2178 |
| X14 | X14 | *Not specified.* | MIR | 399.2–4000 cm-1 | 103 | 1868 |
| X15 | X15 | *Not specified.* | MIR | 649.9–4000 cm-1 | 96 | 3476 |
| X16 | X16 | *Not specified.* | MIR | 600–4001 cm-1 | 88 | 3402 |
| X17 | X17 | *Not specified.* | MIR | 399.3–4000 cm-1 | 54 | 1868 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| collection | metadata | text | *Not specified.* | *Not specified.* |
| id_measurement | metadata | text | *Not specified.* | *Not specified.* |
| id_sample | metadata | text | *Not specified.* | *Not specified.* |
| id_dataset | metadata | text | *Not specified.* | *Not specified.* |
| ambiguous_path | metadata | numeric | *Not specified.* | *Not specified.* |
| sample_type | target | categorical | *Not specified.* | n=2485, missing=92, classes=6, — |
| mir_mode | metadata | text | *Not specified.* | *Not specified.* |
| is_baseline_corrected | metadata | text | *Not specified.* | *Not specified.* |
| x_variable_type | metadata | text | *Not specified.* | *Not specified.* |
| y_variable_type | metadata | text | *Not specified.* | *Not specified.* |
| core_group | metadata | numeric | *Not specified.* | *Not specified.* |
| method_C | metadata | text | *Not specified.* | *Not specified.* |
| C | target | numeric | g/g | n=2485, missing=948, range —, mean *Not specified.* ± *Not specified.* |
| method_N | metadata | text | *Not specified.* | *Not specified.* |
| N | target | numeric | g/g | n=2485, missing=953, range —, mean *Not specified.* ± *Not specified.* |
| context_Ag | metadata | numeric | *Not specified.* | *Not specified.* |
| method_Ag | metadata | text | *Not specified.* | *Not specified.* |
| Ag | target | numeric | ug/g | n=2485, missing=2483, range —, mean *Not specified.* ± *Not specified.* |
| method_Al | metadata | text | *Not specified.* | *Not specified.* |
| Al | target | numeric | ug/g | n=2485, missing=1792, range —, mean *Not specified.* ± *Not specified.* |
| method_As | metadata | text | *Not specified.* | *Not specified.* |
| As | target | numeric | ug/g | n=2485, missing=1828, range —, mean *Not specified.* ± *Not specified.* |
| method_Ba | metadata | text | *Not specified.* | *Not specified.* |
| Ba | target | numeric | ug/g | n=2485, missing=1828, range —, mean *Not specified.* ± *Not specified.* |
| method_Br | metadata | text | *Not specified.* | *Not specified.* |
| Br | target | numeric | ug/g | n=2485, missing=1828, range —, mean *Not specified.* ± *Not specified.* |
| method_Ca | metadata | text | *Not specified.* | *Not specified.* |
| Ca | target | numeric | ug/g | n=2485, missing=1790, range —, mean *Not specified.* ± *Not specified.* |
| method_Cl | metadata | text | *Not specified.* | *Not specified.* |
| Cl | target | numeric | ug/g | n=2485, missing=1869, range —, mean *Not specified.* ± *Not specified.* |
| method_Cr | metadata | text | *Not specified.* | *Not specified.* |
| Cr | target | numeric | ug/g | n=2485, missing=1828, range —, mean *Not specified.* ± *Not specified.* |
| context_Cu | metadata | numeric | *Not specified.* | *Not specified.* |
| method_Cu | metadata | text | *Not specified.* | *Not specified.* |
| Cu | target | numeric | ug/g | n=2485, missing=1778, range —, mean *Not specified.* ± *Not specified.* |
| method_Fe | metadata | text | *Not specified.* | *Not specified.* |
| Fe | target | numeric | ug/g | n=2485, missing=1791, range —, mean *Not specified.* ± *Not specified.* |
| method_Hg | metadata | text | *Not specified.* | *Not specified.* |
| Hg | target | numeric | ug/g | n=2485, missing=2455, range —, mean *Not specified.* ± *Not specified.* |
| context_In | metadata | numeric | *Not specified.* | *Not specified.* |
| method_In | metadata | text | *Not specified.* | *Not specified.* |
| In | target | numeric | ug/g | n=2485, missing=2466, range —, mean *Not specified.* ± *Not specified.* |
| method_K | metadata | text | *Not specified.* | *Not specified.* |
| K | target | numeric | ug/g | n=2485, missing=1791, range —, mean *Not specified.* ± *Not specified.* |
| method_Mg | metadata | text | *Not specified.* | *Not specified.* |
| Mg | target | numeric | ug/g | n=2485, missing=1792, range —, mean *Not specified.* ± *Not specified.* |
| method_Mn | metadata | text | *Not specified.* | *Not specified.* |
| Mn | target | numeric | ug/g | n=2485, missing=1792, range —, mean *Not specified.* ± *Not specified.* |
| method_Na | metadata | text | *Not specified.* | *Not specified.* |
| Na | target | numeric | ug/g | n=2485, missing=1792, range —, mean *Not specified.* ± *Not specified.* |
| context_Ni | metadata | numeric | *Not specified.* | *Not specified.* |
| method_Ni | metadata | text | *Not specified.* | *Not specified.* |
| Ni | target | numeric | ug/g | n=2485, missing=2388, range —, mean *Not specified.* ± *Not specified.* |
| method_P | metadata | text | *Not specified.* | *Not specified.* |
| P | target | numeric | ug/g | n=2485, missing=1792, range —, mean *Not specified.* ± *Not specified.* |
| method_Pb | metadata | text | *Not specified.* | *Not specified.* |
| Pb | target | numeric | ug/g | n=2485, missing=1805, range —, mean *Not specified.* ± *Not specified.* |
| method_Rb | metadata | text | *Not specified.* | *Not specified.* |
| Rb | target | numeric | ug/g | n=2485, missing=1828, range —, mean *Not specified.* ± *Not specified.* |
| method_S | metadata | text | *Not specified.* | *Not specified.* |
| S | target | numeric | ug/g | n=2485, missing=1601, range —, mean *Not specified.* ± *Not specified.* |
| context_Sb | metadata | numeric | *Not specified.* | *Not specified.* |
| method_Sb | metadata | text | *Not specified.* | *Not specified.* |
| Sb | target | numeric | ug/g | n=2485, missing=2468, range —, mean *Not specified.* ± *Not specified.* |
| method_Si | metadata | text | *Not specified.* | *Not specified.* |
| Si | target | numeric | ug/g | n=2485, missing=1792, range —, mean *Not specified.* ± *Not specified.* |
| context_Sn | metadata | numeric | *Not specified.* | *Not specified.* |
| method_Sn | metadata | text | *Not specified.* | *Not specified.* |
| Sn | target | numeric | ug/g | n=2485, missing=2467, range —, mean *Not specified.* ± *Not specified.* |
| method_Sr | metadata | text | *Not specified.* | *Not specified.* |
| Sr | target | numeric | ug/g | n=2485, missing=1769, range —, mean *Not specified.* ± *Not specified.* |
| method_Ti | metadata | text | *Not specified.* | *Not specified.* |
| Ti | target | numeric | ug/g | n=2485, missing=1792, range —, mean *Not specified.* ± *Not specified.* |
| method_Zn | metadata | text | *Not specified.* | *Not specified.* |
| Zn | target | numeric | ug/g | n=2485, missing=1792, range —, mean *Not specified.* ± *Not specified.* |
| context_Zr | metadata | numeric | *Not specified.* | *Not specified.* |
| method_Zr | metadata | text | *Not specified.* | *Not specified.* |
| Zr | target | numeric | ug/g | n=2485, missing=2375, range —, mean *Not specified.* ± *Not specified.* |
| leakage_group | metadata | numeric | *Not specified.* | *Not specified.* |
| exact_signal_group | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantined | metadata | numeric | *Not specified.* | *Not specified.* |
| target_conflict | metadata | numeric | *Not specified.* | *Not specified.* |
| profile_status | metadata | text | *Not specified.* | *Not specified.* |
| quarantine_sample_type | metadata | text | *Not specified.* | *Not specified.* |
| quarantine_C | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_N | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Ag | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Al | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_As | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Ba | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Br | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Ca | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Cl | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Cr | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Cu | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Fe | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Hg | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_In | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_K | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Mg | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Mn | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Na | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Ni | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_P | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Pb | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Rb | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_S | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Sb | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Si | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Sn | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Sr | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Ti | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Zn | metadata | numeric | *Not specified.* | *Not specified.* |
| quarantine_Zr | metadata | numeric | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- Peatland Mid-Infrared Database (1.0.0) — kind `url`, access `manual`, license *Not specified.*: `https://zenodo.org/records/17092587`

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
- **Processing hash:** `664297e41f7c4d57a0b9ae4574acafd07bd4cdd6713ca2d2f5b9866421ab1f02` | **metadata hash:** `dff53fa35944f9e21fc9c69684ccd1cc442c9836d4da5fdb82bfe137a7d5c4b4`
