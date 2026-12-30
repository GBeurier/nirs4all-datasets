# Datasheet — Mean reflectance of semiconductor materials

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Mean reflectance of semiconductor materials. Measured source exports on separate native grids.
- **Keywords:** Polymers & manufactured materials, TIR
- **Contributor:** Hsu, Kuei-Shen; de Lima Ribeiro, Andrea; Röder, Christian; Beyer, Jan; Fuchs, Margret; Heitmann, Johannes; Gloaguen, Richard

## Composition

- **Alignment:** sample level; 18 sample(s), 49 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | lwir | *Not specified.* | TIR | 7644–1.232e+04 nm | 16 | 103 |
| X2 | mwir | *Not specified.* | MIR | 2708–5279 nm | 15 | 308 |
| X3 | vnir_swir | *Not specified.* | VSWIR | 378.2–2502 nm | 18 | 450 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| material | target | categorical | *Not specified.* | n=18, missing=0, classes=6, top Si (×6) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Mean reflectance of semiconductor materials. Measured source exports on separate native grids.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- HSI-4-Semicon – a reflection hyperspectral imaging dataset of common semiconductors — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/19113006/files/HSI.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Retain acquisition groups and the original signal convention. Experimental settings are not independent reference assays.
- **Curated views:** M: 0 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Hsu, Kuei-Shen; de Lima Ribeiro, Andrea; Röder, Christian; Beyer, Jan; Fuchs, Margret; Heitmann, Johannes; Gloaguen, Richard (2026). HSI-4-Semicon – a reflection hyperspectral imaging dataset of common semiconductors. Version v1. https://doi.org/10.5281/zenodo.19113006
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1117/12.3017512](https://doi.org/10.1117/12.3017512)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `ad96d43a6e01390ea286fdea27fef4aee0772b2bf0aeda448794dada99f2d14a`
- **Processing hash:** `6f81bcbeb234098bb11808f5569d74aa4b0fbfe4b4d1a1fdc710c65b9628a33d` | **metadata hash:** `68ceceb87054bb3829c9cabf531fc34142f68003fbd4e76845d792f6c26e0210`
