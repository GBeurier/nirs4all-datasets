# Datasheet — Northern Finland forest floor

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plant ecology & vegetation
- **Description:** Raw and smoothed reflectance with quadrat measurements and forest site types.
- **Keywords:** Plant ecology & vegetation, VSWIR
- **Contributor:** Kening Huang; Samu Lassila; Aarne Hovi

## Composition

- **Alignment:** sample level; 135 sample(s), 270 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | raw | FieldSpec 4 | VSWIR | 350–2500 nm | 135 | 2151 |
| X2 | smoothed | FieldSpec 4 | VSWIR | 350–2500 nm | 135 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Plot_ID | metadata | categorical | *Not specified.* | n=270, missing=0, classes=45, top SO18 (×6) |
| Quadrat_ID | metadata | categorical | *Not specified.* | n=270, missing=0, classes=3, top a (×90) |
| SM_NorthWest_percent | target | numeric | % | n=270, missing=6, range 4.4–58.5, mean 26.12 ± 11.17 |
| SM_NorthEast_percent | target | numeric | % | n=270, missing=6, range 4.4–114.2, mean 28.2 ± 16.25 |
| SM_Center_percent | target | numeric | % | n=270, missing=6, range 4.8–98.9, mean 29.2 ± 16.28 |
| SM_SouthWest_percent | target | numeric | % | n=270, missing=6, range 5.3–119.9, mean 27.49 ± 14.58 |
| SM_SouthEast_percent | target | numeric | % | n=270, missing=6, range 4.6–118.5, mean 27.84 ± 16.61 |
| SM_NorthWest_mV | metadata | numeric | *Not specified.* | n=270, missing=6, range 103–940, mean 497.3 ± 197.5 |
| SM_NorthEast_mV | metadata | numeric | *Not specified.* | n=270, missing=6, range 103–1129, mean 514.2 ± 229.9 |
| SM_Center_mV | metadata | numeric | *Not specified.* | n=270, missing=6, range 108–1098, mean 531.2 ± 231.9 |
| SM_SouthWest_mV | metadata | numeric | *Not specified.* | n=270, missing=6, range 116–1140, mean 510.3 ± 214.4 |
| SM_SouthEast_mV | metadata | numeric | *Not specified.* | n=270, missing=6, range 105–1137, mean 508.4 ± 227.7 |
| CF_graminoids | target | numeric | *Not specified.* | n=270, missing=0, range 0–0.13, mean 0.008222 ± 0.01904 |
| CF_other_herbaceous_plants | target | numeric | *Not specified.* | n=270, missing=0, range 0–0.98, mean 0.06222 ± 0.1805 |
| CF_woody_stemmed_plants | target | numeric | *Not specified.* | n=270, missing=0, range 0–0.85, mean 0.3453 ± 0.2104 |
| CF_tree_seedlings | target | numeric | *Not specified.* | n=270, missing=0, range 0–0.13, mean 0.004296 ± 0.01486 |
| CF_mosses | target | numeric | *Not specified.* | n=270, missing=0, range 0–0.61, mean 0.167 ± 0.1404 |
| CF_lichens | target | numeric | *Not specified.* | n=270, missing=0, range 0–0.9, mean 0.1386 ± 0.2111 |
| CF_bare_peat_or_humus | target | numeric | *Not specified.* | n=270, missing=0, range 0–0.03, mean 0.001037 ± 0.004443 |
| CF_litter | target | numeric | *Not specified.* | n=270, missing=0, range 0–0.71, mean 0.2154 ± 0.1268 |
| CF_mineral_soil_or_stone | target | numeric | *Not specified.* | n=270, missing=0, range 0–0.38, mean 0.005778 ± 0.0412 |
| CF_unidentified | target | numeric | *Not specified.* | n=270, missing=0, range 0–0.17, mean 0.05215 ± 0.0355 |
| Site | metadata | categorical | *Not specified.* | n=270, missing=0, classes=2, top Värriö (×180) |
| Site_type | target | categorical | *Not specified.* | n=270, missing=0, classes=6, top Xeric (×72) |
| Date | metadata | categorical | *Not specified.* | n=270, missing=0, classes=12, top 2025-07-04 (×54) |
| SWIR_class | metadata | numeric | *Not specified.* | n=270, missing=135, range 0–2, mean 0.3037 ± 0.5501 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Raw and smoothed reflectance with quadrat measurements and forest site types.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Understory spectral library and corresponding forest attributes in northern Finland — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/z4tydbn245/files/13400774-9582-45ee-aa5a-04eaba037bca/file_downloaded`
- Understory spectral library and corresponding forest attributes in northern Finland — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/z4tydbn245/files/17183e55-e470-4594-b3d6-ba41b8f0eee4/file_downloaded`
- Understory spectral library and corresponding forest attributes in northern Finland — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/z4tydbn245/files/3228c2d0-bad4-4a88-9f80-04a9828687df/file_downloaded`
- Understory spectral library and corresponding forest attributes in northern Finland — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/z4tydbn245/files/79d4d64b-23ea-4641-963d-aa2e3fadb111/file_downloaded`
- Understory spectral library and corresponding forest attributes in northern Finland — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/z4tydbn245/files/859a0369-6111-4a4a-b192-dc947ffcd5e8/file_downloaded`
- Understory spectral library and corresponding forest attributes in northern Finland — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/z4tydbn245/files/9544a0e9-26ce-4fde-b943-6839973dbe4d/file_downloaded`
- Understory spectral library and corresponding forest attributes in northern Finland — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/z4tydbn245/files/df59f283-b219-486c-80af-8eb7cd66a169/file_downloaded`
- Understory spectral library and corresponding forest attributes in northern Finland — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/z4tydbn245/files/e0569db1-bf09-438f-a212-f36550c370e1/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Keep all quadrats of one plot together. Smoothed spectra have masked bands.
- **Curated views:** M: 9 fields, Y: 16 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Kening Huang; Samu Lassila; Aarne Hovi (2026). Understory spectral library and corresponding forest attributes in northern Finland. Version 1. https://doi.org/10.17632/z4tydbn245.1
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
- **Content hash:** `f57a04d3aa8600c1f4e947c4f4854e972e93dd9ec90c37dd0c8f4ddfa4e5279b`
- **Processing hash:** `7429cbf70dbfa39812097f79ad1d2461c42edf995e015b9427236c86b5dce87c` | **metadata hash:** `8a8946e92a4f22f1c1c340a998d65ff27cce99889a22e313d07fb81b1eb4f1a8`
