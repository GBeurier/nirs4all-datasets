# Datasheet — Gamma polyglutamic acid solutions

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Two original batches at five dilution levels.
- **Keywords:** Chemistry, NIR
- **Contributor:** Yunxin Wang; Ailing Tan; Yong Zhao

## Composition

- **Alignment:** sample level; 10 sample(s), 300 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 30–30 (mean 30).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | targetdata | MPA | NIR | 4000–1.249e+04 cm-1 | 150 | 2203 |
| X2 | sourcedata | MPA | NIR | 4000–1.249e+04 cm-1 | 150 | 2203 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| batch | metadata | categorical | *Not specified.* | n=10, missing=0, classes=2, top sourcedata (×5) |
| nominal_pga | target | numeric | g/L | n=10, missing=0, range 12.5–50, mean 28.75 ± 14.19 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Two original batches at five dilution levels.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- NIR datasets from two batches of γ-PGA were used to validate the model transfer method. — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/zcyr4syjn5/files/339f632b-3c42-4760-9fb7-ec33c06c2055/file_downloaded`
- NIR datasets from two batches of γ-PGA were used to validate the model transfer method. — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/zcyr4syjn5/files/41dd9d06-3e4b-46c7-96ca-78adc646f8e4/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Retain the source and target separation. Measurements within levels need not be independent.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Yunxin Wang; Ailing Tan; Yong Zhao (2022). NIR datasets from two batches of γ-PGA were used to validate the model transfer method. Version 1. https://doi.org/10.17632/zcyr4syjn5.1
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
- **Content hash:** `a4f05843a755247405122cdab0189c5e7d1bc8888c583a3468c31d899f99b5e4`
- **Processing hash:** `c514c0c0676a906ab6a4fa4f17b01af510fe87589bef220133c442fb3bce0b37` | **metadata hash:** `8da4487f4cf701c666195858c4873f9ac261d1626cacb80f0cdd6b725f21dad1`
