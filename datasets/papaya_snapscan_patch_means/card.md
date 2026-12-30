# Datasheet — Papaya hyperspectral patch means from the 32 pixel collection

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Label_6Class from the example CSV, joined by the exact ENVI pair name and checked against the sample code.
- **Keywords:** Food & beverages, hyperspectral
- **Contributor:** Cinmayii Garillos-Manliguez

## Composition

- **Alignment:** sample level; 102 sample(s), 4608 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 18–144 (mean 45.18).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Patch means | Imec SNAPSCAN | hyperspectral | 1–150 index | 4608 | 150 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| fruit_code | metadata | categorical | *Not specified.* | n=4608, missing=0, classes=102, top 82 (×144) |
| maturity_code | target | categorical | *Not specified.* | n=4608, missing=3528, classes=6, top 1 (×180) |
| parent_header | metadata | categorical | *Not specified.* | n=4608, missing=3528, classes=120, top 1-13-pap13d0s1b_corrected.hdr (×9) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Label_6Class from the example CSV, joined by the exact ENVI pair name and checked against the sample code.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Garillos-Manliguez_Hyperspectral Images of Papaya Dataset 32p — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/tsbzfk5wzt/files/ba4b76a6-5323-4a19-bcb9-1af07b2c85b8/file_downloaded`
- Garillos-Manliguez_Hyperspectral Images of Papaya Dataset 32p — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-api/zip/tsbzfk5wzt/download/1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Each profile averages all 1024 pixels of a BIP patch. Only 1080 patches carry a documented source label. Repeated numeric codes may span several maturity stages.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 2 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Cinmayii Garillos-Manliguez (2025). Garillos-Manliguez_Hyperspectral Images of Papaya Dataset 32p. Version 1. https://doi.org/10.17632/tsbzfk5wzt.1
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.3390/s21041288](https://doi.org/10.3390/s21041288)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `eed7a9b6c6ec3736a2bf96532648579ce53eddf6d19dc367a642b817bc9b5d5d`
- **Processing hash:** `663e56f854faf31d2b41454eeeb60b5b1b5527ccd6bfc29b687a82f90dc43551` | **metadata hash:** `b0a0da5a79b597dea79498ccc8e86d79a46e0f08b969a7f37648af3a5ae92e17`
