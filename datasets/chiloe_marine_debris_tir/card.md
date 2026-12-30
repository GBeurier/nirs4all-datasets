# Datasheet — Thermal reflectance of marine debris and natural materials from Chiloé

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Water
- **Description:** HyLogger-3 thermal infrared reflectance. The collection includes sand and debris such as buoys, ropes, nets and Styrofoam. Each row retains the source event, coordinates, sample code, beach and any inside or outside suffix.
- **Keywords:** Water, TIR
- **Contributor:** Tomás Acuña-Ruz; Cristian Mattar B

## Composition

- **Alignment:** sample level; 76 sample(s), 76 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Thermal infrared | HyLogger-3 | TIR | 6000–1.45e+04 nm | 76 | 341 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Event 2 | metadata | categorical | *Not specified.* | n=76, missing=0, classes=61, top n37 (×2) |
| Event | metadata | categorical | *Not specified.* | n=76, missing=0, classes=61, top Chiloe_n37 (×2) |
| Latitude | metadata | numeric | degrees | n=76, missing=0, range -42.68–-42.51, mean -42.59 ± 0.06261 |
| Longitude | metadata | numeric | degrees | n=76, missing=0, range -73.78–-73.43, mean -73.54 ± 0.1222 |
| Sample ID | metadata | categorical | *Not specified.* | n=76, missing=0, classes=76, top alga (×1) |
| beach | metadata | categorical | *Not specified.* | n=76, missing=0, classes=9, top Punta Cuem (×30) |
| surface | metadata | categorical | *Not specified.* | n=76, missing=46, classes=2, top inside (×15) |
| event_prefix | metadata | categorical | *Not specified.* | n=76, missing=0, classes=8, top n (×38) |
| material_origin | target | categorical | *Not specified.* | n=76, missing=5, classes=2, top anthropogenic_debris (×58) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Manual reading of the seven labelled HyLogger trays in Acuna_pictures.zip, matching object tags to PANGAEA event codes for sediment versus anthropogenic debris. Uncertain and out-of-scope tags are missing.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Thermal infrared spectral database of marine litter debris in Archipelago of Chiloé, Chile — kind `url`, access `open`, license CC-BY-4.0: `https://doi.pangaea.de/10.1594/PANGAEA.919536?format=textfile`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** 76 signatures correspond to 61 events, including 15 inside/outside pairs. Negative reflectances are retained. The source does not map every event code to a material class. The event prefix is not a class label. Keep source codes and label-related fields out of predictors.
- **Curated views:** M: 4 fields, Y: 1 fields, passport: 4 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Tomás Acuña-Ruz; Cristian Mattar B (2020). Thermal infrared spectral database of marine litter debris in Archipelago of Chiloé, Chile. Version 10.1594/PANGAEA.919536. https://doi.org/10.1594/PANGAEA.919536
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.rse.2018.08.008](https://doi.org/10.1016/j.rse.2018.08.008)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `9d8bcdd0224e352b0a1763f5a6442ac1f353119f5f2958081cc4a67c44058b83`
- **Processing hash:** `db792c52e1c6004af8674e4d627f83d5338888de4704ec9dbe64a90694d5ae2d` | **metadata hash:** `ef600f7ac1ac71a8cfbe9a0871de5a8e9bff1da5c2f3dac7983e8d93573389ba`
