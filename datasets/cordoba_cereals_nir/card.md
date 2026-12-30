# Datasheet — Córdoba whole and ground cereal spectra

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Release 2. Six cereal tables with member-specific instrument, preparation, moisture and protein methods. Raw reference codes are retained with zero placeholders masked in numeric assays.
- **Keywords:** Food & beverages, NIR
- **Contributor:** sensAIfood (IG19145)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 489 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Barely_sensAIfood_UnivCordoba_v2.csv | Foss NIRSystem5000 | NIR | 1100–2498 nm | 178 | 700 |
| X2 | BarleyGround_sensAIfood_UnivCordoba.csv | Foss NIRSystem6500 | NIR | 400–2498 nm | 7 | 1050 |
| X3 | Maize_sensAIfood_UnivCordoba_v2.csv | Foss NIRSystem5000 | NIR | 1100–2498 nm | 141 | 700 |
| X4 | Wheat_sensAIfood_UnivCordoba_v2.csv | Foss NIRSystem5000 | NIR | 1100–2498 nm | 149 | 700 |
| X5 | Wheat2_sensAIfood_UnivCordoba.csv | Foss NIRSystem6500 | NIR | 400–2498 nm | 2 | 1050 |
| X6 | WheatGround_sensAIfood_UnivCordoba_v2.csv | Foss NIRSystem6500 | NIR | 400–2498 nm | 12 | 1050 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| ID | metadata | categorical | *Not specified.* | n=489, missing=0, classes=489, top 174 (×1) |
| Spectrometer | metadata | categorical | *Not specified.* | n=489, missing=0, classes=2, top FOSS_NIRSystem5000 (×468) |
| Cereal | metadata | categorical | *Not specified.* | n=489, missing=0, classes=3, top barley (×185) |
| Variety | metadata | categorical | *Not specified.* | n=489, missing=0, classes=2, top Unknown (×477) |
| Country | metadata | categorical | *Not specified.* | n=489, missing=0, classes=1, top Spain (×489) |
| Year | metadata | categorical | *Not specified.* | n=489, missing=0, classes=3, top 1998 (×419) |
| member | metadata | categorical | *Not specified.* | n=489, missing=0, classes=6, top Barely_sensAIfood_UnivCordoba_v2.csv (×178) |
| preparation | metadata | categorical | *Not specified.* | n=489, missing=0, classes=2, top whole (×470) |
| reading | metadata | categorical | *Not specified.* | n=489, missing=0, classes=489, top 1:174 (×1) |
| moisture_raw | metadata | categorical | *Not specified.* | n=489, missing=0, classes=131, top 12.0 (×18) |
| moisture_unit | metadata | categorical | *Not specified.* | n=489, missing=0, classes=1, top % (×489) |
| moisture_method | metadata | categorical | *Not specified.* | n=489, missing=0, classes=1, top dry in oven (×489) |
| moisture | target | numeric | % | n=489, missing=0, range 1.8–14.4, mean 10.82 ± 2.436 |
| protein_raw | metadata | categorical | *Not specified.* | n=489, missing=0, classes=124, top 8.1000004 (×19) |
| protein_unit | metadata | categorical | *Not specified.* | n=489, missing=0, classes=1, top % protein (×489) |
| protein_method | metadata | categorical | *Not specified.* | n=489, missing=0, classes=1, top Kjeldahl (×489) |
| protein | target | numeric | % | n=489, missing=0, range 3.3–15.2, mean 9.717 ± 2.026 |
| moisture_basis | metadata | categorical | *Not specified.* | n=489, missing=0, classes=1, top as-is (×489) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Release 2. Six cereal tables with member-specific instrument, preparation, moisture and protein methods. Raw reference codes are retained with zero placeholders masked in numeric assays.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- 4) sensAIfood cereal NIR data (wheat, maze, barley) and reference protein and moisture (University of Cordoba set) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/16759587/files/sensAIfood_UnivCordoba_v2.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Check the individual basis fields before comparing percentages. Cross-table physical equivalence is unresolved.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 10 fields, Y: 2 fields, passport: 6 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. sensAIfood (IG19145) (2025). 4) sensAIfood cereal NIR data (wheat, maze, barley) and reference protein and moisture (University of Cordoba set). Version v2. https://doi.org/10.5281/zenodo.16759587. Data contribution by Dolores Pérez Marín.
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
- **Content hash:** `bca78e9164653a1855bfc6a63a0b12f7e3fee1ba100a9db48bddf7b7e6cec196`
- **Processing hash:** `7607ec100705e3df1cc6ed2cc8aa045222715a7ee4df20963ce0207163d892cf` | **metadata hash:** `cb05e7402aaf467384c436a33eee590cf7dfd9e35748a0f4302be346ace7e263`
