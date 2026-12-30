# Datasheet — SFTCI example hyperspectral apple tile

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** SFTCI example hyperspectral apple tile. Original measurement support and native keys.
- **Keywords:** Food & beverages, hyperspectral
- **Contributor:** Jurewicz, Maciej; Świderski, Bartosz; Lipińska, Paulina; Stachowiak, Sylwia

## Composition

- **Alignment:** sample level; 1 sample(s), 4096 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 4096–4096 (mean 4096).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Unassigned tile | *Not specified.* | hyperspectral | 400–1000 nm | 4096 | 120 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| tile | metadata | categorical | *Not specified.* | n=1, missing=0, classes=1, top square (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Sample Hyperspectral Apple Skin and Flesh Dataset (SFTCI study) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20719557/files/annotation.txt?download=1`
- Sample Hyperspectral Apple Skin and Flesh Dataset (SFTCI study) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20719557/files/meta.txt?download=1`
- Sample Hyperspectral Apple Skin and Flesh Dataset (SFTCI study) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20719557/files/pixel.json?download=1`
- Sample Hyperspectral Apple Skin and Flesh Dataset (SFTCI study) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20719557/files/rDelta.json?download=1`
- Sample Hyperspectral Apple Skin and Flesh Dataset (SFTCI study) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20719557/files/square.hdr?download=1`
- Sample Hyperspectral Apple Skin and Flesh Dataset (SFTCI study) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20719557/files/square.txt?download=1`
- Sample Hyperspectral Apple Skin and Flesh Dataset (SFTCI study) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20719557/files/square?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** A single illustrative tile. Pixels are not independent fruits. The study is restricted beyond this public example.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 0 fields, Y: 0 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Jurewicz, Maciej; Świderski, Bartosz; Lipińska, Paulina; Stachowiak, Sylwia (2026). Sample Hyperspectral Apple Skin and Flesh Dataset (SFTCI study). Version 1.0. https://doi.org/10.5281/zenodo.20719557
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
- **Content hash:** `ae9b98de2dda22c0548ce926aede8b471d0b17bccaa90cfa37ca17b8a0028d5d`
- **Processing hash:** `08fb4a151d9846b8b2638433fec1fbb471d0e353bcac9169cfddf3dc8cb2adc6` | **metadata hash:** `69c78d1ff5c9a54dafbd8cb997599e4fdf346d9174aceb6f72928cbe7bcda784`
