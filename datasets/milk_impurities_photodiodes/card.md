# Datasheet — Milk impurities by eight photodiodes

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Elementary solid and liquid milk recordings from an eight-band sensor. Solid purity labels are matched on timestamp, settings and all eight counts.
- **Keywords:** Food & beverages, VSWIR
- **Contributor:** Pranali Modi; Janvi Bhanushali; Maahi Shah; Dhruvi Dhulia; Madhuri Barochiya

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 42920 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | solid | *Not specified.* | VSWIR | 1–8 index | 23777 | 8 |
| X2 | liquid | *Not specified.* | VSWIR | 1–8 index | 19143 | 8 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| time | metadata | categorical | *Not specified.* | n=42920, missing=0, classes=42920, top 2024-Jun-06_12:34:03.431 (×1) |
| integration | metadata | categorical | *Not specified.* | n=42920, missing=0, classes=1, top 8mS (×42920) |
| current | metadata | categorical | *Not specified.* | n=42920, missing=0, classes=1, top 80nA (×42920) |
| purity | target | categorical | *Not specified.* | n=42920, missing=19144, classes=2, top Impure (×14406) |
| recording | metadata | categorical | *Not specified.* | n=42920, missing=0, classes=9, top pure-milk-powder-patanjali (×4841) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Purity from the labelled solid CSV exports on exact timestamp, integration time, current and detector readings. No labels inferred from filenames.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- A Spectral Dataset of both Liquid and Solid Milk with Impurities for some Milk Impurity Detection — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3gxjgxkg76/files/0dc343e0-7aca-4969-bb3e-adcf360469c2/file_downloaded`
- A Spectral Dataset of both Liquid and Solid Milk with Impurities for some Milk Impurity Detection — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3gxjgxkg76/files/44aa8bb5-7ae5-4913-bc61-0274aa12d9f4/file_downloaded`
- A Spectral Dataset of both Liquid and Solid Milk with Impurities for some Milk Impurity Detection — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3gxjgxkg76/files/5c1871ff-815f-4aa7-a4ce-f20d77c191bd/file_downloaded`
- A Spectral Dataset of both Liquid and Solid Milk with Impurities for some Milk Impurity Detection — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3gxjgxkg76/files/6527d63b-3437-43f5-a3d6-91ca9c484e39/file_downloaded`
- A Spectral Dataset of both Liquid and Solid Milk with Impurities for some Milk Impurity Detection — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3gxjgxkg76/files/7d49738a-be35-45ae-a46d-d292ca6df61a/file_downloaded`
- A Spectral Dataset of both Liquid and Solid Milk with Impurities for some Milk Impurity Detection — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3gxjgxkg76/files/8ebea9ab-5683-4e8e-912e-1c56d97af008/file_downloaded`
- A Spectral Dataset of both Liquid and Solid Milk with Impurities for some Milk Impurity Detection — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3gxjgxkg76/files/a269cf08-3e50-4d9a-93db-a3d437adf574/file_downloaded`
- A Spectral Dataset of both Liquid and Solid Milk with Impurities for some Milk Impurity Detection — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3gxjgxkg76/files/a566343c-58c1-4611-8e2b-a87ec823c9cf/file_downloaded`
- A Spectral Dataset of both Liquid and Solid Milk with Impurities for some Milk Impurity Detection — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3gxjgxkg76/files/b19ac9d6-cc6e-4fef-8440-d8167db0676a/file_downloaded`
- A Spectral Dataset of both Liquid and Solid Milk with Impurities for some Milk Impurity Detection — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3gxjgxkg76/files/b9947190-648a-4609-8653-262c10ba4df6/file_downloaded`
- A Spectral Dataset of both Liquid and Solid Milk with Impurities for some Milk Impurity Detection — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3gxjgxkg76/files/c1fac313-f506-4de9-8254-fe0e74d9d396/file_downloaded`
- A Spectral Dataset of both Liquid and Solid Milk with Impurities for some Milk Impurity Detection — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3gxjgxkg76/files/cba68a45-3b87-418f-a2bd-ba9f2125eb5f/file_downloaded`
- A Spectral Dataset of both Liquid and Solid Milk with Impurities for some Milk Impurity Detection — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3gxjgxkg76/files/e6460c4c-d3db-4a93-8165-eb03b3a1cb8e/file_downloaded`
- A Spectral Dataset of both Liquid and Solid Milk with Impurities for some Milk Impurity Detection — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3gxjgxkg76/files/ec84203d-5ee7-4f12-96ed-04cc33c83377/file_downloaded`
- A Spectral Dataset of both Liquid and Solid Milk with Impurities for some Milk Impurity Detection — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3gxjgxkg76/files/f3b9c901-d367-4707-8ee5-aa470bea44e8/file_downloaded`
- A Spectral Dataset of both Liquid and Solid Milk with Impurities for some Milk Impurity Detection — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3gxjgxkg76/files/feafe8ac-1f01-4cbf-8a9f-0ccd6c5c2019/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Eight indexed bands, no wavelength centers. Repeated readings do not identify independent preparations. Aggregate tables are not additional measurements. Liquid labels are unavailable.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 1 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Pranali Modi; Janvi Bhanushali; Maahi Shah; Dhruvi Dhulia; Madhuri Barochiya (2024). A Spectral Dataset of both Liquid and Solid Milk with Impurities for some Milk Impurity Detection. Version 1. https://doi.org/10.17632/3gxjgxkg76.1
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
- **Content hash:** `1221c2bcbf78b8ce725adbb4cf4e0589f1cd34900c92d2b779d10b573c84c8d7`
- **Processing hash:** `685df7f7b0de2357fc28556f66a04594a87ef3458e8794f9c1c436729a46b4a2` | **metadata hash:** `173b1ae57a6e9b204c478cac7e48ada884941274872632356042f9136f722f82`
