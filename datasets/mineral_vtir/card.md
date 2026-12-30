# Datasheet — Caltech and NHM mineral reflectance

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Geology & planetary materials
- **Description:** Caltech and NHM mineral reflectance. Measured source exports on separate native grids.
- **Keywords:** Geology & planetary materials, other
- **Contributor:** Grant, Kathleen; Brodrick, Philip G.; Celestian, Aaron J.; Rossman, George R.; West, A. Joshua

## Composition

- **Alignment:** sample level; 9 sample(s), 27 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–3 (mean 2.25).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | published | *Not specified.* | other | 350–2.499e+04 nm | 20 | 7840 |
| X2 | published_2 | *Not specified.* | other | 350–2.499e+04 nm | 3 | 7840 |
| X3 | published_3 | *Not specified.* | other | 350–2.499e+04 nm | 2 | 7840 |
| X4 | published_4 | *Not specified.* | other | 350–2.499e+04 nm | 2 | 7840 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| mineral | target | categorical | *Not specified.* | n=27, missing=0, classes=7, top albite (×6) |
| size_code | target | categorical | *Not specified.* | n=27, missing=0, classes=3, top 125 (×9) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Caltech and NHM mineral reflectance. Measured source exports on separate native grids.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Caltech/NHM Mineral VTIR Spectral Library — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15305345/files/Caltech-NHM-Mineral-VTIR-SpectralLibrary-2022.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Retain acquisition groups and the original signal convention. Experimental settings are not independent reference assays.
- **Curated views:** M: 1 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Grant, Kathleen; Brodrick, Philip G.; Celestian, Aaron J.; Rossman, George R.; West, A. Joshua (2025). Caltech/NHM Mineral VTIR Spectral Library. Version v1. https://doi.org/10.5281/zenodo.15305345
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
- **Content hash:** `37785252d1493f08ece6422f75a03d09b3964fbb7413cbf78e9ca571bcb3a8f8`
- **Processing hash:** `1fc776e3b1de7e9933d3ba2b18950c1d7b1ea4e5163a5435e8b1f3758ec4da0d` | **metadata hash:** `9868a9a47b5ce31a64ae71152bf9c3281c8b0b48136bd5d17daed68414208766`
