# Datasheet — Green and parchment coffee, dry process

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Initial characterization, green beans and detached husk only. Wet-basis oven moisture at 105 degrees Celsius and water activity measured by VSA Aqualab. Nominal sample and replicate keys.
- **Keywords:** Food & beverages, MIR
- **Contributor:** Gentil Andres Collazos-Escobar; Andrés F. Bahamón-Monje; Nelson Gutierrez Guzman

## Composition

- **Alignment:** sample level; 18 sample(s), 54 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 3–3 (mean 3).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Green | Cary 630 | MIR | 648.6–3999 cm-1 | 27 | 900 |
| X2 | Parchment | Cary 630 | MIR | 648.6–3999 cm-1 | 27 | 900 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| sample_number | metadata | categorical | *Not specified.* | n=54, missing=0, classes=9, top 1 (×6) |
| repeat_number | metadata | categorical | *Not specified.* | n=54, missing=0, classes=3, top 1 (×18) |
| coffee_form | metadata | categorical | *Not specified.* | n=54, missing=0, classes=2, top Green (×27) |
| moisture_wb | target | numeric | % | n=54, missing=0, range 7.522–11.03, mean 9.77 ± 0.927 |
| water_activity | target | numeric | 1 | n=54, missing=0, range 0.5371–0.6842, mean 0.5951 ± 0.02857 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Initial characterization, green beans and detached husk only. Wet-basis oven moisture at 105 degrees Celsius and water activity measured by VSA Aqualab. Nominal sample and replicate keys.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset, chemometric, and machine learning tools for modeling water sorption isotherms in dried coffee beans — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/p39cd74rwv/files/0fef439a-5c85-4ac7-bbc5-8c5c454b9626/file_downloaded`
- Dataset, chemometric, and machine learning tools for modeling water sorption isotherms in dried coffee beans — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/p39cd74rwv/files/1a9d9602-62ca-4437-a66f-4c215fea9d39/file_downloaded`
- Dataset, chemometric, and machine learning tools for modeling water sorption isotherms in dried coffee beans — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/p39cd74rwv/files/77322f11-4bce-4e77-b2ba-2925aeb3dfa4/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The parchment spectra represent detached hulls. 25 green profiles also occur in the green and roasted collection. The replicate key is nominal. Do not equate numbered lots across studies or confuse the additional Parchment series with Parchment coffee.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 3 fields, Y: 2 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Gentil Andres Collazos-Escobar; Andrés F. Bahamón-Monje; Nelson Gutierrez Guzman (2025). Dataset, chemometric, and machine learning tools for modeling water sorption isotherms in dried coffee beans. Version 1. https://doi.org/10.17632/p39cd74rwv.1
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
- **Content hash:** `3496a68ed94729486b0ac0e2ce9d8aa3cc5d9d687d8dca15bcb0c16dc9e73eb4`
- **Processing hash:** `0c60b9df162da5064e1b133f3c481ba1629c2515f024d9bd28fcb87a4edff653` | **metadata hash:** `70849b731595d8f26c1eee628218e41f578a5abc518dc66b100e5f393cb60ec8`
