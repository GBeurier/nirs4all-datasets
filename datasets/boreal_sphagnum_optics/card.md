# Datasheet — Boreal Sphagnum moss reflectance

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plant ecology & vegetation
- **Description:** Version 3 raw and smoothed reflectance, species, elapsed time and gravimetric moisture on Finnish moss specimens.
- **Keywords:** Plant ecology & vegetation, VSWIR
- **Contributor:** Sini-Selina Salko; Jussi Juola; Iuliia Burdun; Harri Vasander; Aarne Hovi; Miina Rautiainen

## Composition

- **Alignment:** sample level; 90 sample(s), 720 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 4–4 (mean 4).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | raw | FieldSpec 4 | VSWIR | 350–2500 nm | 360 | 2151 |
| X2 | smoothed | FieldSpec 4 | VSWIR | 350–2500 nm | 360 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Sample | metadata | categorical | *Not specified.* | n=360, missing=0, classes=360, top Sphagnum_angustifolium_10_0h (×1) |
| Species | target | categorical | *Not specified.* | n=360, missing=0, classes=9, top Sphagnum angustifolium (×40) |
| specimen_number | metadata | numeric | *Not specified.* | n=360, missing=0, range 1–10, mean 5.5 ± 2.876 |
| Moisture_percent | metadata | numeric | *Not specified.* | n=360, missing=0, range 33.33–99.15, mean 87.15 ± 10.35 |
| Time | target | categorical | *Not specified.* | n=360, missing=0, classes=4, top 0h (×90) |
| Location | metadata | categorical | *Not specified.* | n=360, missing=0, classes=4, top Luutasuo_Loppi (×120) |
| verified_moisture | target | numeric | % | n=360, missing=4, range 33.33–99.15, mean 87.12 ± 10.4 |
| raw_group | metadata | categorical | *Not specified.* | n=360, missing=0, classes=358, top 81cbdc8ffb28b6420040689507be0acb9c2554994acc64ea814e25d4b08c0eba (×2) |
| smoothed_group | metadata | categorical | *Not specified.* | n=360, missing=0, classes=358, top 325e964212090ecd636227916150d7d34a3ed64f57dc503c050e3cd388c22a37 (×2) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Version 3 raw and smoothed reflectance, species, elapsed time and gravimetric moisture on Finnish moss specimens.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Reflectance spectra of nine boreal Sphagnum moss species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/wm5fcxdmzd/files/bcff4779-0da1-4714-8309-e6c579b7cd09/file_downloaded`
- Reflectance spectra of nine boreal Sphagnum moss species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/wm5fcxdmzd/files/c59de424-84bb-466e-b6cb-c192899ecb96/file_downloaded`
- Reflectance spectra of nine boreal Sphagnum moss species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/wm5fcxdmzd/files/36f1e077-07d1-4e47-a473-1a045737e29e/file_downloaded`
- Reflectance spectra of nine boreal Sphagnum moss species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/wm5fcxdmzd/files/25e1ddc9-fc7e-440a-b0c0-d51c71f7ef68/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Only version 3 assignments and moisture are used. Version 1 spectra are checked without joining across releases. Four ambiguous moisture assignments remain metadata.
- **Curated views:** M: 7 fields, Y: 2 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Sini-Selina Salko; Jussi Juola; Iuliia Burdun; Harri Vasander; Aarne Hovi; Miina Rautiainen (2023). Reflectance spectra of nine boreal Sphagnum moss species. Version 1. https://doi.org/10.17632/wm5fcxdmzd.1
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1002/ece3.10197](https://doi.org/10.1002/ece3.10197)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `035e8069271af2549dc75a9ff171b781e9e945d956d4e86a12fde42d93e170df`
- **Processing hash:** `735edb85e4f969f2c01d859abcfe5a8001c04e74ac78fea755ddf864bbb14fbc` | **metadata hash:** `79a6e4c24242e92d847282456399bd8609cb292c7a510b57f7a826bd7b6c43f9`
