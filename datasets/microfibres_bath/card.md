# Datasheet — Wastewater microfibres and foulants

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Water
- **Description:** Transmittance profiles of cake foulants, reference materials and membrane.
- **Keywords:** Water, MIR
- **Contributor:** Liana Zoumpouli; Sebastian Krapfl; Michael Burkhardt; John Chew; Bing Wu

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 10 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | cake | *Not specified.* | MIR | 399–3998 cm-1 | 6 | 2527 |
| X2 | materials | *Not specified.* | MIR | 399–3998 cm-1 | 4 | 2527 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| preparation | target | categorical | *Not specified.* | n=10, missing=0, classes=10, top Control (×1) |
| family | metadata | categorical | *Not specified.* | n=10, missing=0, classes=2, top cake (×6) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Transmittance profiles of cake foulants, reference materials and membrane.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset for "Impact of microplastic fibres on direct membrane filtration of low-strength primary wastewater" — kind `url`, access `open`, license CC-BY-4.0: `https://researchdata.bath.ac.uk/1566/3/FT-IR%20spectra.xlsx`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Treatment codes do not supply individual membrane performance values.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Liana Zoumpouli; Sebastian Krapfl; Michael Burkhardt; John Chew; Bing Wu (2025). Dataset for "Impact of microplastic fibres on direct membrane filtration of low-strength primary wastewater". Version 1. https://doi.org/10.15125/BATH-01566
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.jece.2025.118476](https://doi.org/10.1016/j.jece.2025.118476)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `4e7b694fe5f5767018732f3a8c46832d22fd612ef9af3af2ff621ca3321f26a1`
- **Processing hash:** `47adbd99489fa7e024f23d2854d77fa7650f0c7a8b5c8bb6008efd72ea29bb88` | **metadata hash:** `1acb2db2d47dd97a7ca6a324300cba9dabde081a2f0c6d8637e697d22c543401`
