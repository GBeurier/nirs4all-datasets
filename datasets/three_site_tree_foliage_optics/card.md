# Datasheet — Leaf and needle optics at three northern and central European sites

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plant ecology & vegetation
- **Description:** Four published directional-hemispherical reflectance and transmittance tables from the 2019–2020 foliage campaigns.
- **Keywords:** Plant ecology & vegetation, VSWIR
- **Contributor:** Aarne Hovi; Jussi Juola; Lucie Homolová; Petr Lukeš; Miina Rautiainen

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 1068 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | reflectance_A | FieldSpec 4 | VSWIR | 350–2500 nm | 267 | 2151 |
| X2 | reflectance_B | FieldSpec 4 | VSWIR | 350–2500 nm | 267 | 2151 |
| X3 | transmittance_A | FieldSpec 4 | VSWIR | 350–2500 nm | 267 | 2151 |
| X4 | transmittance_B | FieldSpec 4 | VSWIR | 350–2500 nm | 267 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| file_row | metadata | categorical | *Not specified.* | n=1068, missing=0, classes=267, top 10 (×4) |
| source_table | metadata | categorical | *Not specified.* | n=1068, missing=0, classes=4, top reflectance_A (×267) |
| reading | metadata | categorical | *Not specified.* | n=1068, missing=0, classes=1068, top reflectance_A:10 (×1) |
| canopy_species | target | categorical | *Not specified.* | n=1068, missing=564, classes=5, top PI_AB (×216) |
| needle_cohort | target | categorical | *Not specified.* | n=1068, missing=708, classes=2, top c1 (×180) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Sample-list species of the five published upper-canopy groups only, using row order corroborated by Hovi et al. (2022), Table S1.6 and Figs. S1.6–S1.7. No individual identity verified. Current-year or one-year-old needle cohort for published upper-canopy spruce and pine groups only, using corroborated group order.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Tree leaf and needle spectra for three sites in northern and central Europe — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/t5f554s7cn/files/26d09a47-e1d5-436e-a19f-e1b36a1ad1e3/file_downloaded`
- Tree leaf and needle spectra for three sites in northern and central Europe — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/t5f554s7cn/files/2b85fce3-e0b8-48ba-acad-a43f9b4e2346/file_downloaded`
- Tree leaf and needle spectra for three sites in northern and central Europe — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/t5f554s7cn/files/36dbe969-d17e-40fd-9e7f-ffe79bf8bbdd/file_downloaded`
- Tree leaf and needle spectra for three sites in northern and central Europe — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/t5f554s7cn/files/4c194084-badf-4cdc-97cf-63f8abf1043c/file_downloaded`
- Tree leaf and needle spectra for three sites in northern and central Europe — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/t5f554s7cn/files/51810de9-72ae-48ab-b669-b1f4223ba611/file_downloaded`
- Tree leaf and needle spectra for three sites in northern and central Europe — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/t5f554s7cn/files/a35fb97b-2d41-481f-a641-bb68bd55c6ba/file_downloaded`
- Tree leaf and needle spectra for three sites in northern and central Europe — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/t5f554s7cn/files/bbee0b0c-0f78-4c9f-b48c-269d6307de3a/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** No shared identifiers. Upper-canopy groups only, using the order corroborated by published summaries. No individual assays, tree links or pairing between modes. Keep source codes and label-related fields out of predictors.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 2 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Aarne Hovi; Jussi Juola; Lucie Homolová; Petr Lukeš; Miina Rautiainen (2022). Tree leaf and needle spectra for three sites in northern and central Europe. Version 1. https://doi.org/10.17632/t5f554s7cn.1
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.14214/sf.10683](https://doi.org/10.14214/sf.10683)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `b9c3d18c4ab2e59dddce90f9418f7d84684650f4381f13a9656db76924e24f8d`
- **Processing hash:** `07ccbe109e8bf808e4fe682d3b1fcab364253f760d61a99900ad6f45a0f55dca` | **metadata hash:** `a2c42cc08de91e07bf086901dd3a2b8402309d85d069f88a7540ca9f0424b736`
