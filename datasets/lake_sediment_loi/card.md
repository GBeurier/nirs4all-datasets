# Datasheet — Lake sediment reflectance and loss on ignition

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** lacustrine sediments
- **Description:** Reflectance spectra and gravimetric organic matter references from six lakes. The source reports 537 observations and 536 distinct sample codes. Both rows sharing a disputed code keep their spectra and have a missing LOI target. Group by sample code and hold out entire lakes when assessing transfer across lakes.
- **Keywords:** sediment, lakes, loss on ignition, organic matter, NIR
- **Contributor:** Francisco Javier Ancin-Murguzur et al.

## Composition

- **Alignment:** sample level; 536 sample(s), 537 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–2 (mean 1.002).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Sediment reflectance | *Not specified.* | NIR | 350–2500 nm | 537 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| LOI | target | numeric | % | n=536, missing=1, range 1.039–84.99, mean 32.38 ± 24.79 |
| Lake | metadata | categorical | *Not specified.* | n=536, missing=0, classes=6, top Gauptjern (×136) |
| key_conflict | metadata | categorical | *Not specified.* | n=536, missing=0, classes=2, top 0 (×535) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Gravimetric loss on ignition at 550 °C
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- DataverseNO version 1.2 — kind `dataverse`, access `open`, license CC0-1.0: `10.18710/OJC4TH`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** *Not specified.*
- **Curated views:** M: 2 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Cite the deposit and report the two masked references.
- **Access policy:** Open download from DataverseNO.

### Related publications

- *No related publication.*

## Distribution

- **License:** CC0-1.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** CC0 1.0 as declared by DataverseNO version 1.2.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `818bf47900c3c2a7d6aff1fbf0f03984940859ea05b710bfd72ffcdb0968877b`
- **Processing hash:** `55a524a224a4457daca21c58abf404be9a9f5886d50e3048d60c4aabb92189d5` | **metadata hash:** `ca82dac8de0b11fc07efe8819e27bc9a400b13bf35757d539a6ee9f329291aac`
