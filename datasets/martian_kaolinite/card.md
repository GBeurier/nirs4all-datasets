# Datasheet — Mars kaolinite survey

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Geology & planetary materials
- **Description:** Martian spectra from Nili Fossae, Mawrth Vallis and Leighton Crater.
- **Keywords:** Geology & planetary materials, NIR
- **Contributor:** Javier Cuadros; Christian Mavris; Jose Miguel Nieto; Saverio Fiore; Janice Bishop; Joseph Michalski

## Composition

- **Alignment:** sample level; 56 sample(s), 56 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | nili_raw | CRISM | NIR | 1021–2609 nm | 12 | 242 |
| X2 | nili | CRISM | NIR | 1054–2602 nm | 5 | 236 |
| X3 | mawrth_raw | CRISM | NIR | 1–242 index | 18 | 242 |
| X4 | mawrth | CRISM | NIR | 1054–2662 nm | 6 | 245 |
| X5 | mawrth_kmn | CRISM | NIR | 1001–2602 nm | 3 | 244 |
| X6 | leighton_raw | CRISM | NIR | 1–242 index | 7 | 242 |
| X7 | leighton | CRISM | NIR | 1054–2662 nm | 5 | 245 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| region | metadata | categorical | *Not specified.* | n=56, missing=0, classes=3, top Mawrth Vallis (×27) |
| mars_label | metadata | categorical | *Not specified.* | n=56, missing=0, classes=56, top 3fb9~~2 (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Martian spectra from Nili Fossae, Mawrth Vallis and Leighton Crater.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Data for: Abundance and composition of kaolinite on Mars: Information from NIR spectra of rocks from acid-alteration environments, Riotinto, SE Spain — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/8nh8stpxrt/files/f94b9158-e19d-48a1-92bc-c418e9de1c33/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Keep the regional groups intact. Two subtables have only positional channels.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Javier Cuadros; Christian Mavris; Jose Miguel Nieto; Saverio Fiore; Janice Bishop; Joseph Michalski (2019). Data for: Abundance and composition of kaolinite on Mars: Information from NIR spectra of rocks from acid-alteration environments, Riotinto, SE Spain. Version 1. https://doi.org/10.17632/8nh8stpxrt.1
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
- **Content hash:** `50cc98cb70b1f75b1fd85a6a38d5aaca32bab423971134e56032c45605390bb9`
- **Processing hash:** `d60f1d5e10c701de74a018ec83c72afe62bb3904f8a9f72ff795cbfccc85a7eb` | **metadata hash:** `b36b761e309335da463a664075e6373841fda55e5b10c7390c4ca8d7ed7e5c3c`
