# Datasheet — Glucose Raman sequences

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Recorded Raman sequences at ten and fourteen nominal glucose levels.
- **Keywords:** Chemistry, Raman
- **Contributor:** Trí Ngô Quang

## Composition

- **Alignment:** sample level; 24 sample(s), 120 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 5–5 (mean 5).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | glucose_10 | *Not specified.* | Raman | 1–2048 index | 50 | 2048 |
| X2 | glucose_14 | *Not specified.* | Raman | 1–2030 index | 70 | 2030 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| series | metadata | categorical | *Not specified.* | n=24, missing=0, classes=2, top glucose_14 (×14) |
| level_code | target | categorical | *Not specified.* | n=24, missing=0, classes=24, top 05M (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Recorded Raman sequences at ten and fourteen nominal glucose levels.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Raman Scattering gathering from pure glucose liquid: 14-labels and 10-labels datasets — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/yk75sxk6p5/files/3a8b0f88-8af6-4d8d-b2c9-17cde4ffb932/file_downloaded`
- Raman Scattering gathering from pure glucose liquid: 14-labels and 10-labels datasets — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/yk75sxk6p5/files/89f2184c-7f9e-40e1-910c-6f47c81db5e8/file_downloaded`
- Raman Scattering gathering from pure glucose liquid: 14-labels and 10-labels datasets — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/yk75sxk6p5/files/8cb9260a-a8ab-4952-8808-0eee871c927d/file_downloaded`
- Raman Scattering gathering from pure glucose liquid: 14-labels and 10-labels datasets — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/yk75sxk6p5/files/ef49316b-b728-479f-8a32-aea101e0f3d1/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Native sequence indices only. Label strings have no harmonized concentration unit.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Trí Ngô Quang (2024). Raman Scattering gathering from pure glucose liquid: 14-labels and 10-labels datasets. Version 1. https://doi.org/10.17632/yk75sxk6p5.1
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
- **Content hash:** `b82bf9f9529cf8d659cc94c2c3f23e7a1ddf5e52024e891335779c3d07669d40`
- **Processing hash:** `f571498db7a2a782caeb0ea8fbe1835d40bbc8fdbff2612b5b1d6242cc98b2fb` | **metadata hash:** `2b6b1fecc00f517992f232cd3acddae8900c6cc4fa1d22e16d12c0a400ff6f0e`
