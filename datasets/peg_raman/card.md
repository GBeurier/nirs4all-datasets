# Datasheet — PEG Raman mean spectra

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Dried PEG droplet spectra grouped by nominal molar mass.
- **Keywords:** Polymers & manufactured materials, Raman
- **Contributor:** Tewes, Thomas J.

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 32 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | normalized | *Not specified.* | Raman | 442–1598 cm-1 | 16 | 1015 |
| X2 | processed | *Not specified.* | Raman | 442–1598 cm-1 | 16 | 1015 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| subset | metadata | categorical | *Not specified.* | n=16, missing=0, classes=2, top calibration (×8) |
| nominal_mass | target | numeric | kg/mol | n=16, missing=0, range 1–35, mean 11 ± 11.09 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Dried PEG droplet spectra grouped by nominal molar mass.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Mean Raman Spectra of Polyethylene Glycol (PEG) Samples with Different Molecular Weights — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18298725/files/PEG_Raman_MeanSpectra_CalVal.xlsx?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Each row is a mean. Nominal labels are not assays.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Tewes, Thomas J. (2026). Mean Raman Spectra of Polyethylene Glycol (PEG) Samples with Different Molecular Weights. Version v1. https://doi.org/10.5281/zenodo.18298725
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
- **Content hash:** `f7f37ff9b6934a2a869fda2f97e3978ab1fb51e4216c834c473f1f4a2d2e3a9f`
- **Processing hash:** `bcbcff9c865d34c631ae4b34b1df6b78b1b3640c3b14f71a4bfe4b0514f29c12` | **metadata hash:** `1a8e2df9217161c88eee5b88ef6712c007cd6823a6a882738d27b2dbeb93b0ad`
