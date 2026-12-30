# Datasheet — Chocolate bars and milk labels

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Three native NIR signals per measurement with the original milk indicator and cocoa codes.
- **Keywords:** Food & beverages, NIR
- **Contributor:** Brais Galdo

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 1515 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Intensity | DLPNIRNANOEVM rev. G | NIR | 901.3–1701 nm | 505 | 228 |
| X2 | Absorbance | DLPNIRNANOEVM rev. G | NIR | 901.3–1701 nm | 505 | 228 |
| X3 | Reflectance | DLPNIRNANOEVM rev. G | NIR | 901.3–1701 nm | 505 | 228 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| hour | metadata | categorical | *Not specified.* | n=505, missing=0, classes=505, top Thu May 06 17:23:44 GMT+02:00 2021 (×1) |
| Leche | target | categorical | *Not specified.* | n=505, missing=0, classes=2, top 0 (×294) |
| Cacao | metadata | categorical | *Not specified.* | n=505, missing=0, classes=4, top 0 (×211) |
| product_key | metadata | categorical | *Not specified.* | n=505, missing=0, classes=33, top Nestlé negro sin azucar (×35) |
| repetition | metadata | categorical | *Not specified.* | n=505, missing=0, classes=37, top 1 (×33) |
| protocol_temperature | metadata | numeric | °C | n=505, missing=0, range 8–8, mean 8 ± 0 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Binary milk indicator Leche from the declared output and per-measurement labels. Each product name stem has one code. No reference assay is specified.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Chocolate NIR — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/xr4cct5fc7/files/64cd2c08-1b24-41d7-b1a5-51bf6f412134/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The 505 measurements have 33 distinct name stems, exceeding the 29 bars reported. No physical bar ID is inferred. Cacao is a code, not a measured percentage. Reflectance includes nonpositive values.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 4 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Brais Galdo (2021). Chocolate NIR. Version 2. https://doi.org/10.17632/xr4cct5fc7.2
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
- **Content hash:** `ef95cae7dcd1733d48a1af519a938390cdb59d83f69c43f405ab893c4030bcfb`
- **Processing hash:** `3a70d950738864e5e6e887036b282e68a2f57c9d20ff6c71017e0d9f6acf6998` | **metadata hash:** `614870655711127f2365c2999455871400f5954fe15964098204dbd46b2b216c`
