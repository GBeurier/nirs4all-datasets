# Datasheet — In-line acetaminophen powder blending

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Pharmaceutical & forensic
- **Description:** Twelve blending trials with timestamps and process configurations.
- **Keywords:** Pharmaceutical & forensic, NIR
- **Contributor:** Ahmed Ramadan; Nicolas Abatzoglou; Ryan Gosselin

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 341 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | nir | MicroNIR PAT | NIR | 908.1–1676 nm | 341 | 125 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| trial | metadata | categorical | *Not specified.* | n=341, missing=0, classes=12, top 10 (×38) |
| minutes | metadata | categorical | *Not specified.* | n=341, missing=0, classes=216, top 15 (×10) |
| nominal_pct | target | numeric | % | n=341, missing=0, range 25–50, mean 37.32 ± 10.17 |
| label | metadata | categorical | *Not specified.* | n=341, missing=0, classes=3, top 37.5% (×116) |
| configuration | metadata | categorical | *Not specified.* | n=341, missing=0, classes=4, top X2 (×114) |
| serial | metadata | categorical | *Not specified.* | n=341, missing=0, classes=1, top S1-00397 (×341) |
| temperature | metadata | categorical | *Not specified.* | n=341, missing=0, classes=24, top 45.8122 (×34) |
| timestamp | metadata | categorical | *Not specified.* | n=341, missing=0, classes=341, top 2024-11-04 11:41:24 AM (×1) |
| speed_rpm | metadata | numeric | *Not specified.* | n=341, missing=0, range 13.5–27, mean 22.25 ± 6.457 |
| batch_kg | metadata | numeric | *Not specified.* | n=341, missing=0, range 0.5–1, mean 0.7537 ± 0.2503 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Twelve blending trials with timestamps and process configurations.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- In-Line Pharmaceutical Powder Blending Dataset for Calibration Transfer Algorithm Development and Validation — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/8379rk6rph/files/c5746105-edb7-4a83-9fba-22454854dce4/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Concentrations are design levels. No per-spectrum HPLC values are supplied.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 9 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Ahmed Ramadan; Nicolas Abatzoglou; Ryan Gosselin (2025). In-Line Pharmaceutical Powder Blending Dataset for Calibration Transfer Algorithm Development and Validation. Version 1. https://doi.org/10.17632/8379rk6rph.1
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
- **Content hash:** `f299024a913df23e02e27bb85babbb7857f7a7896a522dececca07ac1030f0b9`
- **Processing hash:** `cf9d8a0eaa71904f6331d5b8a9b5bd3b72195631e0c100dbf95f3da6e75d2426` | **metadata hash:** `02b622bdfc069ba1f9abf61aeedbad4c3e5beb5af698272b92179412ebc6d904`
