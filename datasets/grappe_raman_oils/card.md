# Datasheet — Raman spectra of olive and sunflower oil mixtures

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Ocean Insight QEPro, 785 nm laser, Raman shift in reciprocal centimetres. Fractions are nominal preparation percentages. Exposure, power, date and scan codes are preserved.
- **Keywords:** Food & beverages, Raman
- **Contributor:** Pierre PICOUET

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 605 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Raman | Ocean Insight QEPro | Raman | 500.5–2499 cm-1 | 605 | 710 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| date | metadata | categorical | *Not specified.* | n=605, missing=0, classes=16, top 28/02/2023 (×65) |
| obs_day | metadata | categorical | *Not specified.* | n=605, missing=0, classes=65, top 10 (×16) |
| replicate | metadata | categorical | *Not specified.* | n=605, missing=0, classes=5, top S1 (×123) |
| evoo_raw | metadata | categorical | *Not specified.* | n=605, missing=0, classes=26, top 100% (×90) |
| sunflower_raw | metadata | categorical | *Not specified.* | n=605, missing=0, classes=26, top 0% (×90) |
| integration_ms | metadata | categorical | *Not specified.* | n=605, missing=0, classes=1, top 1000 (×605) |
| scans | metadata | categorical | *Not specified.* | n=605, missing=0, classes=1, top 10 (×605) |
| power_mw | metadata | categorical | *Not specified.* | n=605, missing=0, classes=1, top 400 (×605) |
| series_type | metadata | categorical | *Not specified.* | n=605, missing=0, classes=3, top CALIBRATION (×350) |
| evoo | target | numeric | % | n=605, missing=0, range 0–100, mean 50.46 ± 34.15 |
| mixture_group | metadata | categorical | *Not specified.* | n=605, missing=30, classes=115, top 01/02/2023:1 (×5) |
| reading | metadata | categorical | *Not specified.* | n=605, missing=0, classes=605, top 01/02/2023:1 (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Ocean Insight QEPro, 785 nm laser, Raman shift in reciprocal centimetres. Fractions are nominal preparation percentages. Exposure, power, date and scan codes are preserved.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Spectres Raman de mélanges d'Huiles d'Olive et de Tournesol / Raman Spectra of Olive and Sunflower oil mixtures — kind `url`, access `open`, license etalab-2.0: `https://static.data.gouv.fr/resources/spectres-raman-de-melanges-dhuiles-dolive-et-de-tournesol-raman-spectra-of-olive-and-sunflower-oil-mixtures/20230428-094746/raman-oils-raw.csv`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Groups reconstructed only for consistent days with complete five-read series. Thirty readings remain unassigned. Signal is native Raman intensity.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 8 fields, Y: 1 fields, passport: 3 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Pierre PICOUET, GRAPPE (École Supérieure des Agricultures, INRAE), data.gouv.fr. Updated 2023-04-28. https://www.data.gouv.fr/datasets/spectres-raman-de-melanges-dhuiles-dolive-et-de-tournesol-raman-spectra-of-olive-and-sunflower-oil-mixtures
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *No related publication.*

## Distribution

- **License:** etalab-2.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under etalab-2.0. https://raw.githubusercontent.com/etalab/Licence-Ouverte/master/LO.md
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `82ed735c742017cbdac8fca218f33e0ac6d6909da111c23056bbe53b07bfda09`
- **Processing hash:** `d505cbf8eda1eba9810eef46dfa47bd6ab73d7b94f3507502c636f568b88f3fe` | **metadata hash:** `aded6e1f9394cb66a134bbc888ffa3284ad3dc28ecef1e743ef50d5312c8cc06`
