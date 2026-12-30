# Datasheet — REX-PET residues, reference and products

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Three PET depolymerization residue batches, one commercial TPA reference and two product profiles. Six distinct ATR-FTIR curves.
- **Keywords:** Polymers & manufactured materials, MIR
- **Contributor:** Rebocho, Ana Teresa; Torres, Cristiana A. V.; Koninckx, Helena; Stragier, Lutgart; A. Attallah, Olivia; Mojicevic, Marija; Erdinc Tas, Cuneyt; Brennan Fournet, Margaret; Reis A., Maria; Freitas, Filomena

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 6 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | ftir | Spectrum Two | MIR | 400–4000 cm-1 | 6 | 3601 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| material | target | categorical | *Not specified.* | n=6, missing=0, classes=4, top REX-PET (×3) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Three PET depolymerization residue batches, one commercial TPA reference and two product profiles. Six distinct ATR-FTIR curves.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- FT-IR spectra — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17195859/files/FT-IR%20PHBV.csv?download=1`
- FT-IR spectra — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17195859/files/FT-IR%20REX-PET%20sample1.csv?download=1`
- FT-IR spectra — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17195859/files/FT-IR%20REX-PET%20sample2.csv?download=1`
- FT-IR spectra — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17195859/files/FT-IR%20REX-PET%20sample3.csv?download=1`
- FT-IR spectra — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17195859/files/FT-IR%20TAGs.csv?download=1`
- FT-IR spectra — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17195859/files/FT-IR%20commercial%20TPA.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** No sample-level chemistry mapped to the spectra. The export states arbitrary intensity units. No transmittance inferred.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 0 fields, Y: 1 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Rebocho, Ana Teresa; Torres, Cristiana A. V.; Koninckx, Helena; Stragier, Lutgart; A. Attallah, Olivia; Mojicevic, Marija; Erdinc Tas, Cuneyt; Brennan Fournet, Margaret; Reis A., Maria; Freitas, Filomena (2025). FT-IR spectra. Version v1. https://doi.org/10.5281/zenodo.17195859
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
- **Content hash:** `1186139abf669ae3f172487eaad6b9fe3c0c340079e5c9e60d2aa540acd506b5`
- **Processing hash:** `e77e8cf5aca2fb281a1100006c6d4835bab04c6b902af001b2f53095e8545940` | **metadata hash:** `cacbc939d32c7ff8b0f1c9d8cd2e65b3937cdc919ed0dd66a3fa5fcaa5ac9bb3`
