# Datasheet — Naturally aged edible oils by IR and Raman

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Three campaigns on overlapping subsets of 100 oil bottles, including transmission, ATR and Raman spectra. Titrated peroxide values are available for collections 1 and 2.
- **Keywords:** Food & beverages, NIR
- **Contributor:** William Gilbraith; Chance Carter; Kristl Adams; Isio Sota-Uba; Barry Lavine; Josh Ottaway; Karl Booksh

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 1488 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | NIR8mm1A | Vertex 70 | NIR | 3899–1.5e+04 cm-1 | 100 | 11512 |
| X2 | NIR24mm1A | Vertex 70 | NIR | 3799–1.5e+04 cm-1 | 298 | 11616 |
| X3 | MIR1A | Vertex 70 | MIR | 699.1–3999 cm-1 | 100 | 3423 |
| X4 | Raman1A | Holospec f/1.8i | Raman | -18.09–1974 cm-1 | 99 | 1340 |
| X5 | NIR2mm1B | Vertex 70 | NIR | 3799–1.5e+04 cm-1 | 100 | 11615 |
| X6 | NIR24mm1B | Vertex 70 | NIR | 3799–1.5e+04 cm-1 | 100 | 11615 |
| X7 | Raman2 | QE65000 | Raman | 17.98–2088 cm-1 | 215 | 1044 |
| X8 | ATRPure3 | Nicolet iS50 | MIR | 402.1–3738 cm-1 | 356 | 6921 |
| X9 | ATRAdulteration3 | Nicolet iS50 | MIR | 402.1–3738 cm-1 | 120 | 6921 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Class | metadata | categorical | *Not specified.* | n=1488, missing=120, classes=20, top 1.0 (×339) |
| PeroxideValue | target | numeric | mEq O2/kg | n=1488, missing=478, range 0.46–165.4, mean 20.9 ± 21.42 |
| file_row | metadata | categorical | *Not specified.* | n=1488, missing=0, classes=356, top 10 (×9) |
| collection | metadata | categorical | *Not specified.* | n=1488, missing=0, classes=4, top 1A (×597) |
| collection_year | metadata | categorical | *Not specified.* | n=1488, missing=0, classes=3, top 2016 (×812) |
| path_mm | metadata | numeric | mm | n=1488, missing=790, range 0.05–24, mean 15.12 ± 10.47 |
| replicate_order | metadata | categorical | *Not specified.* | n=1488, missing=891, classes=3, top 1.0 (×399) |
| class_name_key | metadata | categorical | *Not specified.* | n=1488, missing=715, classes=18, top Extra Cirgin Olive Oil (×339) |
| EVOO | metadata | numeric | *Not specified.* | n=1488, missing=1368, range 10–95, mean 52.38 ± 28.14 |
| Almond | metadata | numeric | *Not specified.* | n=1488, missing=1368, range 0–90, mean 19.25 ± 33.92 |
| Canola | metadata | numeric | *Not specified.* | n=1488, missing=1368, range 0–90, mean 18.5 ± 28.01 |
| Corn | metadata | numeric | *Not specified.* | n=1488, missing=1368, range 0–60, mean 9.875 ± 18.09 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** PeroxideValue in the same source row. AOCS CD-8B-90 titration with thiosulfate, LLNL for set 1 and University of Delaware for set 2. One missing reference in set 1B on both paths. No reference transfer to ATR.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Data for: Raman and Infrared Spectroscopic Analysis: Classification and Peroxide Value Prediction of Naturally Aged Edible Oils — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/ctgg7k4m5g/files/385ff762-d9dd-4d7b-84d7-01c665cbbfb3/file_downloaded`
- Data for: Raman and Infrared Spectroscopic Analysis: Classification and Peroxide Value Prediction of Naturally Aged Edible Oils — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/ctgg7k4m5g/files/3c449dd2-8699-44db-b6c5-d3c940e181a3/file_downloaded`
- Data for: Raman and Infrared Spectroscopic Analysis: Classification and Peroxide Value Prediction of Naturally Aged Edible Oils — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/ctgg7k4m5g/files/499662a7-467b-4394-b700-6ed647fbd3df/file_downloaded`
- Data for: Raman and Infrared Spectroscopic Analysis: Classification and Peroxide Value Prediction of Naturally Aged Edible Oils — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/ctgg7k4m5g/files/6a7dc111-968a-4fdd-9ce4-c2fff34666b5/file_downloaded`
- Data for: Raman and Infrared Spectroscopic Analysis: Classification and Peroxide Value Prediction of Naturally Aged Edible Oils — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/ctgg7k4m5g/files/abf49aee-c5d7-4a55-aec4-b59eea61affb/file_downloaded`
- Data for: Raman and Infrared Spectroscopic Analysis: Classification and Peroxide Value Prediction of Naturally Aged Edible Oils — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/ctgg7k4m5g/files/bbafc12e-4a05-467f-a497-6f8fe90c12a1/file_downloaded`
- Data for: Raman and Infrared Spectroscopic Analysis: Classification and Peroxide Value Prediction of Naturally Aged Edible Oils — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/ctgg7k4m5g/files/c29ad0ef-6124-4f95-ab7e-3725894aaa0c/file_downloaded`
- Data for: Raman and Infrared Spectroscopic Analysis: Classification and Peroxide Value Prediction of Naturally Aged Edible Oils — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/ctgg7k4m5g/files/c9eb515e-4a4e-4882-9b33-88e1d1c7fbf7/file_downloaded`
- Data for: Raman and Infrared Spectroscopic Analysis: Classification and Peroxide Value Prediction of Naturally Aged Edible Oils — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/ctgg7k4m5g/files/dfcd5aa4-9043-4cab-859f-d0bacfc76c97/file_downloaded`
- Data for: Raman and Infrared Spectroscopic Analysis: Classification and Peroxide Value Prediction of Naturally Aged Edible Oils — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/ctgg7k4m5g/files/e58fca6d-fe52-46b5-980f-0eaa748dc86b/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** No shared bottle key. Class codes in collections 1 and 2 skip 4 and may exceed OilClassKey. No code shift is applied. Three all-NaN spectral rows are excluded. Mixture labels in collection 3 do not measure peroxide.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 11 fields, Y: 1 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. William Gilbraith; Chance Carter; Kristl Adams; Isio Sota-Uba; Barry Lavine; Josh Ottaway; Karl Booksh (2024). Data for: Raman and Infrared Spectroscopic Analysis: Classification and Peroxide Value Prediction of Naturally Aged Edible Oils. Version 2. https://doi.org/10.17632/ctgg7k4m5g.2
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1177/27551857251340426](https://doi.org/10.1177/27551857251340426)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `e2b6dc414a6f0920ce60855ac126f875e12a4c30cef86a16d539a5484ba999e4`
- **Processing hash:** `0d4a957fc838c91166e7eb112eccad5ab7edb95e03e76f7f30212a47300e5add` | **metadata hash:** `de772491f3b9d8280b16ce00536ffda464387142e70f8b8028594c07ad36eec8`
