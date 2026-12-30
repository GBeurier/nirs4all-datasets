# Datasheet — Resonant Raman measurements of thermally aged extra virgin olive oils

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Thirty aliquots from five oils at six ageing times, including five fresh references. Detector wavelength and uncorrected intensity are retained.
- **Keywords:** Food & beverages, Raman
- **Contributor:** Edward Curran Eggertson; Francesca Venturini

## Composition

- **Alignment:** sample level; 30 sample(s), 30 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Olive oil Raman | IsoPlane 160 | Raman | 501.8–547.9 nm | 30 | 1024 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| oil_code | metadata | identifier | *Not specified.* | *Not specified.* |
| ageing_days | target | numeric | d | n=30, missing=0, range 0–53, mean 18.5 ± 18.13 |
| file_timestamp | metadata | categorical | *Not specified.* | n=30, missing=0, classes=30, top 2022 December 05 15_08_07 (×1) |
| reading | metadata | categorical | *Not specified.* | n=30, missing=0, classes=30, top A-0d (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Accelerated storage duration at 60 °C in darkness, recorded for each aliquot. No carotenoid reference assays.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Resonant Raman Spectroscopy Dataset of Carotenoids in Aging of Extra Virgin Olive Oil — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/45v8n4n68c/files/d3ad4099-2839-45ae-a288-d8e9f6bf4108/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Ageing is an imposed condition. No carotenoid concentrations were supplied. Group aliquots by parent oil. Keep source codes and label-related fields out of predictors.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 3 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Edward Curran Eggertson; Francesca Venturini (2023). Resonant Raman Spectroscopy Dataset of Carotenoids in Aging of Extra Virgin Olive Oil. Version 1. https://doi.org/10.17632/45v8n4n68c.1
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.3390/s23177621](https://doi.org/10.3390/s23177621)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `96c46b1f249d2838f17e56f8db80e674d45b9429e327ac4a392ea495907ff8e2`
- **Processing hash:** `c51f281be59e614d6adad21e6aa89182fe8b5c3287f0366b49274588fdde10b0` | **metadata hash:** `aecad11b5081faebea85556775f8e30fb8f53bd78664cf70e93447c5869f9ab8`
