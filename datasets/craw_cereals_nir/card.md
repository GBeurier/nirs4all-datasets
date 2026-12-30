# Datasheet — CRA-W cereal spectra and chemical references

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Nineteen cereal tables with individual instruments, grids and analytical dictionaries. Thirteen contain references. Six are spectra only. The original columns retain zeros, and zero placeholders are masked in the numeric assays.
- **Keywords:** Food & beverages, NIR
- **Contributor:** sensAIfood (IG19145)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 17130 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Moisture/Barley_sensAIfood_Moist_337_XDS_CRAW.csv | Foss XDS Monochromator XM-1000 | NIR | 400–2498 nm | 337 | 1050 |
| X10 | Moisture_and_Protein/Barley_sensAIfood_Prot_Moist_636_XDS_CRAW.csv | Foss XDS Monochromator XM-1000 | NIR | 400–2498 nm | 636 | 1050 |
| X11 | Moisture_and_Protein/WheatDurum_sensAIfood_Prot_Moist_500_XDS_CRAW.csv | Foss XDS Monochromator XM-1000 | NIR | 400–2498 nm | 500 | 1050 |
| X12 | Protein/Barley_sensAIfood_Protein_2096_NIRS5000_CRAW.csv | Foss NIRSystem5000 | NIR | 1100–2498 nm | 2096 | 700 |
| X13 | Protein/Maize_sensAIfood_Protein_549_NIRS5000_CRAW.csv | Foss NIRSystem5000 | NIR | 1100–2498 nm | 549 | 700 |
| X14 | Protein/Spelt_sensAIfood_Protein_411_XDS_CRAW.csv | Foss XDS Monochromator XM-1000 | NIR | 400–2498 nm | 411 | 1050 |
| X15 | Protein/Spelt_sensAIfood_Protein_45_XDS_CRAW.csv | Foss XDS Monochromator XM-1000 | NIR | 400–2498 nm | 45 | 1050 |
| X16 | Protein/WheatDurum_sensAIfood_Protein_125_XDS_CRAW.csv | Foss XDS Monochromator XM-1000 | NIR | 400–2498 nm | 125 | 1050 |
| X17 | Protein/Wheat_sensAIfood_Protein_231_XDS_CRAW.csv | Foss XDS Monochromator XM-1000 | NIR | 400–2498 nm | 231 | 1050 |
| X18 | Protein/Wheat_sensAIfood_Protein_500_XDS_CRAW.csv | Foss XDS Monochromator XM-1000 | NIR | 400–2498 nm | 500 | 1050 |
| X19 | Protein/Wheat_sensAIfood_Protein_5046_NIRS5000_CRAW.csv | Foss NIRSystem5000 | NIR | 1100–2498 nm | 5046 | 700 |
| X2 | Moisture/Barley_sensAIfood_Moist_985_NIRS5000_CRAW.csv | Foss NIRSystem5000 | NIR | 1100–2498 nm | 985 | 700 |
| X3 | Moisture/Maize_sensAIfood_Moist_585_NIRS5000_CRAW.csv | Foss NIRSystem5000 | NIR | 1100–2498 nm | 585 | 700 |
| X4 | Moisture/Spelt_sensAIfood_Moist_198_XDS_CRAW.csv | Foss XDS Monochromator XM-1000 | NIR | 400–2498 nm | 198 | 1050 |
| X5 | Moisture/Spelt_sensAIfood_Moist_411_XDS_CRAW.csv | Foss XDS Monochromator XM-1000 | NIR | 400–2498 nm | 411 | 1050 |
| X6 | Moisture/Wheat2_sensAIfood_Moist_500_XDS_CRAW.csv | Foss XDS Monochromator XM-1000 | NIR | 400–2498 nm | 500 | 1050 |
| X7 | Moisture/WheatDurum_sensAIfood_Moist_170_XDS_CRAW.csv | Foss XDS Monochromator XM-1000 | NIR | 400–2498 nm | 170 | 1050 |
| X8 | Moisture/Wheat_sensAIfood_Moist_3305_NIRS5000_CRAW.csv | Foss NIRSystem5000 | NIR | 1100–2498 nm | 3305 | 700 |
| X9 | Moisture/Wheat_sensAIfood_Moist_500_XDS_CRAW.csv | Foss XDS Monochromator XM-1000 | NIR | 400–2498 nm | 500 | 1050 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| ID | metadata | categorical | *Not specified.* | n=17130, missing=0, classes=17130, top Barley_8_0001 (×1) |
| Spectrometer | metadata | categorical | *Not specified.* | n=17130, missing=0, classes=2, top FOSS_NIRSystem5000 (×12566) |
| Cereal | metadata | categorical | *Not specified.* | n=17130, missing=0, classes=4, top wheat (×10877) |
| Variety | metadata | categorical | *Not specified.* | n=17130, missing=0, classes=2, top Unknown (×16335) |
| Country | metadata | categorical | *Not specified.* | n=17130, missing=0, classes=1, top Belgium (×17130) |
| Year | metadata | categorical | *Not specified.* | n=17130, missing=0, classes=33, top 2017 (×1509) |
| member | metadata | categorical | *Not specified.* | n=17130, missing=0, classes=19, top Protein/Wheat_sensAIfood_Protein_5046_NIRS5000_CRAW.csv (×5046) |
| preparation | metadata | categorical | *Not specified.* | n=17130, missing=0, classes=1, top whole (×17130) |
| reading | metadata | categorical | *Not specified.* | n=17130, missing=0, classes=17130, top 10:Barley_8_0001 (×1) |
| moisture_raw | metadata | categorical | *Not specified.* | n=17130, missing=0, classes=1170, top 0 (×9023) |
| moisture_unit | metadata | categorical | *Not specified.* | n=17130, missing=0, classes=2, top Not available - column filled with zero values (×9003) |
| moisture_method | metadata | categorical | *Not specified.* | n=17130, missing=9003, classes=5, top Moisture Ika (raw) (×4290) |
| moisture | target | numeric | % | n=17130, missing=11070, range 7.64–59.3, mean 13.82 ± 4.871 |
| protein_raw | metadata | categorical | *Not specified.* | n=17130, missing=0, classes=1375, top 0 (×6991) |
| protein_unit | metadata | categorical | *Not specified.* | n=17130, missing=0, classes=2, top % protein (×10139) |
| protein_method | metadata | categorical | *Not specified.* | n=17130, missing=6991, classes=9, top Prot_K_DM57 (Protein Kjeldahl (DM 5.7)) (×5046) |
| moisture_basis | metadata | categorical | *Not specified.* | n=17130, missing=17130, classes=0, — |
| protein | target | numeric | % | n=17130, missing=9038, range 5.58–20.25, mean 11.48 ± 1.764 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Nineteen cereal tables with individual instruments, grids and analytical dictionaries. Thirteen contain references. Six are spectra only. The original columns retain zeros, and zero placeholders are masked in the numeric assays.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- 3) sensAIfood cereal NIR data (wheat, maze, barley, spelt) and reference protein and moisture (CRA-W set) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/16108496/files/sensAIfood_CRAW.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Reference bases and methods vary by member. XDS predictions are not independent assays. IDs apply only within a table. Exact repetitions occur across views, so rows are not independent.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 13 fields, Y: 2 fields, passport: 3 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. sensAIfood (IG19145) (2025). 3) sensAIfood cereal NIR data (wheat, maze, barley, spelt) and reference protein and moisture (CRA-W set). Version 1. https://doi.org/10.5281/zenodo.16108496. Data contribution by Vincent Baeten. © sensAIfood (IG19145)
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
- **Content hash:** `cb21cff1d1b11e8a3199166ccc2de479898a0b2769e10dad9f1e3e50fbb87764`
- **Processing hash:** `99b39af9750bd4e2df4e1785817318fe4e9fb3d451c6094501ee016ad82cab40` | **metadata hash:** `d9b0ab04c2711d46fd6cf350ff467250b98a58a73452bc98d952b3e96be4e080`
