# Datasheet — Local AFM infrared and bulk ATR polymer profiles

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Four commercial polymer series with local tapping IR amplitudes and separate diamond ATR profiles.
- **Keywords:** Polymers & manufactured materials, MIR
- **Contributor:** A. Catarina V. D. dos Santos; Bernhard Lendl; Georg Ramer

## Composition

- **Alignment:** sample level; 4 sample(s), 238 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–84 (mean 29.75).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | atr_hifax | Tensor 35 | MIR | 889.6–2999 cm-1 | 1 | 4376 |
| X2 | afm_hifax | nanoIR3 | MIR | 910–1975 cm-1 | 54 | 1066 |
| X3 | atr_exxon | Tensor 35 | MIR | 889.1–2997 cm-1 | 1 | 1094 |
| X4 | afm_exxon | nanoIR3 | MIR | 910–1950 cm-1 | 48 | 1041 |
| X5 | atr_hh | Tensor 35 | MIR | 889.6–2999 cm-1 | 1 | 4376 |
| X6 | afm_hh | nanoIR3 | MIR | 910–1950 cm-1 | 48 | 1041 |
| X7 | atr_mt | Tensor 35 | MIR | 889.6–2999 cm-1 | 1 | 4376 |
| X8 | afm_mt | nanoIR3 | MIR | 910–1950 cm-1 | 84 | 1041 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| location_x | metadata | numeric | *Not specified.* | n=238, missing=4, range -2894–154.7, mean -1247 ± 1413 |
| location_y | metadata | numeric | *Not specified.* | n=238, missing=4, range -1701–1195, mean 258.7 ± 1112 |
| coaverages | metadata | numeric | *Not specified.* | n=238, missing=4, range 256–256, mean 256 ± 0 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Four commercial polymer series with local tapping IR amplitudes and separate diamond ATR profiles.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- AFM-IR images and spectra of commercial polymers — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/5607039/files/01_08_21_TPO_Hifax_full.axz?download=1`
- AFM-IR images and spectra of commercial polymers — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/5607039/files/06HH06T10%20Pre%20zero.0.txt?download=1`
- AFM-IR images and spectra of commercial polymers — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/5607039/files/06MT05C15%20Pre%20zero.2.txt?download=1`
- AFM-IR images and spectra of commercial polymers — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/5607039/files/11_08_21_LLDPE_CaCO3_ExxonMobil_images%20and%20spectra.axz?download=1`
- AFM-IR images and spectra of commercial polymers — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/5607039/files/18_08_21_PreZero_06HH06T10_images%20and%20spectra.axz?download=1`
- AFM-IR images and spectra of commercial polymers — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/5607039/files/27_08_21_PreZero_06MTO5C15_images%20and%20spectra.axz?download=1`
- AFM-IR images and spectra of commercial polymers — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/5607039/files/ExxonMobil_CaCO3_LLDPE.txt?download=1`
- AFM-IR images and spectra of commercial polymers — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/5607039/files/Hifax.txt?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Grouping is by nominal product. One product code has a letter O versus digit zero ambiguity. ATR profiles are not pointwise matches for local AFM measurements.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. A. Catarina V. D. dos Santos; Bernhard Lendl; Georg Ramer (2021). AFM-IR images and spectra of commercial polymers. Version v1. https://doi.org/10.5281/zenodo.5607039
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *No related publication.*

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `f83833d15db0b3155e22f3e405d5c595ca1cc2a98e611a3a4dcd6ca86cc5ea37`
- **Processing hash:** `dc8d28317c6d7afe287f6d2b4a5631f965d16c807ba9d524989f9ad9d91f9fb6` | **metadata hash:** `713a33717d73070f38a12506c83c8fe306a2c2475dfd1bcc04d075f180bb1a51`
