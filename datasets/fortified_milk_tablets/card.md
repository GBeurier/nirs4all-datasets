# Datasheet — Fortified milk tablet candy, Raman spectra

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Fortified milk tablet candy, Raman spectra. Native measured series, with the original sampling retained.
- **Keywords:** Food & beverages, Raman
- **Contributor:** Yinsheng Zhang

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 15 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Milk tablets | *Not specified.* | Raman | 250–2339 cm-1 | 15 | 2090 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| workbook_row | metadata | categorical | *Not specified.* | n=15, missing=0, classes=15, top 2 (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Raman Spectra of Compressed Milk Tablet Candy, with Calcium and Vitamin A,D additives — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-api/zip/h52wy69bss/download/3`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Row keys only. No individual concentration or batch identifiers.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Yinsheng Zhang (2021). Raman Spectra of Compressed Milk Tablet Candy, with Calcium and Vitamin A,D additives. Version 3. https://doi.org/10.17632/h52wy69bss.3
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
- **Content hash:** `9d0bbfda7f9fe7a58e9f52ad7d90306414c93c420882b31d400c6214944d132c`
- **Processing hash:** `da2136fe449736865f23d5ec95c69faf311fadefd73b38f08f9f7c83d6e5bf44` | **metadata hash:** `0d321cbead10ce23dc9ab6e735604a23b9a1b3425a44dd55b5fb305504612d74`
