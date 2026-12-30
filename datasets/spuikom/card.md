# Datasheet — Spuikom surface reflectance

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Wet and dry plastics, boats and paving surfaces in three wavelength intervals.
- **Keywords:** Polymers & manufactured materials, VSWIR
- **Contributor:** Shungudzemwoyo Pascal Garaba; Alexandre Castagna; Lisa I Devriese; Heidi M Dierssen; Gert Everaert; Els Knaeps; Sindy Sterckx

## Composition

- **Alignment:** sample level; 6 sample(s), 510 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 11–50 (mean 28.33).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | reflectance_350_1000 | *Not specified.* | VSWIR | 350–1000 nm | 170 | 651 |
| X2 | reflectance_1001_1750 | *Not specified.* | NIR | 1001–1750 nm | 170 | 750 |
| X3 | reflectance_1751_2500 | *Not specified.* | NIR | 1751–2500 nm | 170 | 750 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| label | metadata | categorical | *Not specified.* | n=510, missing=0, classes=9, top PET_Bottles_Dry_Land (×87) |
| image | metadata | categorical | *Not specified.* | n=510, missing=0, classes=9, top PET_Bottles_Dry_Land.jpg (×87) |
| material_state | target | categorical | *Not specified.* | n=510, missing=0, classes=2, top Virgin (×297) |
| condition | target | categorical | *Not specified.* | n=510, missing=0, classes=2, top Dry (×390) |
| date_time | metadata | categorical | *Not specified.* | n=510, missing=0, classes=9, top 2019-06-27 (×340) |
| latitude | metadata | numeric | *Not specified.* | n=510, missing=0, range 51–51.23, mean 51.15 ± 0.1084 |
| longitude | metadata | numeric | *Not specified.* | n=510, missing=0, range 2.96–3, mean 2.974 ± 0.01839 |
| height_m | metadata | numeric | *Not specified.* | n=510, missing=0, range 1–2, mean 1.059 ± 0.2355 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Wet and dry plastics, boats and paving surfaces in three wavelength intervals.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Spectral reflectance measurements of dry and wet plastic materials, asphalt, concrete klinker from UV-350 nm to SWIR-2500 nm around Spuikom, Belgium — kind `url`, access `open`, license CC-BY-SA-4.0: `https://doi.pangaea.de/10.1594/PANGAEA.937105?format=textfile`
- Spectral reflectance measurements of dry and wet plastic materials, asphalt, concrete klinker from UV-350 nm to SWIR-2500 nm around Spuikom, Belgium — kind `url`, access `open`, license CC-BY-SA-4.0: `https://doi.pangaea.de/10.1594/PANGAEA.937157?format=textfile`
- Spectral reflectance measurements of dry and wet plastic materials, asphalt, concrete klinker from UV-350 nm to SWIR-2500 nm around Spuikom, Belgium — kind `url`, access `open`, license CC-BY-SA-4.0: `https://doi.pangaea.de/10.1594/PANGAEA.937164?format=textfile`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Keep material groups together. Individual repeat keys are missing across intervals.
- **Curated views:** M: 7 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Shungudzemwoyo Pascal Garaba; Alexandre Castagna; Lisa I Devriese; Heidi M Dierssen; Gert Everaert; Els Knaeps; Sindy Sterckx (2021). Spectral reflectance measurements of dry and wet plastic materials, asphalt, concrete klinker from UV-350 nm to SWIR-2500 nm around Spuikom, Belgium. Version 10.1594/PANGAEA.937185. https://doi.org/10.1594/PANGAEA.937185
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *No related publication.*

## Distribution

- **License:** CC-BY-SA-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-SA-4.0. https://creativecommons.org/licenses/by-sa/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `ef436e9b532c7f9b5d0bde0733c53647a98dfc174535d2b0972a00b494724e88`
- **Processing hash:** `3cd22450f23b6fec09d58b6a22565c94ebb4c2522523b790cc386e06600607e8` | **metadata hash:** `561e822b2c5071e0e46b7e70cd52341d42afcac9052451173d99e449b936b565`
