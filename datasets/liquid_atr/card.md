# Datasheet — Measured liquid mixture ATR

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Measured liquid mixture ATR. Measured source exports on separate native grids.
- **Keywords:** Chemistry, MIR
- **Contributor:** Melle, Yannah J.U.; Nguyen, Thanh; Lopez, Jeffery; Schwalbe-Koda, Daniel

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 29 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | atr_7467 | Nicolet iS50 | MIR | 400.2–4000 cm-1 | 6 | 7467 |
| X2 | atr_7467_2 | Nicolet iS50 | MIR | 400.2–4000 cm-1 | 3 | 7467 |
| X3 | atr_7467_3 | Nicolet iS50 | MIR | 400.2–4000 cm-1 | 3 | 7467 |
| X4 | atr_7053 | Nicolet iS50 | MIR | 600.2–4000 cm-1 | 17 | 7053 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| session | metadata | categorical | *Not specified.* | n=29, missing=0, classes=2, top 250814 (×17) |
| liquid_name | metadata | categorical | *Not specified.* | n=29, missing=0, classes=29, top C6F6 (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Measured liquid mixture ATR. Measured source exports on separate native grids.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Automatic Identification of Compounds in Molecular Mixtures from Liquid-Phase Infrared Spectra Dataset — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/19637299/files/experimental-ir.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Retain acquisition groups and the original signal convention. Experimental settings are not independent reference assays.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Melle, Yannah J.U.; Nguyen, Thanh; Lopez, Jeffery; Schwalbe-Koda, Daniel (2026). Automatic Identification of Compounds in Molecular Mixtures from Liquid-Phase Infrared Spectra Dataset. Version v1. https://doi.org/10.5281/zenodo.19637299
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1039/d6sc01583b](https://doi.org/10.1039/d6sc01583b)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `a64b0d7e7502a1d8908c5f1be9029c200c9d8511dc1bc3b27bb598bb3be34ff4`
- **Processing hash:** `261c5fdff9ac5fd3b6eb0989372ab0adfc9feb9912e0d5bc25b80e048facb1a1` | **metadata hash:** `6a2e79cabbad350cc0b6d96994ca39065220e53550d1f2b722c4fd50b46a4ef9`
