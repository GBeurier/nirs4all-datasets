# Datasheet — Cinnamon powder with shell or wood adulterants

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** ATR spectra of cinnamon with graded additions of peanut shell powder, walnut shell powder or wood dust.
- **Keywords:** Food & beverages, MIR
- **Contributor:** Guru Prasad M S; Vikash Kumar; Naveen Kumar H N

## Composition

- **Alignment:** sample level; 1950 sample(s), 1950 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | atr | *Not specified.* | MIR | 399.5–3998 cm-1 | 1950 | 2523 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| series | metadata | categorical | *Not specified.* | n=1950, missing=0, classes=3, top CD (×650) |
| adulterant | target | categorical | *Not specified.* | n=1950, missing=0, classes=4, top wood_dust (×600) |
| fraction_pct | target | numeric | wt.% | n=1950, missing=0, range 0–24, mean 9.538 ± 7.634 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** ATR spectra of cinnamon with graded additions of peanut shell powder, walnut shell powder or wood dust.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Multimodal Dataset for Cinnamon Powder Adulteration Detection Using Colorimetry, FTIR Spectroscopy, and RGB Images — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-api/zip/rtbsf2r53x/download/1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** All pure controls share one class. Series codes describe preparation context. No independent assay of mass fraction.
- **Curated views:** M: 2 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Guru Prasad M S; Vikash Kumar; Naveen Kumar H N (2026). Multimodal Dataset for Cinnamon Powder Adulteration Detection Using Colorimetry, FTIR Spectroscopy, and RGB Images. Version 1. https://doi.org/10.17632/rtbsf2r53x.1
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
- **Content hash:** `79daaa425849181a9e9aa010af7d655c39901f783f1e38b230d7517878ece21e`
- **Processing hash:** `427efadd8e2c0b940a6a8b6af37cfa123de30fe4ec3dc2537d3c080898017699` | **metadata hash:** `7d460f2ed3f07e30cc4905ffaeb1fe3eb44600aad8f2a77228663f3525de2a7a`
