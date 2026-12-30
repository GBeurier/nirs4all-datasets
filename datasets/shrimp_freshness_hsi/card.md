# Datasheet — Shrimp freshness by visible and near-infrared hyperspectral imaging

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Mean profiles for 256 rows on 443 indexed bands. Freshness classes and original partition codes are attached to individual rows.
- **Keywords:** Food & beverages, hyperspectral
- **Contributor:** Xinjie Yu

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 256 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Shrimp mean spectra | *Not specified.* | hyperspectral | 1–443 index | 256 | 443 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| sample_number | metadata | identifier | *Not specified.* | *Not specified.* |
| partition_code | metadata | categorical | *Not specified.* | n=256, missing=0, classes=2, top 0 (×128) |
| storage_day | metadata | numeric | d | n=256, missing=0, range 0–7, mean 3.5 ± 2.296 |
| tvb_n | metadata | numeric | *Not specified.* | n=256, missing=0, range 3.97–106, mean 36.72 ± 29.01 |
| freshness | target | categorical | *Not specified.* | n=256, missing=0, classes=2, top 0 (×139) |
| csv_row | metadata | numeric | *Not specified.* | n=256, missing=0, range 2–257, mean 129.5 ± 74.05 |
| reading | metadata | categorical | *Not specified.* | n=256, missing=0, classes=256, top mean:10 (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Source class in Meanspectra.csv column E. The bundled classification script defines 0 as fresh. TVB-N remains metadata because its unit and the exact label construction are undocumented.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Nondestructive freshness discriminating of shrimp using visible/near-infrared hyperspectral imaging technique and deep learning algorithm — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/7t72vbszh6/files/bc4fedf4-177a-4972-8ed9-5d3d2cc198a3/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Identifier 184 occurs twice. Storage day and TVB-N are associated with freshness. Pixel training data and model outputs are excluded.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 3 fields, Y: 1 fields, passport: 2 fields, measurements: 1 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Xinjie Yu (2017). Nondestructive freshness discriminating of shrimp using visible/near-infrared hyperspectral imaging technique and deep learning algorithm. Version 1. https://doi.org/10.17632/7t72vbszh6.1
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
- **Content hash:** `aa42f00cce990c3a3e149079a55fefeff3711629651ecdef6cfa7a1570e0492a`
- **Processing hash:** `68efe9880f1f7a6d2273407b26645eaf749faad6b47a149269b194d42f94ed5a` | **metadata hash:** `df3d3791e8299ce006909f0278356a8cded91a2ce8012fb8482ec6bbe0513cb9`
