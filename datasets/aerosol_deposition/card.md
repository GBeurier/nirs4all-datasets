# Datasheet — Ammonium sulfate aerosol deposits

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Infrared absorbance of aerosol deposits on zinc selenide.
- **Keywords:** Chemistry, MIR
- **Contributor:** Dudani, Nikunj; Takahama, Satoshi

## Composition

- **Alignment:** sample level; 11 sample(s), 11 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | deposits | Vertex 80 | MIR | 700.1–3996 cm-1 | 11 | 1710 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| thickness_cm | target | numeric | cm | n=11, missing=0, range 4.93e-08–1.78e-06, mean 8.65e-07 ± 5.835e-07 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Infrared absorbance of aerosol deposits on zinc selenide.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Supplementary files for paper: "Design and fabrication of an electrostatic precipitator for infrared spectroscopy" in Atmospheric Measurement Techniques, 2022. — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/7005320/files/absorbance_table.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Thickness is a theoretical estimate from particle counts.
- **Curated views:** M: 1 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Dudani, Nikunj; Takahama, Satoshi (2022). Supplementary files for paper: "Design and fabrication of an electrostatic precipitator for infrared spectroscopy" in Atmospheric Measurement Techniques, 2022. Version v1. https://doi.org/10.5281/zenodo.7005320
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
- **Content hash:** `8b8d8468bba3e1e7ab4cb21007ae584e28b72f2f53b8dc8f96cc7088bb6dcb29`
- **Processing hash:** `9f144495e86ff4f6bd2205cbb51e7c0d67c603a4b252ea979190240cd732e9d9` | **metadata hash:** `c3d2f261c2ea95616144f99fe1d3cd9360eec3d4571afeff13281a227fa1a496`
