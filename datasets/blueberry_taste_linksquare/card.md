# Datasheet — Spanish blueberry taste and LinkSquare pixel spectra

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Fruit-level taste categories from three device and operator pairs. Each of the 150 device and fruit codes has three faces with three readings per face. The 400 channels are numbered pixels.
- **Keywords:** Food & beverages, NIR
- **Contributor:** Denise Vonck; Duncan Ramsamoedj; Rachel Knol; Simona Cristescu; Geert van Kollenburg

## Composition

- **Alignment:** sample level; 150 sample(s), 1350 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 9–9 (mean 9).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | LinkSquare pixels | LinkSquare | NIR | 1–400 index | 1350 | 400 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Sample_number | metadata | categorical | *Not specified.* | n=1350, missing=0, classes=50, top 10 (×27) |
| Measuring_side | metadata | categorical | *Not specified.* | n=1350, missing=0, classes=3, top 1 (×450) |
| Taste_character | metadata | categorical | *Not specified.* | n=1350, missing=0, classes=4, top 2 (×441) |
| Device_number | metadata | categorical | *Not specified.* | n=1350, missing=0, classes=3, top 1 (×450) |
| Replicate_number | metadata | categorical | *Not specified.* | n=1350, missing=0, classes=3, top 1 (×450) |
| reading | metadata | categorical | *Not specified.* | n=1350, missing=0, classes=1350, top 1:10:1:1 (×1) |
| face | metadata | categorical | *Not specified.* | n=1350, missing=0, classes=3, top top (×450) |
| taste | target | categorical | *Not specified.* | n=1350, missing=0, classes=4, top neutral (×441) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Source sensory classes on individual fruit. Codes 1 through 4 denote sweet, neutral, lightly sour and sour.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- NIR spectra of blueberries with categorized taste characters ranging from sweet to sour — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/p62mgjwkjn/files/d2446225-3591-40b6-a645-6b5767e7835e/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Sample numbers restart on each instrument. The operator is confounded with the device. Group all readings by the composite fruit code. Taste_character is the native code of the target. No pixel-to-wavelength calibration is available.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 6 fields, Y: 1 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Denise Vonck; Duncan Ramsamoedj; Rachel Knol; Simona Cristescu; Geert van Kollenburg (2020). NIR spectra of blueberries with categorized taste characters ranging from sweet to sour. Version 1. https://doi.org/10.17632/p62mgjwkjn.1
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
- **Content hash:** `2c772e3ed41455906262b941e0339f71ee2053d548c1094a69a71f03f340fe7d`
- **Processing hash:** `3c1a7df2385787b0804f4aeab76c091d335e0e81353029dadcaa92e83d212331` | **metadata hash:** `5ac9326907664940ca1093e0251c5d019280b5c46ce92b7b5dae84f272764a35`
