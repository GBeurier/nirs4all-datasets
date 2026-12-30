# Datasheet — Bosentan and copovidone ATR profiles

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Pharmaceutical & forensic
- **Description:** Four infrared profiles from the ball milling series.
- **Keywords:** Pharmaceutical & forensic, MIR
- **Contributor:** Anna Krupa; Dominik Strojewski; Dorota Majda; Agnieszka Wegrzyn

## Composition

- **Alignment:** sample level; 4 sample(s), 4 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | atr | Nicolet iS5 | MIR | 399.9–4000 cm-1 | 4 | 14935 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| label_hint | metadata | categorical | *Not specified.* | n=4, missing=0, classes=4, top BOS (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Four infrared profiles from the ball milling series.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset related to amorphous solid dispersions composed of a poorly soluble drug - bosentan & copovidone — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/t8z4nhv2j7/files/3912f0e7-eb25-4492-bead-ac6fa8e172d7/file_downloaded`
- Dataset related to amorphous solid dispersions composed of a poorly soluble drug - bosentan & copovidone — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/t8z4nhv2j7/files/dc786e78-d7df-4cd6-9a46-2ca5c13b408c/file_downloaded`
- Dataset related to amorphous solid dispersions composed of a poorly soluble drug - bosentan & copovidone — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/t8z4nhv2j7/files/ee0297a1-0285-4c59-9bf8-7df5c9ccaff2/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Header labels are misaligned. Column ordinals identify curves. Negative values preclude assuming ordinary transmittance.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 1 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Anna Krupa; Dominik Strojewski; Dorota Majda; Agnieszka Wegrzyn (2023). Dataset related to amorphous solid dispersions composed of a poorly soluble drug - bosentan & copovidone. Version 1. https://doi.org/10.17632/t8z4nhv2j7.1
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
- **Content hash:** `440179944401971ef9a8fbe6e096db7df1f1178c8ea7040e180e1d50ad4b1c6b`
- **Processing hash:** `f37cbf9703839ef62c08ae534bbf131663e1bb092af9559d9b8182223c561d0c` | **metadata hash:** `adbdd5962d15216df2f236ddf7d74d7c9c279b56dd305277562931ab3e5965f6`
