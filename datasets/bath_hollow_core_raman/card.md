# Datasheet — Hollow-core fibre Raman and SERS series

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Hollow-core fibre Raman and SERS series. Native measured series, with the original sampling retained.
- **Keywords:** Chemistry, Raman
- **Contributor:** Stephanos Yerolatsitis

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 17 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Figure 4 | Avantes SensLine Hero | Raman | 50.49–2965 cm-1 | 2 | 1024 |
| X2 | Figure 5 | Avantes SensLine Hero | Raman | 50.49–2965 cm-1 | 3 | 1024 |
| X3 | Figure 6 | Avantes SensLine Hero | Raman | 52.93–2968 cm-1 | 2 | 1024 |
| X4 | Figure 7 | inVia | Raman | 101.1–3201 cm-1 | 1 | 3197 |
| X5 | Figure 8 | Avantes SensLine Hero | Raman | 52.93–2968 cm-1 | 2 | 1024 |
| X6 | Figure 9 | Avantes SensLine Hero | Raman | 52.93–2968 cm-1 | 2 | 1024 |
| X7 | Figure 10 | Avantes SensLine Hero | Raman | 52.93–2968 cm-1 | 2 | 1024 |
| X8 | Figure 11 | Avantes SensLine Hero | Raman | 52.93–2968 cm-1 | 3 | 1024 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| figure | metadata | categorical | *Not specified.* | n=17, missing=0, classes=8, top 11 (×3) |
| raman_material | target | categorical | *Not specified.* | n=17, missing=7, classes=4, top Porcine fat (×4) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Match the archive figure keys and index to documented sample materials in the article. Backgrounds and the undocumented short exposure remain missing.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset for Ultra-low background Raman sensing using a negative-curvature fibre and no distal optics — kind `url`, access `open`, license CC-BY-4.0: `https://researchdata.bath.ac.uk/559/1/dataset.zip`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Figure-level traces include backgrounds, probe comparisons and a separate microscope reference. No specimen-level keys. Keep source codes and label-related fields out of predictors.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 0 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Stephanos Yerolatsitis (2018). Dataset for Ultra-low background Raman sensing using a negative-curvature fibre and no distal optics. Version 1. https://doi.org/10.15125/BATH-00559
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1002/jbio.201800239](https://doi.org/10.1002/jbio.201800239)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `47ff63fe146a74e5d687cd7c1825e5d1760b3f98d1ddf106a1ee98af1376e8d4`
- **Processing hash:** `6f6fd2708235ca15d890ba8cbc99c34aedd23baf6ea4eb29d5b41414ebacf988` | **metadata hash:** `35a2cfc14e5a1d2c1c7a05d25ec114dbb2a673f05c4c59ddb16173437adb88e3`
