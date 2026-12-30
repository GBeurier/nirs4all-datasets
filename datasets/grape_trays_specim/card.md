# Datasheet — Grape tray spectra and must sugar

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Specim IQ image means for 274 trays. One mean per tray of 100 berries and a destructive must measurement by HI-96816 refractometry in g/L.
- **Keywords:** Food & beverages, hyperspectral
- **Contributor:** Maxime Ryckewaert; Carole Feilhes

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 274 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Tray means | Specim IQ | hyperspectral | 397.3–1004 nm | 274 | 204 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| tray_index | metadata | categorical | *Not specified.* | n=274, missing=0, classes=274, top 1 (×1) |
| cultivar | metadata | categorical | *Not specified.* | n=274, missing=0, classes=3, top SYRAH (×126) |
| sugar | target | numeric | g/L | n=274, missing=0, range 101–282.7, mean 189.1 ± 35.5 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Specim IQ image means for 274 trays. One mean per tray of 100 berries and a destructive must measurement by HI-96816 refractometry in g/L.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Spectral dataset of grape berries from hyperspectral imaging for maturity monitoring — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/gjwx64sgkp/files/3fccaa71-f173-43f2-98b9-6d6694710b4d/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The export index identifies a tray mean within this edition. Individual berries and pixels are unavailable.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 1 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Maxime Ryckewaert; Carole Feilhes (2022). Spectral dataset of grape berries from hyperspectral imaging for maturity monitoring. Version 2. https://doi.org/10.17632/gjwx64sgkp.2
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.chemolab.2021.104485](https://doi.org/10.1016/j.chemolab.2021.104485)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `b9693de1fe3d1f6eb4d0b91940d8c81aa04a83b252113a4981a083112b7d22c2`
- **Processing hash:** `4d482e9e8f12927740ca6a8f6c5325ef7d23f1789b6cfbeb292ec7c68c698004` | **metadata hash:** `61038a96aed1aee8d6c39753bcbfabacb72c89631e0fc967449d01f53c231b3d`
