# Datasheet — Raman spectra of cheese sticks

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Raman shifts from 250 to 2000 cm-1 for 192 cheese stick profiles. The final workbook column is the documented producer class: 0 (MK, Shanghai Milkground Food Tech) and 1 (SL, UK Jaredcheese Foods).
- **Keywords:** Food & beverages, Raman
- **Contributor:** Yinsheng Zhang

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 192 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Cheese | *Not specified.* | Raman | 250–2000 cm-1 | 192 | 1751 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Class | target | categorical | *Not specified.* | n=192, missing=0, classes=2, top 0 (×97) |
| reading | metadata | categorical | *Not specified.* | n=192, missing=0, classes=192, top row:10 (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Producer classes declared in the Mendeley Data v1 description and stored in the final column of cheese_Raman.xlsx, Sheet1.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Raman spectra of cheese sticks from two producers — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/v93kscswfg/files/e73bffbb-6a0c-4bdf-844b-20142bb2cf63/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Workbook rows identify observations. Independent specimens, batches, acquisition instrument, excitation and signal units are unspecified.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 1 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Yinsheng Zhang (2023). Raman spectra of cheese sticks from two producers. Version 1. https://doi.org/10.17632/v93kscswfg.1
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
- **Content hash:** `5f71f0774e93d819af394f523df37e8d60d73ce3ca79941ebaddb0f0df81ccf9`
- **Processing hash:** `84575c1757a11a183cca242fb31209ce6e1b1c325926ac74a592a234e71bcc91` | **metadata hash:** `623b99f458e369cce69d89b21a797805dc1fb6975bbf1e645b14a4a9763aee0c`
