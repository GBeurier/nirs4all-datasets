# Datasheet — Seven-LED soil reflectance

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** Discrete near infrared soil reflectance with gravimetric moisture.
- **Keywords:** Soil science, NIR
- **Contributor:** ATAĞ, Ahmet Harun; KIZILAY, Ahmet; KADI, Ömer Faruk; ERTURK, Mehtap; NASIBLI, Humbet

## Composition

- **Alignment:** sample level; 15 sample(s), 872 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 21–92 (mean 58.13).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | led | *Not specified.* | NIR | 970–1900 nm | 872 | 7 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| No | metadata | numeric | *Not specified.* | n=872, missing=0, range 1–872, mean 436.5 ± 251.9 |
| soil_type | metadata | categorical | *Not specified.* | n=872, missing=0, classes=5, top T2 (×259) |
| dish | metadata | numeric | *Not specified.* | n=872, missing=0, range 1–3, mean 1.976 ± 0.8136 |
| particle_size_mm | metadata | categorical | *Not specified.* | n=872, missing=102, classes=3, top 2.03.2015 (×360) |
| moisture_pct | target | numeric | %mc | n=872, missing=0, range 0.07–25.26, mean 8.509 ± 5.395 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Discrete near infrared soil reflectance with gravimetric moisture.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Soil Discrete Spectrum — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/21457181/files/Soil-Discrete-Spectrum.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Repeated dish labels and suspect particle size strings are retained.
- **Curated views:** M: 4 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. ATAĞ, Ahmet Harun; KIZILAY, Ahmet; KADI, Ömer Faruk; ERTURK, Mehtap; NASIBLI, Humbet (2026). Soil Discrete Spectrum. Version v1. https://doi.org/10.5281/zenodo.21457181
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.compag.2026.111948](https://doi.org/10.1016/j.compag.2026.111948)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `3bb46764c80b00a45abc856a0876d8b1a2f4002f581095d875db8f18a3b35366`
- **Processing hash:** `8e6c3b242837dfae1dcd9a9a2dd5695294cf0521fe6f6c4c057cd54f76ec3fba` | **metadata hash:** `4d6c628d974f73756d0c7e91e27c7de67dce6cd42055f75f5dbc3628ecf3a056`
