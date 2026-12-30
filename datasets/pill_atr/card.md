# Datasheet — Pink pill and caffeine ATR spectra

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Pharmaceutical & forensic
- **Description:** Three original pill traces and an anhydrous caffeine reference from a subtraction study.
- **Keywords:** Pharmaceutical & forensic, MIR
- **Contributor:** mohd rashidi abdull manap

## Composition

- **Alignment:** sample level; 2 sample(s), 4 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** Not applicable.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | pill_1 | IRTracer-100 | MIR | 399.3–4000 cm-1 | 1 | 1868 |
| X2 | pill_2 | IRTracer-100 | MIR | 399.3–4000 cm-1 | 1 | 1868 |
| X3 | pill_3 | IRTracer-100 | MIR | 399.3–4000 cm-1 | 1 | 1868 |
| X4 | caffeine | IRTracer-100 | MIR | 399.3–4000 cm-1 | 1 | 1868 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| *No variables (X-only dataset).* | | | | |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Three original pill traces and an anhydrous caffeine reference from a subtraction study.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- A scaled subtraction of ATR-FTIR spectra and spectra identification using Spectral Library Databases — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/6dhrs9v9zf/files/050ea9e9-7d6a-4fcd-be3b-20889881f5fc/file_downloaded`
- A scaled subtraction of ATR-FTIR spectra and spectra identification using Spectral Library Databases — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/6dhrs9v9zf/files/44f34939-272d-4bf1-92fe-fd48dde5d874/file_downloaded`
- A scaled subtraction of ATR-FTIR spectra and spectra identification using Spectral Library Databases — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/6dhrs9v9zf/files/4b1a9da5-b1d3-43af-9564-85bc491c849e/file_downloaded`
- A scaled subtraction of ATR-FTIR spectra and spectra identification using Spectral Library Databases — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/6dhrs9v9zf/files/5726d129-5864-4920-87ca-eceb61f7ec70/file_downloaded`
- A scaled subtraction of ATR-FTIR spectra and spectra identification using Spectral Library Databases — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/6dhrs9v9zf/files/6aef5588-2a44-4d28-b2f3-f23c3e0ac224/file_downloaded`
- A scaled subtraction of ATR-FTIR spectra and spectra identification using Spectral Library Databases — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/6dhrs9v9zf/files/7ee23207-565d-4df7-a6eb-276b967722e2/file_downloaded`
- A scaled subtraction of ATR-FTIR spectra and spectra identification using Spectral Library Databases — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/6dhrs9v9zf/files/d9d07827-063d-4b25-9c3c-b7ca9f0969ee/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Pill scans share one conservative group. No concentration or pill composition is inferred. Subtraction products are omitted.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 0 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. mohd rashidi abdull manap (2018). A scaled subtraction of ATR-FTIR spectra and spectra identification using Spectral Library Databases. Version 1. https://doi.org/10.17632/6dhrs9v9zf.1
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
- **Content hash:** `1489b61538c5cdfdd529fb574253980e24cb3e0f81776f859e3df81e65d13d5c`
- **Processing hash:** `ac6c35367d53e2efbdf5e7f8aabef6c8fcff2933a285eb0ba64e7599d1b18d37` | **metadata hash:** `cfc20e58bb3f0bb934e2d738d358bc5856e92ca53e5e4057fd76a139704f9b78`
