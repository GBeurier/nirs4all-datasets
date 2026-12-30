# Datasheet — Al-substituted ferrihydrite and goethite

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Geology & planetary materials
- **Description:** Phase labels from the two mineral directories. X-ray diffraction is reported for phase identification.
- **Keywords:** Geology & planetary materials, VSWIR
- **Contributor:** keyan chen

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 13 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Minerals | ASD TerraSpec4 Hi-Res | VSWIR | 350–2500 nm | 13 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| mineral | target | categorical | *Not specified.* | n=13, missing=0, classes=2, top ferrihydrite (×7) |
| substitution_code | metadata | categorical | *Not specified.* | n=13, missing=0, classes=7, top 0 (×2) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Phase labels from the two mineral directories. X-ray diffraction is reported for phase identification.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Visible short-wave infrared reflectance spectroscopy (VSWIR) of Al-substituted goethite and Al-substituted ferrihydrite — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-api/zip/684bwg68w2/download/1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** First ASD intensity vector only. The reference is separate. Filename suffixes are codes, not measured aluminium concentrations. Replicate identities are unavailable.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 1 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. keyan chen (2024). Visible short-wave infrared reflectance spectroscopy (VSWIR) of Al-substituted goethite and Al-substituted ferrihydrite. Version 1. https://doi.org/10.17632/684bwg68w2.1
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *No related publication.*

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `18aa0cb0a51c8b4953137161af5c55447d7cb32f9ee09e3fc88e319bd06e5ed0`
- **Processing hash:** `b4f197c04ed32679a62139907ff53290ed95d3844bcad75f981a1660c0545858` | **metadata hash:** `2c3da8b7ce88807842e582b04ad862bbfd4b18208c2f535674501f2b3479b46f`
