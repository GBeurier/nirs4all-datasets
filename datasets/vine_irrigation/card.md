# Datasheet — Grapevine irrigation and gas exchange

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Agriculture
- **Description:** Specim IQ spectra, transpiration and stomatal conductance for three cultivars.
- **Keywords:** Agriculture, hyperspectral
- **Contributor:** Maxime Ryckewaert

## Composition

- **Alignment:** sample level; 154 sample(s), 154 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | leaf | Specim IQ | hyperspectral | 397.3–1004 nm | 154 | 204 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Cepage | metadata | categorical | *Not specified.* | n=154, missing=0, classes=3, top 'Merlot' (×52) |
| Treatment | metadata | categorical | *Not specified.* | n=154, missing=0, classes=2, top 'Irr' (×79) |
| E | target | numeric | *Not specified.* | n=154, missing=0, range -0.2759–3.836, mean 1.502 ± 1.094 |
| gs | target | numeric | *Not specified.* | n=154, missing=0, range 1.68–350, mean 127.8 ± 109.8 |
| sheet_row | metadata | numeric | *Not specified.* | n=154, missing=0, range 2–155, mean 78.5 ± 44.6 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Specim IQ spectra, transpiration and stomatal conductance for three cultivars.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset containing visible and near-infrared spectra and physiological variables of grapevine plants (Vitis vinifiera L.) — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/x4w9s4p7x8/files/a5b880a5-039d-4a52-856d-3f315e821146/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The last 74 wavelength columns are empty. No vine identifier or measurement time was supplied.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 3 fields, Y: 2 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Maxime Ryckewaert (2022). Dataset containing visible and near-infrared spectra and physiological variables of grapevine plants (Vitis vinifiera L.). Version 1. https://doi.org/10.17632/x4w9s4p7x8.1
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
- **Content hash:** `f9b0036dee233803dddf097e415fc2bd25d4c02106cd77ca718111110b019529`
- **Processing hash:** `18d159a2e93db79700d4a31740f6a23a75056468b31f47fded7f55ab0852b1c1` | **metadata hash:** `f33025426fc7781e17b2be42c09d2d0a9c961bd3c96243993f3150005a7635ee`
