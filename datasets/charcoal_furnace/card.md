# Datasheet — Charcoal FTIR and controlled furnace temperatures

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Fuels
- **Description:** Transmission FTIR of experimentally charred plant material from southeastern Australia. Each spectrum carries its taxon and peak furnace setting.
- **Keywords:** Fuels, MIR
- **Contributor:** Michael-Shawn Fletcher; Anthony Romano; Harriet Magee

## Composition

- **Alignment:** sample level; 66 sample(s), 6360 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 30–60 (mean 48.18).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | first | Nicolet iN10 MX | MIR | 951–3499 cm-1 | 3180 | 2549 |
| X2 | second | Nicolet iN10 MX | MIR | 958–3495 cm-1 | 3180 | 95 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| event | metadata | categorical | *Not specified.* | n=66, missing=0, classes=1, top n.a. (laboratory reference) (×66) |
| temperature_c | target | numeric | °C | n=66, missing=0, range 200–700, mean 450 ± 172.1 |
| taxon | metadata | categorical | *Not specified.* | n=66, missing=0, classes=11, top Acacia (×6) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Transmission FTIR of experimentally charred plant material from southeastern Australia. Each spectrum carries its taxon and peak furnace setting.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Reference library of Fourier-transform infrared (FTIR) spectra of modern charcoal produced at known pyrolysis temperatures from southeastern Australian plant taxa — kind `url`, access `open`, license CC-BY-4.0: `https://doi.pangaea.de/10.1594/PANGAEA.995740?format=textfile`
- Reference library of Fourier-transform infrared (FTIR) spectra of modern charcoal produced at known pyrolysis temperatures from southeastern Australian plant taxa — kind `url`, access `open`, license CC-BY-4.0: `https://download.pangaea.de/dataset/995740/files/Purghagoolah_FTIR_reference_spectra.txt`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Rounded wavenumbers repeat. The two blocks store the first and second occurrence of each channel label for the same spectra. Physical batches are unknown.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Michael-Shawn Fletcher; Anthony Romano; Harriet Magee (2026). Reference library of Fourier-transform infrared (FTIR) spectra of modern charcoal produced at known pyrolysis temperatures from southeastern Australian plant taxa. Version 10.1594/PANGAEA.995740. https://doi.org/10.1594/PANGAEA.995740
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
- **Content hash:** `11948118d99ff45263e9824c724327e1669b5394a7792f7f88c67496c748ef5d`
- **Processing hash:** `b255be760921908a4d6e31ad03fd39062563f023d3823b024aa9618770c74401` | **metadata hash:** `e72ff1b81bfb71ec2036d2f62da62cdb579716e8d6d1cc4207a72e964189c6d3`
