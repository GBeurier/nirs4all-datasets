# Datasheet — Wet and semi-dry processed coffee by ATR-FTIR

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Four separate absorbance tables for ground green beans and ground parchment. Nine sample codes per table with three labelled replicates each. Origin version 1.
- **Keywords:** Food & beverages, MIR
- **Contributor:** Gentil Andres Collazos-Escobar; Valeria Hurtado-Cortés; Andrés F. Bahamón-Monje; Nelson Gutierrez Guzman

## Composition

- **Alignment:** sample level; 36 sample(s), 108 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 3–3 (mean 3).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Green, Wet-processed | Cary 630 | MIR | 648.6–3999 cm-1 | 27 | 900 |
| X2 | Green, Semi-dry-processed | Cary 630 | MIR | 648.6–3999 cm-1 | 27 | 900 |
| X3 | Parchment, Wet-processed | Cary 630 | MIR | 648.6–3999 cm-1 | 27 | 900 |
| X4 | Parchment, Semi-dry-processed | Cary 630 | MIR | 648.6–3999 cm-1 | 27 | 900 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| native_label | metadata | identifier | *Not specified.* | *Not specified.* |
| fraction | metadata | categorical | *Not specified.* | n=108, missing=0, classes=2, top Green (×54) |
| postharvest | metadata | categorical | *Not specified.* | n=108, missing=0, classes=2, top Semi-dry-processed (×54) |
| sample_number | metadata | categorical | *Not specified.* | n=108, missing=0, classes=9, top 1 (×12) |
| replicate | metadata | categorical | *Not specified.* | n=108, missing=0, classes=3, top 1 (×36) |
| reading | metadata | categorical | *Not specified.* | n=108, missing=0, classes=108, top Green, Semi-dry-processed:1:1 (×1) |
| postharvest_method | target | categorical | *Not specified.* | n=108, missing=0, classes=2, top Semi-dry-processed (×54) |
| coffee_fraction | target | categorical | *Not specified.* | n=108, missing=0, classes=2, top Green (×54) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Green coffee or parchment fraction as named in the ATR workbook. Postharvest method explicitly encoded in the source workbook and spectral column labels.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Experimental water sorption isotherms and mid-infrared spectra of parchment coffee beans processed by wet and semi-dry postharvest methods — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/pffnhth7xd/files/3c266300-2eb4-4dea-95c5-4ed18e7fd1e3/file_downloaded`
- Experimental water sorption isotherms and mid-infrared spectra of parchment coffee beans processed by wet and semi-dry postharvest methods — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/pffnhth7xd/files/458a2c50-16ef-42bc-b751-fd633628dcbc/file_downloaded`
- Experimental water sorption isotherms and mid-infrared spectra of parchment coffee beans processed by wet and semi-dry postharvest methods — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/pffnhth7xd/files/74d77d0a-aac8-4010-9780-8d2f2441e69e/file_downloaded`
- Experimental water sorption isotherms and mid-infrared spectra of parchment coffee beans processed by wet and semi-dry postharvest methods — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/pffnhth7xd/files/a93f2265-b6b0-437c-9a06-9ab21e36a6de/file_downloaded`
- Experimental water sorption isotherms and mid-infrared spectra of parchment coffee beans processed by wet and semi-dry postharvest methods — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/pffnhth7xd/files/b71250ba-600a-4025-9fe0-fd02d603ed10/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Samples were split for processing. Numbered samples cannot be matched across tables or studies with certainty. Two wet green columns are identical. Water sorption curves have a different observation unit and remain separate. Keep source codes and label-related fields out of predictors.
- **Curated views:** M: 3 fields, Y: 1 fields, passport: 5 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Gentil Andres Collazos-Escobar; Valeria Hurtado-Cortés; Andrés F. Bahamón-Monje; Nelson Gutierrez Guzman (2024). Experimental water sorption isotherms and mid-infrared spectra of parchment coffee beans processed by wet and semi-dry postharvest methods. Version 1. https://doi.org/10.17632/pffnhth7xd.1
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
- **Content hash:** `38e652630b4d00b0e20b81ae83985b3bad536ab86e18fdc52c9b818358276bf0`
- **Processing hash:** `81988e0adc7a4069fc0cb7e2fee4d26b59964bd12e0546eab712a8a861bb5ce1` | **metadata hash:** `6aed849c4f2bafe7e42f1620f703591f23b6b007fc29248472cf7e292ad0c1a2`
