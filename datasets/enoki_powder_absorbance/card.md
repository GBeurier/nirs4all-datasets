# Datasheet — Enoki powder spectral absorbance

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Two assay-specific absorbance views, 75 rows each. Laboratory references accompany the same row of each worksheet.
- **Keywords:** Food & beverages, VSWIR
- **Contributor:** Kusumiyati Kusumiyati; Mochamad Arief Soleh; Bambang Nurhadi

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 150 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | water content | *Not specified.* | VSWIR | 381–1065 none | 75 | 229 |
| X2 | Antioxidant | *Not specified.* | VSWIR | 381–1065 none | 75 | 229 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| local_number | metadata | categorical | *Not specified.* | n=150, missing=0, classes=50, top 1 (×4) |
| water_content | target | numeric | % | n=150, missing=75, range 77.48–82.11, mean 79.46 ± 1.22 |
| project_row_code | metadata | categorical | *Not specified.* | n=150, missing=0, classes=75, top 56 (×2) |
| antioxidant_activity | target | numeric | mg/L | n=150, missing=75, range 1897–1.182e+04, mean 5666 ± 2897 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- **original** (documented, not applied): calibration: 100, Prediction: 50

## Collection process

- **Reference method:** Laboratory values in column C next to absorbance. Units from the laboratory summaries. Assay methods and water basis unknown. Model predictions excluded.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Near infrared spectral dataset of enoki powder — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/wxf3hf9d89/files/7ee35350-eeeb-4bb7-a2e0-20ad1ab00178/file_downloaded`
- Near infrared spectral dataset of enoki powder — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/wxf3hf9d89/files/a19bb0d4-2330-4fe9-90f4-063c91cf65db/file_downloaded`
- Near infrared spectral dataset of enoki powder — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/wxf3hf9d89/files/c4e9e409-14f3-407f-b371-c2d04813ca3a/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Thirty-three profiles coincide exactly across views. Local numbers restart by partition. Project row codes conflict with other sheets and are not shared sample identities. Wavelength units are unspecified.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 2 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Kusumiyati Kusumiyati; Mochamad Arief Soleh; Bambang Nurhadi (2024). Near infrared spectral dataset of enoki powder. Version 1. https://doi.org/10.17632/wxf3hf9d89.1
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
- **Content hash:** `40000f0d553f331befbea380a948d6afda65ca8865e6810ecd792be2d4e9279b`
- **Processing hash:** `f79298984dba0757a8547f9af1fecc146d46c6b9dae6fbfef3619c0a3c521ca3` | **metadata hash:** `ed00e58c35b4d5196757482fda499053af1ce3cfc8bbe8915dc0078f0507db5b`
