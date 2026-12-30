# Datasheet — Shifted excitation Raman and fluorescence suppression

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Shifted excitation Raman and fluorescence suppression. Native measured series, with the original sampling retained.
- **Keywords:** Chemistry, Raman
- **Contributor:** Stephanos Yerolatsitis; András Kufcsák; Katjana Ehrlich; Harry Wood; Susan Fernandes; Tom Quinn; Vikki Young; Katie Hamilton; Ahsan R. Akram; Robert Thomson; Keith Finlayson; Kevin Dhaliwal; James Stone

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 18 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | figure_10 783.62 | Ocean Insight QE-PRO | Raman | 828.4–2660 none | 1 | 1044 |
| X10 | figure_7b 785.844 nm | Ocean Insight QE-PRO | Raman | 841.9–992.2 nm | 1 | 1030 |
| X11 | figure_7c 784.55 nm | Ocean Insight QE-PRO | Raman | 841.9–992.2 nm | 1 | 1030 |
| X12 | figure_7c 785.52 nm | Ocean Insight QE-PRO | Raman | 841.9–992.2 nm | 1 | 1030 |
| X13 | figure_7d 784.551 nm | Ocean Insight QE-PRO | Raman | 839.6–992.2 nm | 1 | 1044 |
| X14 | figure_7d 786.011 nm | Ocean Insight QE-PRO | Raman | 839.6–992.2 nm | 1 | 1044 |
| X15 | figure_8 Sheet1 | Ocean Insight QE-PRO | Raman | 102.4–3201 cm-1 | 1 | 1066 |
| X16 | figure_9 raw data | Ocean Insight QE-PRO | Raman | 839.8–992.2 nm | 2 | 1043 |
| X17 | figure_9 pure ethanol | Ocean Insight QE-PRO | Raman | 34.41–2949 cm-1 | 1 | 1024 |
| X2 | figure_10 784.74 | Ocean Insight QE-PRO | Raman | 828.4–2660 none | 1 | 1044 |
| X3 | figure_4 a | Ocean Insight QE-PRO | Raman | 841.9–992.2 none | 1 | 1030 |
| X4 | figure_4 b | Ocean Insight QE-PRO | Raman | 841.9–992.2 none | 1 | 1030 |
| X5 | figure_6 785.52 nm | Ocean Insight QE-PRO | Raman | 841.9–992.2 none | 1 | 1030 |
| X6 | figure_6 785.84 nm | Ocean Insight QE-PRO | Raman | 841.9–992.2 none | 1 | 1030 |
| X7 | figure_7a 785.52 nm | Ocean Insight QE-PRO | Raman | 841.9–992.2 nm | 1 | 1030 |
| X8 | figure_7a 785.84 nm | Ocean Insight QE-PRO | Raman | 841.9–992.2 nm | 1 | 1030 |
| X9 | figure_7b 785.1980 nm | Ocean Insight QE-PRO | Raman | 841.9–992.2 nm | 1 | 1030 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| figure | metadata | categorical | *Not specified.* | n=18, missing=0, classes=9, top figure_9 (×3) |
| source_sheet | metadata | categorical | *Not specified.* | n=18, missing=0, classes=14, top 785.52 nm (×3) |
| raman_material | target | categorical | *Not specified.* | n=18, missing=0, classes=4, top Sesame oil (×13) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Use the published material for each figure and the two native Figure 9 sheet names. Verify both Figure 4 profiles and axes against Figure 7b before assignment.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset for "Sub millimetre flexible fibre probe for background and fluorescence free Raman spectroscopy" — kind `url`, access `open`, license CC-BY-4.0: `https://researchdata.bath.ac.uk/1006/1/data.zip`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Do not pool raw counts, processed spectra or excitation pairs. The axis label in Figure 10 requires confirmation. No subject-level data are identified. Keep source codes and label-related fields out of predictors.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 0 fields, Y: 1 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Stephanos Yerolatsitis; András Kufcsák; Katjana Ehrlich; Harry Wood; Susan Fernandes; Tom Quinn; Vikki Young; Katie Hamilton; Ahsan R. Akram; Robert Thomson; Keith Finlayson; Kevin Dhaliwal; James Stone (2021). Dataset for "Sub millimetre flexible fibre probe for background and fluorescence free Raman spectroscopy". Version 1. https://doi.org/10.15125/BATH-01006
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
- **Content hash:** `1217be514efa0bde14e4b453e1fe770e785c7ab50a10faa820e46a0e2139cdd9`
- **Processing hash:** `0b57a62b6443495ad8874d0e5ecfa550a53159f165b961f1a0e1fe0566e0a261` | **metadata hash:** `44e8f23d8a11a9920d08ff44ddf6df93fd043f7661412fd5181a9b68e22f17ee`
