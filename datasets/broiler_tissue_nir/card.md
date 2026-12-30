# Datasheet — Fresh and thawed broiler tissue spectra

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Preprocessed mean NIR spectra from 775 Cobb 500 broiler portions. Storage state is the documented class. Tissue, portion and bird identity remain available; bird_id combines set and position_in_set.
- **Keywords:** Food & beverages, NIR
- **Contributor:** Shahidul Islam; Asif Ahmmed; Md. Abul Hashem

## Composition

- **Alignment:** sample level; 775 sample(s), 775 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Published sample means | Stratio LinkSquare LS-2B | NIR | 711.2–1081 nm | 775 | 382 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| sample | metadata | categorical | *Not specified.* | n=775, missing=0, classes=775, top 0 (×1) |
| tissue | metadata | categorical | *Not specified.* | n=775, missing=0, classes=4, top Breast (×195) |
| state | target | categorical | *Not specified.* | n=775, missing=0, classes=2, top FC (×395) |
| set | metadata | categorical | *Not specified.* | n=775, missing=0, classes=20, top 1 (×40) |
| position_in_set | metadata | categorical | *Not specified.* | n=775, missing=0, classes=5, top 1 (×155) |
| scanning_day | metadata | categorical | *Not specified.* | n=775, missing=0, classes=7, top 16 Nov 2023 (×195) |
| scan_time | metadata | categorical | *Not specified.* | n=775, missing=0, classes=775, top 2023-11-14 11:27:12 (×1) |
| acquisition_order | metadata | categorical | *Not specified.* | n=775, missing=0, classes=100, top 0 (×8) |
| file | metadata | categorical | *Not specified.* | n=775, missing=0, classes=8, top fresh_broiler_breast_SNV.xlsx (×100) |
| first_file_row | metadata | categorical | *Not specified.* | n=775, missing=0, classes=175, top 2 (×8) |
| last_file_row | metadata | categorical | *Not specified.* | n=775, missing=0, classes=175, top 13 (×8) |
| count | metadata | categorical | *Not specified.* | n=775, missing=0, classes=1, top 12 (×775) |
| bird_id | metadata | categorical | *Not specified.* | n=775, missing=0, classes=100, top 1:1 (×8) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Documented storage allocation in metadata/samples.csv and spectra/sample_spectra.csv, keyed by portion; the rows of metadata/row_log.csv establish scan membership.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Handheld near-infrared spectra of fresh-chilled and frozen–thawed broiler breast, thigh, drumstick and liver with scan time stamps and sample metadata — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/7hv3yzbdwy/files/54f15995-e9a5-4d73-ac5a-df7b824998d1/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The 775 portion means represent 100 birds. Fresh-chilled and frozen–thawed portions were scanned in different sessions and dates. The source file and scan date encode storage state. The averages contain source-normalized and smoothed values.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 10 fields, Y: 1 fields, passport: 3 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Shahidul Islam; Asif Ahmmed; Md. Abul Hashem (2026). Handheld near-infrared spectra of fresh-chilled and frozen–thawed broiler breast, thigh, drumstick and liver with scan time stamps and sample metadata. Version 1. https://doi.org/10.17632/7hv3yzbdwy.1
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
- **Content hash:** `6016845e1fc01edc426326c33278191e5fefde581385fb81e45ea439a2e98482`
- **Processing hash:** `df64f837856817cb28c7f8e76252e413e659fb0251f08389f71fc0ef2c26997d` | **metadata hash:** `61ea2e6bbdb165847c639baa144dad67d93d3cbfc707506338a589780ae7761d`
