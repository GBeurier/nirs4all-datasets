# Datasheet — Circularly polarized Raman intensity pairs

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Right and left circular input Raman intensities in two figure panels.
- **Keywords:** Chemistry, Raman
- **Contributor:** Ruidong Ji; John Kerr; Brian Smith; Tim Batten; Peer Fischer; Daniel Wolverson; Ventsislav Valev

## Composition

- **Alignment:** sample level; 2 sample(s), 4 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 2–2 (mean 2).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | fig2c | inVia | Raman | 952.6–1667 cm-1 | 2 | 1001 |
| X2 | fig2e | inVia | Raman | 1138–1824 cm-1 | 2 | 1001 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| polarization | target | categorical | *Not specified.* | n=4, missing=0, classes=2, top RCP-in (×2) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Right and left circular input Raman intensities in two figure panels.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset for Meta-ROA: metasurface-mediated Raman optical activity from achiral molecules on plasmonic nanohelices — kind `url`, access `open`, license CC-BY-4.0: `https://researchdata.bath.ac.uk/1599/1/Fig2.xlsx`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** No molecule is assigned to a panel. Polarization states are paired observations. Field diagrams and ratio traces are excluded.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 1 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Ruidong Ji; John Kerr; Brian Smith; Tim Batten; Peer Fischer; Daniel Wolverson; Ventsislav Valev (2026). Dataset for Meta-ROA: metasurface-mediated Raman optical activity from achiral molecules on plasmonic nanohelices. Version 1. https://doi.org/10.15125/BATH-01599
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *No related publication.*

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `c7af719309b95d9a924d12129c7cb7722c8ce6b56fa081610073c3fc3923b259`
- **Processing hash:** `30ce89c3f836d2224d650cde19035811a021bdb0cd2e7fc7f3084caf450e20a8` | **metadata hash:** `ce2b6b8afd2594a53e654602d75d3635cc6c8224375879f080990e7500850b77`
