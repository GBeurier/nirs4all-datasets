# Datasheet — Archaeological sediment components in transmission and ATR

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Geology & planetary materials
- **Description:** Seventy-four named library materials represented in two optical modes. Native SPA absorbance grids are retained.
- **Keywords:** Geology & planetary materials, MIR
- **Contributor:** Toffolo, Michael

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 148 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Sediments ATR | Nicolet iS5 | MIR | 400.2–4000 cm-1 | 74 | 7468 |
| X2 | Sediments Transmission | Nicolet iS5 | MIR | 400.2–4000 cm-1 | 74 | 7468 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| material_label | metadata | categorical | *Not specified.* | n=148, missing=0, classes=74, top Amber_Lithuania (×2) |
| optical_mode | metadata | categorical | *Not specified.* | n=148, missing=0, classes=2, top ATR (×74) |
| reading | metadata | categorical | *Not specified.* | n=148, missing=0, classes=148, top ATR:Amber_Lithuania (×1) |
| heating_temperature_c | target | numeric | °C | n=148, missing=130, range 300–900, mean 566.7 ± 205.8 |
| reference_material | target | categorical | *Not specified.* | n=148, missing=0, classes=67, top Clay minerals (×16) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Use only explicitly stated furnace settings for the seven four-hour clay treatments and two two-hour gypsum treatments in each mode. Unheated material has no numeric setpoint. Take the reference material before the first underscore in each SPA name. Collapse heated and unheated clay entries to Clay minerals, preserving the complete native label.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- FTIR spectral library of the major components of archaeological sediments — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14170891/files/FTIR%20spectral%20library%20of%20archaeological%20sediments_Michael%20Toffolo.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Material names match across modes. Physical aliquot identity is unknown. The CSV exports include one additional leading zero. Keep source codes and label-related fields out of predictors.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 1 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Toffolo, Michael (2024). FTIR spectral library of the major components of archaeological sediments. Version v2. https://doi.org/10.5281/zenodo.14170891 © Copyright (C) 2024 The Author.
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
- **Content hash:** `525afbca79dfaf118e00d5b526cc0bc80a48bab7e5769ed6ebd0f58a6aad9188`
- **Processing hash:** `edf3bd91f8a0fd19ddfe68341b8c05b9cf456a1d1693d3fc114de0a004a79b0c` | **metadata hash:** `ce42441cd236de4041c9b475782227dcce9be290a0e4aea66590002885420662`
