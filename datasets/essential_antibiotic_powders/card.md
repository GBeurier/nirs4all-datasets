# Datasheet — Mean experimental spectra of antibiotic powders

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Pharmaceutical & forensic
- **Description:** Five experimental workbooks with ATR-FTIR and Raman measurements at 488, 532, 633 and 1064 nm. The two 633 nm grids remain distinct.
- **Keywords:** Pharmaceutical & forensic, MIR
- **Contributor:** Aaron Mclean; Sophie Crouch; Magdalena Giergiel; Callum Gassner; Ava Rossetti; Ekaterina Izgorodina; Kamila Kochan

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 49 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | ATR-FTIR 1000 | *Not specified.* | MIR | 799.3–3999 cm-1 | 14 | 1000 |
| X2 | Raman 488 nm 1198 | *Not specified.* | Raman | 97.73–4000 cm-1 | 2 | 1198 |
| X3 | Raman 532 nm 1000 | *Not specified.* | Raman | -261.4–3600 cm-1 | 9 | 1000 |
| X4 | Raman 633 nm 988 | *Not specified.* | Raman | 95.41–4000 cm-1 | 7 | 988 |
| X5 | Raman 633 nm 2960 | *Not specified.* | Raman | 100.9–4001 cm-1 | 4 | 2960 |
| X6 | Raman 1064 nm 2201 | *Not specified.* | Raman | 100–2300 cm-1 | 13 | 2201 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| molecule_label | metadata | categorical | *Not specified.* | n=49, missing=0, classes=19, top Amikacin (×5) |
| mode_label | metadata | categorical | *Not specified.* | n=49, missing=0, classes=5, top ATR-FTIR (×14) |
| laser_nm | metadata | numeric | nm | n=49, missing=14, range 488–1064, mean 758.8 ± 242.2 |
| reading | metadata | categorical | *Not specified.* | n=49, missing=0, classes=49, top ATR-FTIR:Amikacin (×1) |
| antibiotic_reference | target | categorical | *Not specified.* | n=49, missing=5, classes=14, top Amikacin (×5) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Use only workbook molecule headers matching the complete fourteen-name experimental ATR reference panel exactly. Preserve unmatched spelling and salt variants as metadata.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Raman and Infrared spectra of WHO essential antibiotics — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/n5wc25bg4f/files/073dc2c0-1d79-4058-a803-266b83fe018a/file_downloaded`
- Raman and Infrared spectra of WHO essential antibiotics — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-api/zip/n5wc25bg4f/download/1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Molecule spellings are native. Means do not establish powder-batch or replicate identities. Simulated spectra are excluded. Keep source codes and label-related fields out of predictors.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 1 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Aaron Mclean; Sophie Crouch; Magdalena Giergiel; Callum Gassner; Ava Rossetti; Ekaterina Izgorodina; Kamila Kochan (2026). Raman and Infrared spectra of WHO essential antibiotics. Version 1. https://doi.org/10.17632/n5wc25bg4f.1
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.saa.2026.128024](https://doi.org/10.1016/j.saa.2026.128024)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `d84f14d22dcd51788360fb1a1014c16038429c41cf9ad9318ec6d4e512a1a637`
- **Processing hash:** `7e01736efc3247c5b068a86c0c31e76543a1c3dbaa3f1e3e5a8e96494e167e5d` | **metadata hash:** `d9b6ed56f2e592fe2a44c989d0ff3a63173b3f93681c2305ebad2f0456f1a596`
