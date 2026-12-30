# Datasheet — Nanhu soil nitrogen

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** Laboratory nitrogen and NIR absorbance for soils from 19 localities.
- **Keywords:** Soil science, NIR
- **Contributor:** Tang Jinkai

## Composition

- **Alignment:** sample level; 457 sample(s), 457 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | nanhu | *Not specified.* | NIR | 901.9–1701 nm | 457 | 228 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| locality | metadata | categorical | *Not specified.* | n=457, missing=0, classes=19, top 未知 (×67) |
| total_nitrogen | target | numeric | g/kg | n=457, missing=0, range 0.04–4.17, mean 1.893 ± 0.9005 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Laboratory nitrogen and NIR absorbance for soils from 19 localities.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset for: GLI-Fusion: A Low-Cost Strategy Integrating Geographical Location Identifiers with Residual Models to Enhance Soil Nitrogen Prediction using Near-Infrared Spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/xbs8xnr76c/files/4ea0493d-4bc9-4c46-a3e0-b5422524e8a2/file_downloaded`
- Dataset for: GLI-Fusion: A Low-Cost Strategy Integrating Geographical Location Identifiers with Residual Models to Enhance Soil Nitrogen Prediction using Near-Infrared Spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/xbs8xnr76c/files/757449a1-7f6f-4f9d-b00c-b664e6fd2916/file_downloaded`
- Dataset for: GLI-Fusion: A Low-Cost Strategy Integrating Geographical Location Identifiers with Residual Models to Enhance Soil Nitrogen Prediction using Near-Infrared Spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/xbs8xnr76c/files/caa5eeee-9780-4a6f-a1c9-2626ee599dbb/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Keep locality groups intact. The separate LUCAS derivative is excluded.
- **Curated views:** M: 1 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Tang Jinkai (2026). Dataset for: GLI-Fusion: A Low-Cost Strategy Integrating Geographical Location Identifiers with Residual Models to Enhance Soil Nitrogen Prediction using Near-Infrared Spectroscopy. Version 1. https://doi.org/10.17632/xbs8xnr76c.1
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
- **Content hash:** `2dbd2afbd892cd7d0e9f495376742d624ddf27f49b58643bec33dd3517ce8622`
- **Processing hash:** `6de25ba0dea1f3d14bb5a46ebaf728be4fe104be98b6840ca5296d7e0f5ad4a5` | **metadata hash:** `eda14916db7e11786ff31efa9c00284dfc3f50688c9f2ea9e51f5587b10bc9fd`
