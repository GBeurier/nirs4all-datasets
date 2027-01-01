# Datasheet — Floating and emergent macrophytes — leaf reflectance

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** ecosis
- **Description:** EcoSIS Leaf reflectance and tratis of floating and emergent macrophytes (reflectance). v2.0 standardized NIRS package: 1 spectral source(s), 13 declared target(s). Auto-generated from dataset_card.json (verify before publication).
- **Keywords:** nir, v2, ecosis
- **Contributor:** Leaf reflectance and tratis of floating and emergent macrophytes

## Composition

- **Alignment:** sample level; 325 sample(s), 325 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | leaf_spectra.csv | Spectral Evolution SR-3500 | NIR | 345–2503 nm | 325 | 1024 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| alpha | target | numeric | *Not specified.* | n=325, missing=1, range 0.086–0.298, mean 0.2213 ± 0.03589 |
| ETRmax | target | numeric | *Not specified.* | n=325, missing=1, range 23.9–957.6, mean 157.2 ± 116.2 |
| Ik | target | numeric | *Not specified.* | n=325, missing=1, range 287.2–3939, mean 729.2 ± 502.9 |
| Fv_Fm | target | numeric | *Not specified.* | n=325, missing=1, range 0.423–0.844, mean 0.7326 ± 0.05972 |
| qN | target | numeric | *Not specified.* | n=325, missing=1, range 0–0.948, mean 0.537 ± 0.1521 |
| qP | target | numeric | *Not specified.* | n=325, missing=1, range 0.133–1, mean 0.6259 ± 0.1533 |
| CaS | target | numeric | *Not specified.* | n=325, missing=175, range 16–61.35, mean 38.01 ± 10.25 |
| CbS | target | numeric | *Not specified.* | n=325, missing=175, range 3.474–14.46, mean 8.804 ± 2.388 |
| CxcS | target | numeric | *Not specified.* | n=325, missing=175, range 6.231–25.33, mean 13.31 ± 3.776 |
| Ca_Cb | target | numeric | *Not specified.* | n=325, missing=174, range 3.359–5.55, mean 4.342 ± 0.4404 |
| Cab_Cxc | target | numeric | *Not specified.* | n=325, missing=174, range 1.908–4.991, mean 3.6 ± 0.6846 |
| DMC | target | numeric | *Not specified.* | n=325, missing=172, range 0.1648–0.38, mean 0.2444 ± 0.04787 |
| LMA | target | numeric | *Not specified.* | n=325, missing=173, range 36.38–191, mean 101.4 ± 36.95 |
| ecosis_resource_id | metadata | categorical | *Not specified.* | n=325, missing=0, classes=1, top 7859ba6d-ec43-41e9-999d-e67fbf4248f6 (×325) |
| site | metadata | categorical | *Not specified.* | n=325, missing=325, classes=0, — |
| location | metadata | categorical | *Not specified.* | n=325, missing=0, classes=1, top Lake Hidvegi (Kis-Balaton), Mantua lakes system, Lake Varese (×325) |
| country | metadata | categorical | *Not specified.* | n=325, missing=325, classes=0, — |
| latitude | metadata | categorical | *Not specified.* | n=325, missing=325, classes=0, — |
| longitude | metadata | categorical | *Not specified.* | n=325, missing=325, classes=0, — |
| coordinate_precision_notes | metadata | categorical | *Not specified.* | n=325, missing=0, classes=1, top source-provided coordinates when available (×325) |
| year | metadata | numeric | *Not specified.* | n=325, missing=0, range 2016–2018, mean 2017 ± 0.7081 |
| date | metadata | categorical | *Not specified.* | n=325, missing=325, classes=0, — |
| species | metadata | categorical | *Not specified.* | n=325, missing=325, classes=0, — |
| genus | metadata | categorical | *Not specified.* | n=325, missing=325, classes=0, — |
| family | metadata | categorical | *Not specified.* | n=325, missing=325, classes=0, — |
| plant_part | metadata | categorical | *Not specified.* | n=325, missing=0, classes=1, top Leaf (×325) |
| canopy_or_leaf | metadata | categorical | *Not specified.* | n=325, missing=0, classes=1, top leaf (×325) |
| instrument | metadata | categorical | *Not specified.* | n=325, missing=0, classes=1, top Spectral Evolution SR-3500 (×325) |
| acquisition_mode | metadata | categorical | *Not specified.* | n=325, missing=0, classes=1, top Contact (×325) |
| signal_type | metadata | categorical | *Not specified.* | n=325, missing=0, classes=1, top reflectance (×325) |
| axis_unit | metadata | categorical | *Not specified.* | n=325, missing=0, classes=1, top nm (×325) |
| axis_min | metadata | numeric | *Not specified.* | n=325, missing=0, range 345–345, mean 345 ± 0 |
| axis_max | metadata | numeric | *Not specified.* | n=325, missing=0, range 2503–2503, mean 2503 ± 0 |
| n_points_original | metadata | numeric | *Not specified.* | n=325, missing=0, range 1024–1024, mean 1024 ± 0 |
| publication_doi | metadata | categorical | *Not specified.* | n=325, missing=0, classes=1, top 10.1186/s13007-021-00816-4 \| 10.21232/uq4HsfSY \| 10.21232/uq4hsfsy (×325) |
| citation | metadata | categorical | *Not specified.* | n=325, missing=0, classes=1, top Villa P., Bolpagni R., Pinardi M. and Tóth V. R.. Leaf reflectance and tratis of floating and emergent macrophytes. Data set. Available on-line [http://ecosis.org] from the Ecological Spectral Information System (EcoSIS). 10.21232/uq4HsfSY (×325) |
| license | metadata | categorical | *Not specified.* | n=325, missing=0, classes=1, top Creative Commons Non-Commercial (Any) (×325) |
| rights_status | metadata | categorical | *Not specified.* | n=325, missing=0, classes=1, top explicit_restricted (×325) |
| usage_scope | metadata | categorical | *Not specified.* | n=325, missing=0, classes=1, top private_use_only (×325) |
| notes | metadata | categorical | *Not specified.* | n=325, missing=0, classes=1, top EcoSIS package leaf-reflectance-and-tratis-of-floating-and-emergent-macrophytes, no interpolation applied by project. (×325) |
| source_ID | metadata | categorical | *Not specified.* | n=325, missing=0, classes=325, top 1 (×1) |
| source_code | metadata | categorical | *Not specified.* | n=325, missing=0, classes=231, top TNmA1 (×4) |
| source_USDAsymbol | metadata | categorical | *Not specified.* | n=325, missing=0, classes=6, top TRNA (×154) |
| source_year | metadata | numeric | *Not specified.* | n=325, missing=0, range 2016–2018, mean 2017 ± 0.7081 |
| source_Lake1 | metadata | categorical | *Not specified.* | n=325, missing=0, classes=3, top Mantova (×225) |
| source_code_aux | metadata | categorical | *Not specified.* | n=325, missing=0, classes=231, top TNmA1 (×4) |
| source_USDAsymbol_aux | metadata | categorical | *Not specified.* | n=325, missing=0, classes=6, top TRNA (×154) |
| source_year_aux | metadata | numeric | *Not specified.* | n=325, missing=0, range 2016–2018, mean 2017 ± 0.7081 |
| source_Lake1_aux | metadata | categorical | *Not specified.* | n=325, missing=0, classes=3, top Mantova (×225) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- *Not specified.* — kind `url`, access `open`, license *Not specified.*: `https://data.ecosis.org/dataset/leaf-reflectance-and-tratis-of-floating-and-emergent-macrophytes`
- standardization script (maintainer-only) — kind `script`, access `manual`, license *Not specified.*: `source_to_standard.py`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Curation identity contract: Sample identifier declared in M
- **Curated views:** M: 3 fields, Y: 13 fields, measurements: 0 fields, passport: 32 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Research and benchmarking; private use only.
- **Access policy:** Manual download / private-use-only per source.

### Related publications

- Leaf reflectance can surrogate foliar economics better than physiological traits across macrophyte species — [10.1186/s13007-021-00816-4](https://doi.org/10.1186/s13007-021-00816-4)
- Leaf reflectance and tratis of floating and emergent macrophytes — [10.21232/uq4HsfSY](https://doi.org/10.21232/uq4HsfSY)
- *Not specified.* — [10.21232/uq4hsfsy](https://doi.org/10.21232/uq4hsfsy)

## Distribution

- **License:** LicenseRef-not-cleared
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** EcoSIS license is restricted or non-commercial; public redistribution of derived X/Y/M is not cleared in this pass.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.2.0 | **schema/protocol:** 2.0
- **Content hash:** `4dc0f214bd4f0f214a01b19ebe4d5cb9eb8e691503a8820c517ad11a4bd60c19`
- **Processing hash:** `a8e1e8aa78d1e2148e3ffe2428347208e65e2401473a26265dc0c22a521f8a57` | **metadata hash:** `45b646558e834142fbbd8fca16db22e6f3f658827c3cc1a04f10ef16e6b6756d`
