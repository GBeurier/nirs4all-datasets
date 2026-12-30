# Datasheet — RDC irradiation and Rh-Cl dimer FTIR

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Baseline-corrected absorbance profiles of RDC before and after irradiation and of the dimer.
- **Keywords:** Chemistry, MIR
- **Contributor:** Oh, Kwang-Im; Park, Kwanghee; Cho, Minhaeng; Kwak, Kyungwon

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 3 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | rdc | *Not specified.* | MIR | 400–4000 cm-1 | 2 | 7201 |
| X2 | dimer | *Not specified.* | MIR | 500–4000 cm-1 | 1 | 7001 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| condition | target | categorical | *Not specified.* | n=3, missing=0, classes=3, top RDC_before_irradiation (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Baseline-corrected absorbance profiles of RDC before and after irradiation and of the dimer.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Tracking a Reverse Bonati–Wilkinson Ligand Substitution In Situ via Fast-Scanning Dual-Timescale 2D IR Spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/22055841/files/fastscan_2DIR_RDC_dimer_data.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** These profiles cannot be joined to reaction kinetics or computed harmonic frequencies.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Oh, Kwang-Im; Park, Kwanghee; Cho, Minhaeng; Kwak, Kyungwon (2026). Tracking a Reverse Bonati–Wilkinson Ligand Substitution In Situ via Fast-Scanning Dual-Timescale 2D IR Spectroscopy. Version v1. https://doi.org/10.5281/zenodo.22055841
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *No related publication.*

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `6dbf9404a2e03bb730d3b5856a58e5ec312c9842167322c4e34201db30bd7d80`
- **Processing hash:** `9da756b4e38d228fcfd606b99eec133ec5933773b413f43cb266d9677b39fca0` | **metadata hash:** `e6bf208001f302e04ee88cbbd5fddf874b604f4586e7097ab3489cd08a713370`
