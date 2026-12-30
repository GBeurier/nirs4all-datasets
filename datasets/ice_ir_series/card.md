# Datasheet — Irradiation and warming of laboratory ices

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Irradiation and warming of laboratory ices. Measured source exports on separate native grids.
- **Keywords:** Chemistry, MIR
- **Contributor:** Neisser, Ruby; Walker, Catherine; Cruz-Diaz, Gustavo Adolfo; Sarver, Collette; Moore, Colton; López Holguin, Alejandra; Doehrmann, Katelyn; Widicus Weaver, Susanna

## Composition

- **Alignment:** sample level; 23 sample(s), 500 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 16–30 (mean 21.74).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | series_13898 | *Not specified.* | MIR | 649.9–4000 cm-1 | 407 | 13898 |
| X2 | series_13899 | *Not specified.* | MIR | 649.9–4000 cm-1 | 19 | 13899 |
| X3 | series_13898_2 | *Not specified.* | MIR | 649.9–4000 cm-1 | 22 | 13898 |
| X4 | series_14936 | *Not specified.* | MIR | 399.9–4000 cm-1 | 22 | 14936 |
| X5 | series_393 | *Not specified.* | MIR | 2103–2197 cm-1 | 30 | 393 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| condition_label | metadata | categorical | *Not specified.* | n=500, missing=0, classes=76, top Initial (×23) |
| temperature_k | target | numeric | K | n=500, missing=184, range 1–300, mean 154.5 ± 84.15 |
| exposure_min | target | numeric | min | n=500, missing=348, range 3–190, mean 44.3 ± 34.24 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Irradiation and warming of laboratory ices. Measured source exports on separate native grids.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Experimental data for, 'Irradiation and Sublimation of Astrophysically Relevant H2O:NH3:CO Ices,' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/21908847/files/Experiments-csv.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Retain acquisition groups and the original signal convention. Experimental settings are not independent reference assays.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 3 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Neisser, Ruby; Walker, Catherine; Cruz-Diaz, Gustavo Adolfo; Sarver, Collette; Moore, Colton; López Holguin, Alejandra; Doehrmann, Katelyn; Widicus Weaver, Susanna (2026). Experimental data for, 'Irradiation and Sublimation of Astrophysically Relevant H2O:NH3:CO Ices,'. Version v1. https://doi.org/10.5281/zenodo.21908847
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
- **Content hash:** `7e960edeb6d84213d444717e54d46457d9e12a31466e1e0d97b6ede2fc12c29d`
- **Processing hash:** `5f22ef29818d5b4366cf39861c5fe170af2b3749e8f49a8dd434810a279d9ab0` | **metadata hash:** `0aac821252535f3375a6c7fb61e8ebfde481526284c25561c6fc80e89f49e6ca`
