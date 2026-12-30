# Datasheet — Plastic particle reflectance library

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Reflectance spectra by polymer, colour and particle fraction.
- **Keywords:** Polymers & manufactured materials, VSWIR
- **Contributor:** Wesołowska, Agnieszka; Piekarczyk, Jan

## Composition

- **Alignment:** sample level; 48 sample(s), 1782 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 20–51 (mean 37.12).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | pvc | *Not specified.* | VSWIR | 350–2500 nm | 360 | 2151 |
| X2 | library | *Not specified.* | VSWIR | 350–2500 nm | 1362 | 2151 |
| X3 | hdpe | *Not specified.* | VSWIR | 350–2500 nm | 60 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| plastic_type | target | categorical | *Not specified.* | n=1782, missing=0, classes=6, top PVC (×563) |
| color | target | categorical | *Not specified.* | n=1782, missing=0, classes=7, top Transparent (×1362) |
| fraction | target | categorical | *Not specified.* | n=1782, missing=0, classes=6, top 2mm (×444) |
| measurement_id | metadata | categorical | *Not specified.* | n=1782, missing=0, classes=51, top 00000 (×48) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Reflectance spectra by polymer, colour and particle fraction.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- VIS–NIR–SWIR microplastics spectral library — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20180898/files/PVC_colour.csv?download=1`
- VIS–NIR–SWIR microplastics spectral library — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20180898/files/clean_reference_library.csv?download=1`
- VIS–NIR–SWIR microplastics spectral library — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20180898/files/clean_reference_single_files.zip?download=1`
- VIS–NIR–SWIR microplastics spectral library — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20180898/files/hdpe_black.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Measurement identifiers are local. Group repeated spectra of a material and fraction together.
- **Curated views:** M: 1 fields, Y: 3 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Wesołowska, Agnieszka; Piekarczyk, Jan (2026). VIS–NIR–SWIR microplastics spectral library. Version 1.0. https://doi.org/10.5281/zenodo.20180898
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
- **Content hash:** `086c03bfc5e9cedc0ae18274a6d3ecdb2cdb8e301f6ab85a7a35d06114a265fe`
- **Processing hash:** `8f5f0b315f32d5cc2e4847657aae9356508ab51ba7506d6cc1dda163f46bfe9f` | **metadata hash:** `fa589d6ff1a7822bfdd754f0e10c8bcafa146e8712c250f1dd32480831f1dc9c`
