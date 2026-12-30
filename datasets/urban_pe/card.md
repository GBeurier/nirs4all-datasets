# Datasheet — Urban microplastic FTIR measurements

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Four environmental collections of particle spectra.
- **Keywords:** Polymers & manufactured materials, MIR
- **Contributor:** IANNUZZI, ZOE; MOSTEFAOUI, OKBA

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 1111 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | sediments | Spotlight 400 FTIR Spectrum 3 | MIR | 1248–3652 cm-1 | 228 | 602 |
| X2 | storm_03_06 | Spotlight 400 FTIR Spectrum 3 | MIR | 1248–3652 cm-1 | 264 | 602 |
| X3 | storm_18_10 | Spotlight 400 FTIR Spectrum 3 | MIR | 1248–3652 cm-1 | 421 | 602 |
| X4 | suspended | Spotlight 400 FTIR Spectrum 3 | MIR | 1248–3652 cm-1 | 198 | 602 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| particle_label | metadata | categorical | *Not specified.* | n=1111, missing=0, classes=563, top 108 (×5) |
| collection | metadata | categorical | *Not specified.* | n=1111, missing=0, classes=4, top storm_18_10 (×421) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Four environmental collections of particle spectra.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Quantitative Study of Microplastic Degradation in Urban Hydrosystems: In-Situ Monitoring vs. Controlled Conditions using Accelerated Photo-oxidation — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/10578160/files/Sediments_all_raw_FTIR_spectra.xlsx?download=1`
- Quantitative Study of Microplastic Degradation in Urban Hydrosystems: In-Situ Monitoring vs. Controlled Conditions using Accelerated Photo-oxidation — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/10578160/files/Storm_03_06_all_raw_FTIR_spectra.xlsx?download=1`
- Quantitative Study of Microplastic Degradation in Urban Hydrosystems: In-Situ Monitoring vs. Controlled Conditions using Accelerated Photo-oxidation — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/10578160/files/Storm_18_10_all_raw_FTIR_spectra.xlsx?download=1`
- Quantitative Study of Microplastic Degradation in Urban Hydrosystems: In-Situ Monitoring vs. Controlled Conditions using Accelerated Photo-oxidation — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/10578160/files/Susp_solids_all_raw_FTIR_spectra.xlsx?download=1`
- Quantitative Study of Microplastic Degradation in Urban Hydrosystems: In-Situ Monitoring vs. Controlled Conditions using Accelerated Photo-oxidation — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/10578160/files/UV_aged_films_FTIR_spectra.CSV?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Repeated numeric labels are retained as source metadata. The separate film table lacks a strictly monotone grid and is outside this reader.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. IANNUZZI, ZOE; MOSTEFAOUI, OKBA (2024). Quantitative Study of Microplastic Degradation in Urban Hydrosystems: In-Situ Monitoring vs. Controlled Conditions using Accelerated Photo-oxidation. Version v1. https://doi.org/10.5281/zenodo.10578160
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
- **Content hash:** `281cc275035a6983d60277fda81eca27f28dc9d2bf39529c588adc63a4b35118`
- **Processing hash:** `7276d58959fc51d589f786d217876a92bb0c2feaf6277e62d326769cd6ffc39a` | **metadata hash:** `6f87e4fc18135ac9fb5206040170fe0b5823419ac25d3ea79d46e2d96b2c7c8f`
