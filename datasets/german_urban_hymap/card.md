# Datasheet — German image spectral library of urban surface materials

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** HyMap pixels acquired over Dresden (1999, 2000, 2003), Potsdam (1999) and Munich (2007). The three native classifications are linked to each spectrum through its header and the material dictionary. The 113 original coordinates are in micrometres (0.455 to 2.449), with a reported FWHM of 0.015 micrometre.
- **Keywords:** Polymers & manufactured materials, hyperspectral
- **Contributor:** Heiden, Uta; Heldens, Wieke; Jilge, Marianne; Ji, Chaonan

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 5102 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | HyMap | HyMap | hyperspectral | 0.455–2.449 none | 5102 | 113 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| lc_old | metadata | categorical | *Not specified.* | n=5102, missing=0, classes=22, top rtil (×589) |
| description | metadata | categorical | *Not specified.* | n=5102, missing=0, classes=22, top Clay ceramic (roof) (×589) |
| GENLIB_LCH_BuC_MG | target | categorical | *Not specified.* | n=5102, missing=0, classes=6, top Plastic (×1682) |
| GENLIB_LCH_BuC_AMT | target | categorical | *Not specified.* | n=5102, missing=1657, classes=11, top Clay ceramic (×750) |
| EAGLE_LCC | target | categorical | *Not specified.* | n=5102, missing=0, classes=9, top Conventional buildings (×2439) |
| native_axis_unit | metadata | categorical | *Not specified.* | n=5102, missing=0, classes=1, top micrometre (×5102) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Depositor labels from field-supported selection of pure pixels and spectral dissimilarity analysis. ENVI header arrays were checked against lut.csv for each material code.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- German image spectral library of urban surface materials — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/12192460/files/DLR.hdr?download=1`
- German image spectral library of urban surface materials — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/12192460/files/DLR.sli?download=1`
- German image spectral library of urban surface materials — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/12192460/files/lut.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The catalog enum has no micrometre value. Axis unit none keeps the native numerical grid, with its unit in native_axis_unit. 986 rows repeat other spectra exactly. No city or date is assigned to individual rows. Detailed artificial material type is missing on 1,657 rows.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 3 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Heiden, Uta; Heldens, Wieke; Jilge, Marianne; Ji, Chaonan (2024). German image spectral library of urban surface materials. Version v1.0.0. https://doi.org/10.5281/zenodo.12192460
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
- **Content hash:** `397c4908c55fb94f08c6fb7eb29193696c991639c7075bd0ff4ea61ed8d50b11`
- **Processing hash:** `8cf50a433811535ffc310a04d88aebf7b7b39f751fc8be54d7e7311a39ca7ba3` | **metadata hash:** `7f52f320fa6d38ea018c823468e4cca6a436757e4d547eacf2cc969458345a15`
