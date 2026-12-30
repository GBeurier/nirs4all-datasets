# Datasheet — Songhua and Yellow River ice

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Water
- **Description:** Paired reflectance and target radiance across freeze-up and break-up.
- **Keywords:** Water, VSWIR
- **Contributor:** Xu, Weimeng; Su, Hongjun

## Composition

- **Alignment:** sample level; 381 sample(s), 762 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | freeze_reflectance | HR-1024i | VSWIR | 350–2500 nm | 298 | 1076 |
| X2 | freeze_radiance | HR-1024i | VSWIR | 350–2500 nm | 298 | 1076 |
| X3 | breakup_reflectance | HR-1024i | VSWIR | 350–2500 nm | 83 | 1076 |
| X4 | breakup_radiance | HR-1024i | VSWIR | 350–2500 nm | 83 | 1076 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| river | metadata | categorical | *Not specified.* | n=381, missing=0, classes=2, top Yellow (×266) |
| period | target | categorical | *Not specified.* | n=381, missing=0, classes=2, top Freeze-up 2025 (×298) |
| date | metadata | numeric | *Not specified.* | n=381, missing=0, range 2.025e+07–2.026e+07, mean 2.025e+07 ± 3775 |
| spectrum_file | metadata | categorical | *Not specified.* | n=381, missing=0, classes=381, top RI202603080000.sig (×1) |
| photo_file | metadata | categorical | *Not specified.* | n=381, missing=0, classes=381, top RI202603080000.jpg (×1) |
| location | metadata | categorical | *Not specified.* | n=381, missing=1, classes=4, top Riverbank (×305) |
| tier1_main | metadata | categorical | *Not specified.* | n=381, missing=0, classes=12, top Border ice (×187) |
| tier1_group | metadata | categorical | *Not specified.* | n=381, missing=0, classes=3, top Main (×362) |
| shape | metadata | categorical | *Not specified.* | n=381, missing=25, classes=69, top Smooth (×70) |
| bubble | metadata | categorical | *Not specified.* | n=381, missing=308, classes=6, top Dense, small (×30) |
| color | metadata | categorical | *Not specified.* | n=381, missing=6, classes=8, top White (×125) |
| tier2_color | target | categorical | *Not specified.* | n=381, missing=9, classes=3, top Yellow (×150) |
| longitude | metadata | numeric | *Not specified.* | n=381, missing=1, range 40.24–130.8, mean 110.5 ± 19.94 |
| latitude | metadata | numeric | *Not specified.* | n=381, missing=1, range 40.25–111.1, mean 46.6 ± 16.84 |
| capture_time | metadata | categorical | *Not specified.* | n=381, missing=0, classes=54, top 12/08/2025 10:50:35AM (×26) |
| instrument | metadata | categorical | *Not specified.* | n=381, missing=0, classes=1, top HI: 9222134 (HR-1024i) (×381) |
| bands_numbers | metadata | numeric | *Not specified.* | n=381, missing=0, range 1076–1076, mean 1076 ± 0 |
| session | metadata | categorical | *Not specified.* | n=381, missing=0, classes=26, top Yellow_20251208 (×38) |
| ice_class | target | categorical | *Not specified.* | n=381, missing=2, classes=11, top Border ice (×187) |
| surface | target | categorical | *Not specified.* | n=381, missing=2, classes=20, top Border ice (×186) |
| longitude_sig | metadata | numeric | *Not specified.* | n=381, missing=1, range 108.6–130.8, mean 115 ± 8.13 |
| latitude_sig | metadata | numeric | *Not specified.* | n=381, missing=1, range 40.24–47.06, mean 42.16 ± 2.552 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Paired reflectance and target radiance across freeze-up and break-up.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- A Field Hyperspectral Dataset of River Ice Types Across Freeze-up and Break-up period — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/21640048/files/2025Freeze-upPeriodSVCSpectralDataSummary.xlsx?download=1`
- A Field Hyperspectral Dataset of River Ice Types Across Freeze-up and Break-up period — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/21640048/files/2026Break-upPeriodSVCSpectralDataSummary.xlsx?download=1`
- A Field Hyperspectral Dataset of River Ice Types Across Freeze-up and Break-up period — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/21640048/files/S2.rar?download=1`
- A Field Hyperspectral Dataset of River Ice Types Across Freeze-up and Break-up period — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/21640048/files/master_metadata.csv?download=1`
- A Field Hyperspectral Dataset of River Ice Types Across Freeze-up and Break-up period — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/21640048/files/pictures.rar?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Group views of each acquisition and hold out complete sessions.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 17 fields, Y: 3 fields, passport: 3 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Xu, Weimeng; Su, Hongjun (2026). A Field Hyperspectral Dataset of River Ice Types Across Freeze-up and Break-up period. Version 1.0. https://doi.org/10.5281/zenodo.21640048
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
- **Content hash:** `79ee13807f70fbaa4c1f57c0e6fe00704493b78073701fbb8e64d6e3675c04a0`
- **Processing hash:** `376b21285c6ecbd348e68230a58610614f08a43c1a1931e84026a8ec8cd483b2` | **metadata hash:** `262f1379e29088061f412c9a4a01594933f5a164aabd6605f50e4a199c093fb3`
