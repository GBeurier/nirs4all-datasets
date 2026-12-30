# Datasheet — Apple spectra and refractometric soluble solids

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** One indexed 381-row matrix and 240 absorbance profiles keyed to two SSC readings for each of 120 apple codes. OPUS, MAT and CSV profiles agree for the latter series.
- **Keywords:** Food & beverages, NIR
- **Contributor:** 婉旭 赵

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 621 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Apple 2 absorbance | MPA | NIR | 4000–1.2e+04 cm-1 | 240 | 8296 |
| X2 | Apple 1 matrix | *Not specified.* | NIR | 1–1037 index | 381 | 1037 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| reading | metadata | categorical | *Not specified.* | n=621, missing=0, classes=621, top 001n0 (×1) |
| reading_code | metadata | categorical | *Not specified.* | n=621, missing=381, classes=2, top n0 (×120) |
| acquired | metadata | categorical | *Not specified.* | n=621, missing=381, classes=240, top 19/07/2026 02:22:25.452 (GMT+8) (×1) |
| ssc | target | numeric | *Not specified.* | n=621, missing=381, range 9.2–16.8, mean 13.57 ± 1.285 |
| matrix_row | metadata | numeric | *Not specified.* | n=621, missing=240, range 1–381, mean 191 ± 110.1 |
| unkeyed_ssc | metadata | numeric | *Not specified.* | n=621, missing=240, range 7.8–17.1, mean 12.32 ± 1.758 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Refractometry per source description. Apple 2 values are keyed by fruit code and n0/n1 in the two-row workbook and checked against the separate label vector. The source does not name a unit.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- NIR spectral dataset and soluble solids content of apples — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-api/zip/bbhnwymkx7/download/1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The first series has no fruit keys or explicit axis. Its SSC vector stays in metadata. No unit was declared for SSC. The two reading codes do not establish measurement geometry.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 3 fields, Y: 1 fields, passport: 2 fields, measurements: 1 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. 婉旭 赵 (2026). NIR spectral dataset and soluble solids content of apples. Version 1. https://doi.org/10.17632/bbhnwymkx7.1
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
- **Content hash:** `64961758d042047a87ef9f6be373e706d7c9a2c540d342a5e9b78926b01d6dac`
- **Processing hash:** `173746e282df0ffcf1d7d45a4851988296dbcd50d9917421938cc9bab6e4464e` | **metadata hash:** `7c9050b27a85669b0181b00cfe6f06b91c436cc4216560c1607d40a1c6e33c1c`
