# Datasheet — ATR-FTIR spectra of Latvian and commercial honeys

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Twenty-eight columns on a descending wavenumber grid, transposed without changing the signals. The original column codes identify spectra.
- **Keywords:** Food & beverages, MIR
- **Contributor:** Brangule, Agnese; Skadins, Ingus; Labsvārds, Krišs Dāvids; Viksna, Arturs; Bandere, Dace

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 28 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Honey | Thermo Fisher Scientific Nicolet iS5 | MIR | 500–4000 cm-1 | 28 | 7261 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| column_code | metadata | categorical | *Not specified.* | n=28, missing=0, classes=28, top ApI_1 (×1) |
| floral_origin | target | categorical | *Not specified.* | n=28, missing=0, classes=9, top Willow (×7) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Published botanical prefix dictionary, case-insensitive, with the commercial Manuka comparator. The numerical suffix is excluded.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Characterization of Latvian honey through FTIR–ATR spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15231441/files/Characterization%20of%20Latvian%20honey%20through%20FTIR%E2%80%93ATR%20spectroscopy%20%281%29.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The paper supports seven Willow codes despite the four reported in the notice. Physical independence and signal scale remain unresolved. Keep source codes and label-related fields out of predictors.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 0 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Brangule, Agnese; Skadins, Ingus; Labsvārds, Krišs Dāvids; Viksna, Arturs; Bandere, Dace (2025). Characterization of Latvian honey through FTIR–ATR spectroscopy. Version V1. https://doi.org/10.5281/zenodo.15231441
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.3390/antibiotics12050816](https://doi.org/10.3390/antibiotics12050816)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `5030e9c576c8aa6a4bc627a1e5d8de883d338da28eaca3ee04402595011c82cc`
- **Processing hash:** `7cf4b578d9b38ced3256ac8709bd142dbbac915c71a555545bf96bffc2275f01` | **metadata hash:** `5c7c4350fea943bf27010a298483ee1904fefccdeb7642dfcc423360ebce7473`
