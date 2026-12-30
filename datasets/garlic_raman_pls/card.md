# Datasheet — Garlic clove Raman spectra by exposure duration

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** One Raman profile per peeled garlic clove. Five biological replicates in each of five radiofrequency exposure groups. Hour is a controlled treatment duration.
- **Keywords:** Food & beverages, Raman
- **Contributor:** Muhammad Zamir Mohyedin

## Composition

- **Alignment:** sample level; 25 sample(s), 25 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Garlic Raman spectra | WITec Alpha 300R | Raman | 501.3–2001 cm-1 | 25 | 359 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| clove_code | metadata | categorical | *Not specified.* | n=25, missing=0, classes=25, top C.GAR_1 (×1) |
| Hour | metadata | numeric | h | n=25, missing=0, range 0–8, mean 4 ± 2.887 |
| rf_exposure_duration | target | numeric | h | n=25, missing=0, range 0–8, mean 4 ± 2.887 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Nominal 3.5 GHz radiofrequency exposure duration from Hour in the Raman DAT, checked against clove codes.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Garlic Raman Spectra (Raw Data) for PLS Analysis — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/9h76kntxr5/files/98ffc46d-cccd-4af5-9954-5885c706f6f5/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The 359 Raman shifts form a nonuniform grid. The signal is consistent with the reported normalization near 1460 cm-1. The repository calls it raw. No independent assay accompanies the clove spectra. Keep source codes and label-related fields out of predictors.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 1 fields, Y: 0 fields, passport: 3 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Muhammad Zamir Mohyedin (2025). Garlic Raman Spectra (Raw Data) for PLS Analysis. Version 1. https://doi.org/10.17632/9h76kntxr5.1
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
- **Content hash:** `5acd7119777811783b22206116bb9a1eaf38f56c9154a301cdb4cfb60fa3417d`
- **Processing hash:** `0c6fecc1139f4a26cdcac7a94d4ec6d1bf1b6d252069ea224ee062de3e5bf52a` | **metadata hash:** `c40f105626845e4d3c215e979837cbefb32afa50df1cf055d481c8d9f259bdba`
