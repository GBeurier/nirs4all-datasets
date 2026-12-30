# Datasheet — Paprika across three campaigns on Specim FX10 and FX17

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Paprika across three campaigns on Specim FX10 and FX17. Original measurement support and native keys.
- **Keywords:** Food & beverages, hyperspectral
- **Contributor:** Alonso Sánchez, Jesús

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 182 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | FX10 | FX10 | hyperspectral | 397.7–1004 nm | 91 | 224 |
| X2 | FX17 | FX17 | hyperspectral | 937.3–1718 nm | 91 | 112 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| year | metadata | categorical | *Not specified.* | n=92, missing=0, classes=3, top 2023 (×45) |
| native_sample | metadata | categorical | *Not specified.* | n=92, missing=0, classes=48, top 1 (×3) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Unified Paprika Spectra (VIS–NIR & NIR–SWIR), 2023–2025 — FX10 & FX17 — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17522066/files/paprika_spectra_unified_2023-2025_zenodo_package.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Provider-harmonized grids, not the original annual calibrations. In 2023 two sample codes occur on only one camera.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Alonso Sánchez, Jesús (2025). Unified Paprika Spectra (VIS–NIR & NIR–SWIR), 2023–2025 — FX10 & FX17. Version v1. https://doi.org/10.5281/zenodo.17522066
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
- **Content hash:** `ab4381f3f2fbdd47c3a92a4fca7ec0ee5afd3f898f82292ecf6ec36d4a998dbe`
- **Processing hash:** `da4ec8e5d6b8f4bd5e2795bd9531232654fe22b1a903e20ed101d99ea23f77c4` | **metadata hash:** `588bb98deaef622023d9ef9007e60f7d3dd047c118de5ccabb69c5f9c960ac35`
