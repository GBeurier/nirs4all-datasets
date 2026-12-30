# Datasheet — Soil core profile imaging

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** Native SWIR band indices with paired texture and carbon or nitrogen tables.
- **Keywords:** Soil science, hyperspectral
- **Contributor:** Preston Sorenson; Sylvie Quideau; Miles Dyck; Benoit Rivard

## Composition

- **Alignment:** sample level; 200 sample(s), 400 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | texture | SisuROCK | hyperspectral | 1–256 index | 200 | 256 |
| X2 | tcn | SisuROCK | hyperspectral | 1–256 index | 200 | 256 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| sample | metadata | numeric | *Not specified.* | n=200, missing=0, range 1–360, mean 180.5 ± 133.5 |
| clay | target | numeric | % | n=200, missing=0, range 10.54–62.11, mean 27.54 ± 6.819 |
| silt | target | numeric | % | n=200, missing=0, range 14.19–45.92, mean 34.96 ± 4.902 |
| sand | target | numeric | % | n=200, missing=0, range 6.386–74.41, mean 37.5 ± 6.98 |
| fines | target | numeric | % | n=200, missing=0, range 28.14–94.35, mean 67.18 ± 6.756 |
| tn | target | numeric | *Not specified.* | n=200, missing=0, range 0.02–0.52, mean 0.1039 ± 0.0978 |
| tc | target | numeric | *Not specified.* | n=200, missing=0, range 0.23–6.87, mean 1.077 ± 1.165 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Native SWIR band indices with paired texture and carbon or nitrogen tables.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Data for: Distribution Mapping of Soil Profile Carbon and Nitrogen With Laboratory Imaging Spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/z4j4358356/files/30ebff1e-de80-4363-9038-ba5b9e97e1b2/file_downloaded`
- Data for: Distribution Mapping of Soil Profile Carbon and Nitrogen With Laboratory Imaging Spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/z4j4358356/files/c4477d4e-bf78-4e6c-96ae-f720f40b1c38/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Four matching sample labels have different curves. Use each reference only with its own view. No physical wavelengths or depth key supplied.
- **Curated views:** M: 1 fields, Y: 6 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Preston Sorenson; Sylvie Quideau; Miles Dyck; Benoit Rivard (2019). Data for: Distribution Mapping of Soil Profile Carbon and Nitrogen With Laboratory Imaging Spectroscopy. Version 1. https://doi.org/10.17632/z4j4358356.1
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
- **Content hash:** `a0a84db6b4e7677ab5b68832f7abeecb0981f4418f648c03a629cb2c6af6a563`
- **Processing hash:** `c5d81ef4e0cb03e98abe855ebc0c563374dd849088655e1925194f2a7c7e6687` | **metadata hash:** `4af5496447a9b355817b1e774878c6447baae04bd61fa40b3cbd059e86b61bfd`
