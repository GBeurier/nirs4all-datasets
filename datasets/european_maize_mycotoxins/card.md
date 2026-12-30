# Datasheet — Ground maize and mycotoxins in Europe

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Version 1 includes 259 mean spectra of ground European maize with the original sample codes, and LC-MS/MS concentrations for deoxynivalenol (DON) and zearalenone (ZON) in µg/kg.
- **Keywords:** Food & beverages, NIR
- **Contributor:** Zabotto Evangelista, Mariane; Nadeak, Dedy Leonardo; Krska, Rudolf; Aldrigue, José Tadeu; Dematte, Jose; Dias Melo, Borges Marfrann; Freitag, Stephan; Livio Panhoza Tse, Marcos

## Composition

- **Alignment:** sample level; 259 sample(s), 259 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Ground maize | NIR-M-R3 (custom prototype) | NIR | 901.8–1701 nm | 259 | 228 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| sample | metadata | categorical | *Not specified.* | n=259, missing=0, classes=259, top 0075 (×1) |
| DON | target | numeric | µg/kg | n=259, missing=0, range 0–5383, mean 741.5 ± 909.4 |
| ZON | target | numeric | µg/kg | n=259, missing=0, range 3.32–1102, mean 122.5 ± 152.2 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Liquid chromatography–tandem mass spectrometry (LC-MS/MS) at the Agrana Research and Innovation Center in Tulln, according to Varga et al. (reference 25 in bioRxiv 10.1101/2025.10.23.684207).
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Raw Near-Infrared spectral data of maize samples contaminated with mycotoxins — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17380740/files/data.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The CSV headers omit analytical units. The companion preprint supplies the concentration scale; its spectral envelopes and plotted concentrations match the CSV. The preprint Table 2 reports inconsistent class totals, so the released values are kept continuous and unmodified. Mass basis and the meaning of recorded zeros are unspecified.
- **Curated views:** M: 1 fields, Y: 2 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Zabotto Evangelista, Mariane; Nadeak, Dedy Leonardo; Krska, Rudolf; Aldrigue, José Tadeu; Dematte, Jose; Dias Melo, Borges Marfrann; Freitag, Stephan; Livio Panhoza Tse, Marcos (2025). Raw Near-Infrared spectral data of maize samples contaminated with mycotoxins. Version v1. https://doi.org/10.5281/zenodo.17380740
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1101/2025.10.23.684207](https://doi.org/10.1101/2025.10.23.684207)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `ce65af8ae23eaece74a62c11fa76abd9c615d578ae7568e6bffcb0d179dfed63`
- **Processing hash:** `a92b8a92f6aa372fa109a3e4aedf57ea0ff1db8305ad1f23e40c18b1cc5238b3` | **metadata hash:** `ec798c2d41dc795279b21cda336a28930590f755cee5c5dd29682ea6a389201f`
