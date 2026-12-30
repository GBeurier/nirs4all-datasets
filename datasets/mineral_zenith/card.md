# Datasheet — Pure mineral illumination series

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Geology & planetary materials
- **Description:** Measured mineral spectra at nine zenith angles with five repeated readings.
- **Keywords:** Geology & planetary materials, VSWIR
- **Contributor:** Tingxuan Jiang; Harald van der Werff; Frank van Ruitenbeek; Caroline Lievens; Mark van der Meijde

## Composition

- **Alignment:** sample level; 7 sample(s), 315 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 45–45 (mean 45).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | pure | FieldSpec 3 | VSWIR | 350–2500 nm | 270 | 2151 |
| X2 | kao | FieldSpec 3 | VSWIR | 350–449 nm | 45 | 100 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| mineral | target | categorical | *Not specified.* | n=315, missing=0, classes=7, top brx (×45) |
| zenith | target | numeric | ° | n=315, missing=0, range 5–85, mean 45 ± 25.86 |
| repeat | metadata | categorical | *Not specified.* | n=315, missing=0, classes=5, top 1 (×63) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Measured mineral spectra at nine zenith angles with five repeated readings.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Effects of changing illumination zenith on mineral spectra — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/d2d5pccps9/files/1171f3c3-8d9b-4260-aae7-f7442308f1f0/file_downloaded`
- Effects of changing illumination zenith on mineral spectra — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/d2d5pccps9/files/174eb8d0-e0ae-4cfe-87be-dc725fd0d604/file_downloaded`
- Effects of changing illumination zenith on mineral spectra — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/d2d5pccps9/files/34da978a-c884-45a7-98f0-ea74143b91e9/file_downloaded`
- Effects of changing illumination zenith on mineral spectra — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/d2d5pccps9/files/ae69c508-9ccd-42e1-a752-99bf6aef1300/file_downloaded`
- Effects of changing illumination zenith on mineral spectra — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/d2d5pccps9/files/b9795043-8fa8-42af-9cd6-9aadcdc980dd/file_downloaded`
- Effects of changing illumination zenith on mineral spectra — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/d2d5pccps9/files/c47e4ccf-2978-40ad-95a8-031697430c5c/file_downloaded`
- Effects of changing illumination zenith on mineral spectra — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/d2d5pccps9/files/d8d67b18-e0cb-4e96-a9c6-dabbadbbf3c6/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Only 350 to 449 nm is populated for kaolinite. Linear mixtures and duplicate copies are excluded.
- **Curated views:** M: 2 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Tingxuan Jiang; Harald van der Werff; Frank van Ruitenbeek; Caroline Lievens; Mark van der Meijde (2022). Effects of changing illumination zenith on mineral spectra. Version 2. https://doi.org/10.17632/d2d5pccps9.2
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
- **Content hash:** `edbab794a9ec317c35de9b9c1a18f08991dfd1736048aee5dedf68989ad723a8`
- **Processing hash:** `4d182bb12258df9e2165639154900b90dc8866501e345f948eb21920eb13b0bf` | **metadata hash:** `b60372f2795d380446a91d3838c5d811498b1e8f2c780b1c0307e2e9369807d5`
