# Datasheet — Sugarcane instrument comparison

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Agriculture
- **Description:** Eight devices and four chemical and digestibility references for sugarcane samples.
- **Keywords:** Agriculture, VSWIR
- **Contributor:** Gilles Chaix; Ryad Bendoula; Abdallah Zgouz

## Composition

- **Alignment:** sample level; 60 sample(s), 600 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | labspec | LabSpec 4 | VSWIR | 350–2500 nm | 60 | 2151 |
| X10 | f750 | F750 | NIR | 450–1140 nm | 60 | 231 |
| X2 | nirscan | DLP NIRscan Nano EVM | NIR | 901–1701 nm | 60 | 228 |
| X3 | scio | Scio | NIR | 740–1070 nm | 60 | 331 |
| X4 | tellspec | TellSpec | NIR | 900.9–1700 nm | 60 | 256 |
| X5 | micro1700_r3 | MicroNIR1700 | NIR | 908.1–1676 nm | 60 | 125 |
| X6 | micro1700_r2 | MicroNIR1700 | NIR | 908.1–1676 nm | 60 | 125 |
| X7 | micro1700_r1 | MicroNIR1700 | NIR | 908.1–1676 nm | 60 | 125 |
| X8 | micro2200 | MicroNIR2200 | NIR | 1159–2169 nm | 60 | 125 |
| X9 | nirone | NirOne 2.2 | NIR | 1750–2150 nm | 60 | 201 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Sample | metadata | numeric | *Not specified.* | n=600, missing=0, range 100–159, mean 129.5 ± 17.33 |
| TS | target | numeric | % DM | n=600, missing=30, range 1.15–51.01, mean 24.68 ± 16.76 |
| CP | target | numeric | % DM | n=600, missing=0, range 0.9–9.6, mean 3.074 ± 2.042 |
| ADF | target | numeric | % DM | n=600, missing=0, range 25.99–59.3, mean 39.17 ± 8.623 |
| IVOMD | target | numeric | % DM | n=600, missing=0, range 13.03–66.59, mean 41.03 ± 14.99 |
| instrument_view | metadata | categorical | *Not specified.* | n=600, missing=0, classes=10, top f750 (×60) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Eight devices and four chemical and digestibility references for sugarcane samples.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Data set of Visible-Near Infrared handled and micro- spectrometers – comparison of their accuracy for predicting some sugarcane properties. — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/mjttsjfj2s/files/20f608b6-632a-4fc4-955f-b5b11b0c0611/file_downloaded`
- Data set of Visible-Near Infrared handled and micro- spectrometers – comparison of their accuracy for predicting some sugarcane properties. — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/mjttsjfj2s/files/2e46c80f-b144-4103-8297-0ed4c8e834dc/file_downloaded`
- Data set of Visible-Near Infrared handled and micro- spectrometers – comparison of their accuracy for predicting some sugarcane properties. — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/mjttsjfj2s/files/555ec7cc-250e-480f-a90b-b1f7078da6f9/file_downloaded`
- Data set of Visible-Near Infrared handled and micro- spectrometers – comparison of their accuracy for predicting some sugarcane properties. — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/mjttsjfj2s/files/5909a8d1-1dc0-4466-8502-856354551c14/file_downloaded`
- Data set of Visible-Near Infrared handled and micro- spectrometers – comparison of their accuracy for predicting some sugarcane properties. — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/mjttsjfj2s/files/684903fb-dbd3-47d3-bf55-49a9de5a8ef3/file_downloaded`
- Data set of Visible-Near Infrared handled and micro- spectrometers – comparison of their accuracy for predicting some sugarcane properties. — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/mjttsjfj2s/files/845f380e-6c13-4539-acfe-97279cdc624f/file_downloaded`
- Data set of Visible-Near Infrared handled and micro- spectrometers – comparison of their accuracy for predicting some sugarcane properties. — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/mjttsjfj2s/files/8c2b7409-7e3e-4d06-bae7-de85ef2460c2/file_downloaded`
- Data set of Visible-Near Infrared handled and micro- spectrometers – comparison of their accuracy for predicting some sugarcane properties. — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/mjttsjfj2s/files/9596064a-3a9e-4d00-ba57-4adadf4e1b16/file_downloaded`
- Data set of Visible-Near Infrared handled and micro- spectrometers – comparison of their accuracy for predicting some sugarcane properties. — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/mjttsjfj2s/files/97fb43a4-469b-45fa-8523-cf4a403d5230/file_downloaded`
- Data set of Visible-Near Infrared handled and micro- spectrometers – comparison of their accuracy for predicting some sugarcane properties. — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/mjttsjfj2s/files/a407a5cd-6074-4055-8662-7d62e83550fd/file_downloaded`
- Data set of Visible-Near Infrared handled and micro- spectrometers – comparison of their accuracy for predicting some sugarcane properties. — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/mjttsjfj2s/files/baf4157b-0675-4df9-ba6a-1825c781691b/file_downloaded`
- Data set of Visible-Near Infrared handled and micro- spectrometers – comparison of their accuracy for predicting some sugarcane properties. — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/mjttsjfj2s/files/d382c260-e11d-4309-82d8-3477288d426d/file_downloaded`
- Data set of Visible-Near Infrared handled and micro- spectrometers – comparison of their accuracy for predicting some sugarcane properties. — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/mjttsjfj2s/files/f85c2f0c-5604-4d71-9814-928a904dde80/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Keep MicroNIR1700 repetitions grouped. F750 signal normalization is reported for the figure. PLS predictions are excluded.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 2 fields, Y: 4 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Gilles Chaix; Ryad Bendoula; Abdallah Zgouz (2021). Data set of Visible-Near Infrared handled and micro- spectrometers – comparison of their accuracy for predicting some sugarcane properties. Version 1. https://doi.org/10.17632/mjttsjfj2s.1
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
- **Content hash:** `737cc4baee714239c780b46fc07ede345a5f70baad7862caebbfe7e0e18c9bb3`
- **Processing hash:** `b32d6311c4d64bfc9d93df95f094efc04b7cd1f17433d0ccafc670a5f3583585` | **metadata hash:** `c24c7ac964a6495ce1d259a346a36151f8d812695f66a1f87e0347414b58ba09`
