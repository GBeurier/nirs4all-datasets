# Datasheet — Crystal violet on SERS and silicon regions

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Four spectra from one Bath deposit, captured on SERS and silicon areas at two laser settings. The 10 percent spectra are averages over 25 points.
- **Keywords:** Chemistry, Raman
- **Contributor:** Robin Jones; Tim Batten; Brian Smith; Alejandro Silhanek

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 4 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | violet_1 | inVia | Raman | 232.3–1958 cm-1 | 2 | 1001 |
| X2 | violet_2 | inVia | Raman | 98.57–3200 cm-1 | 2 | 1945 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| region | target | categorical | *Not specified.* | n=4, missing=0, classes=2, top SERS (×2) |
| power_percent | target | numeric | % | n=4, missing=0, range 10–100, mean 55 ± 51.96 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Four spectra from one Bath deposit, captured on SERS and silicon areas at two laser settings. The 10 percent spectra are averages over 25 points.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset for "Surface Enhanced Raman Scattering of Crystal Violet" — kind `url`, access `open`, license CC-BY-4.0: `https://researchdata.bath.ac.uk/991/4/2021_02_17_Sers_Substrate_num1_Crystal_Violet.txt`
- Dataset for "Surface Enhanced Raman Scattering of Crystal Violet" — kind `url`, access `open`, license CC-BY-4.0: `https://researchdata.bath.ac.uk/991/5/2021_02_17_Sers_Substrate_num1_CrystalViolet_siPart.txt`
- Dataset for "Surface Enhanced Raman Scattering of Crystal Violet" — kind `url`, access `open`, license CC-BY-4.0: `https://researchdata.bath.ac.uk/991/6/2021_02_17_Sers_Substrate_num1_Crystal_Violet.txt`
- Dataset for "Surface Enhanced Raman Scattering of Crystal Violet" — kind `url`, access `open`, license CC-BY-4.0: `https://researchdata.bath.ac.uk/991/7/2021_02_17_Sers_Substrate_num1_CrystalViolet_siPart.txt`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** No independent replicate series. The 100 percent files have a different grid. Electromagnetic simulations are excluded.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Robin Jones; Tim Batten; Brian Smith; Alejandro Silhanek (2021). Dataset for "Surface Enhanced Raman Scattering of Crystal Violet". Version 1. https://doi.org/10.15125/BATH-00991
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1117/12.2590035](https://doi.org/10.1117/12.2590035)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `7c8099cad9c52379ab48367deabd742092ace6d6daf6ba3005c21cd3e283f3bb`
- **Processing hash:** `074e1ec4fa711e2b9b7ad0435671eb514bffd0763ef048f2d3793d659d3410d9` | **metadata hash:** `7d371547801ed19bf02bbe62ab3d0703e4a50452c8eec47f1dbe43c142b50260`
