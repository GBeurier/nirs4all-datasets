# Datasheet — Ilmenite and geikielite Raman standards

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Geology & planetary materials
- **Description:** Raman spectra linked by vial key to nominal ilmenite proportions.
- **Keywords:** Geology & planetary materials, Raman
- **Contributor:** Breitenfeld, Laura B.; Dyar, M. Darby; Tokle, Leif; Robertson, Kevin

## Composition

- **Alignment:** sample level; 9 sample(s), 9 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | raman | BRAVO | Raman | 300–1500 cm-1 | 9 | 601 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| vial | metadata | categorical | *Not specified.* | n=9, missing=0, classes=9, top ilm1 (×1) |
| ilmenite_pct | target | numeric | % | n=9, missing=0, range 0–100, mean 35.11 ± 37.13 |
| geikielite_pct | metadata | numeric | *Not specified.* | n=9, missing=0, range 0–100, mean 64.89 ± 37.13 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Raman spectra linked by vial key to nominal ilmenite proportions.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Raman Spectroscopy of the Ilmentite – Geikielite Solid Solution — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/10210991/files/231101_ilmenite_metadata.csv?download=1`
- Raman Spectroscopy of the Ilmentite – Geikielite Solid Solution — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/10210991/files/231101_ilmenite_spectra.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Nine records only. The complementary percentage and vial labels disclose composition.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 3 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Breitenfeld, Laura B.; Dyar, M. Darby; Tokle, Leif; Robertson, Kevin (2023). Raman Spectroscopy of the Ilmentite – Geikielite Solid Solution. Version v1. https://doi.org/10.5281/zenodo.10210991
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
- **Content hash:** `e32795c5482c23a1babb17a2b5251b9fba6a48dae28afce2d9c2be65fd0265d3`
- **Processing hash:** `ac4e28e1871e994b3aeac1858ff7bffd7da3e5aa341c593bc02fbf04c528a2cd` | **metadata hash:** `ba3b0502bed78f4e598fd67620ce6422ff7b87eaa9a423c76c037caadd81a860`
