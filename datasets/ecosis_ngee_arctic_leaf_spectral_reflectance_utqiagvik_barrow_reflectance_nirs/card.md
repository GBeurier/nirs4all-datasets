# Datasheet — NGEE Arctic Utqiagvik 2013 — leaf reflectance

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** ecosis
- **Description:** EcoSIS NGEE Arctic Leaf Spectral Reflectance Utqiagvik (Barrow) Alaska 2013 (reflectance). v2.0 standardized NIRS package: 1 spectral source(s), 31 declared target(s). Auto-generated from dataset_card.json (verify before publication).
- **Keywords:** nir, v2, ecosis
- **Contributor:** NGEE Arctic Leaf Spectral Reflectance Utqiagvik (Barrow) Alaska 2013

## Composition

- **Alignment:** sample level; 69 sample(s), 69 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Leaf_Spectra_Barrow_2013_20180824_ecosis.csv | Analytical Spectral Devices FieldSpec 3 | NIR | 350–2500 nm | 69 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Cmass_g_g | target | numeric | *Not specified.* | n=69, missing=0, range 42.2–51.3, mean 46.64 ± 2.23 |
| Nmass_g_g | target | numeric | *Not specified.* | n=69, missing=0, range 0.9–3.9, mean 2.565 ± 0.7008 |
| LMA_g_m2 | target | numeric | *Not specified.* | n=69, missing=0, range 41.25–184.5, mean 68.35 ± 19.91 |
| C_area_g_m2 | target | numeric | *Not specified.* | n=69, missing=0, range 19.24–93.84, mean 31.96 ± 10.2 |
| N_area_g_m2 | target | numeric | *Not specified.* | n=69, missing=0, range 0.66–2.98, mean 1.702 ± 0.4952 |
| CN_ratio | target | numeric | *Not specified.* | n=69, missing=0, range 11.56–54.68, mean 20.09 ± 7.859 |
| Total_Leaf_Area | target | numeric | *Not specified.* | n=69, missing=0, range 0.000525–0.001372, mean 0.000854 ± 0.0001543 |
| A652 | target | numeric | *Not specified.* | n=69, missing=0, range 0.126–0.393, mean 0.25 ± 0.06964 |
| A665 | target | numeric | *Not specified.* | n=69, missing=0, range 0.223–0.686, mean 0.4413 ± 0.1215 |
| A750 | target | numeric | *Not specified.* | n=69, missing=0, range -0.01–0.007, mean 0.0009565 ± 0.003603 |
| A652bc | target | numeric | *Not specified.* | n=69, missing=0, range 0.128–0.39, mean 0.2491 ± 0.06819 |
| A665bc | target | numeric | *Not specified.* | n=69, missing=0, range 0.225–0.683, mean 0.4404 ± 0.1201 |
| Chl_a_L | target | numeric | *Not specified.* | n=69, missing=0, range 2.59–7.85, mean 5.082 ± 1.385 |
| Chl_b_L | target | numeric | *Not specified.* | n=69, missing=0, range 0.78–2.91, mean 1.761 ± 0.5177 |
| Chl_a_area_L | target | numeric | *Not specified.* | n=69, missing=0, range 192–467, mean 296.4 ± 58.74 |
| Chl_b_area_L | target | numeric | *Not specified.* | n=69, missing=0, range 64–159, mean 102.7 ± 23.42 |
| Chl_ab_area_L | target | numeric | *Not specified.* | n=69, missing=0, range 262–626, mean 399.1 ± 79.98 |
| Chl_a_b_ratio_L | target | numeric | *Not specified.* | n=69, missing=0, range 2.28–3.7, mean 2.92 ± 0.3372 |
| Chl_a_P | target | numeric | *Not specified.* | n=69, missing=0, range 2.57–7.8, mean 5.046 ± 1.376 |
| Chl_b_P | target | numeric | *Not specified.* | n=69, missing=0, range 0.74–2.71, mean 1.656 ± 0.4833 |
| Chl_a_area_P | target | numeric | *Not specified.* | n=69, missing=0, range 191–463, mean 294.3 ± 58.25 |
| Chl_b_area_P | target | numeric | *Not specified.* | n=69, missing=0, range 61–150, mean 96.54 ± 21.76 |
| Chl_ab_area_P | target | numeric | *Not specified.* | n=69, missing=0, range 256–613, mean 390.9 ± 78.17 |
| Chl_a_b_ratio_P | target | numeric | *Not specified.* | n=69, missing=0, range 2.43–3.86, mean 3.082 ± 0.3399 |
| Chl_a_mol_P | target | numeric | *Not specified.* | n=69, missing=0, range 2.88–8.72, mean 5.645 ± 1.539 |
| Chl_b_mol_P | target | numeric | *Not specified.* | n=69, missing=0, range 0.82–2.99, mean 1.826 ± 0.5334 |
| Chl_a_mol_area_P | target | numeric | *Not specified.* | n=69, missing=0, range 214–518, mean 329.3 ± 65.18 |
| Chl_b_mol_area_P | target | numeric | *Not specified.* | n=69, missing=0, range 67–165, mean 106.5 ± 24 |
| Chl_ab_mol_area_P | target | numeric | *Not specified.* | n=69, missing=0, range 286–683, mean 435.7 ± 87.11 |
| Chl_a_b_ratio_mol_P | target | numeric | *Not specified.* | n=69, missing=0, range 2.47–3.92, mean 3.129 ± 0.3441 |
| USDA_Species | target | categorical | *Not specified.* | n=69, missing=0, classes=9, top SAPU15 (×10) |
| ecosis_resource_id | metadata | categorical | *Not specified.* | n=69, missing=0, classes=1, top 6ef5b4b1-4d6a-4770-9b3d-8390f49d44e0 (×69) |
| site | metadata | categorical | *Not specified.* | n=69, missing=69, classes=0, — |
| location | metadata | categorical | *Not specified.* | n=69, missing=0, classes=1, top Utqiagvik, Alaska (×69) |
| country | metadata | categorical | *Not specified.* | n=69, missing=69, classes=0, — |
| latitude | metadata | categorical | *Not specified.* | n=69, missing=69, classes=0, — |
| longitude | metadata | categorical | *Not specified.* | n=69, missing=69, classes=0, — |
| coordinate_precision_notes | metadata | categorical | *Not specified.* | n=69, missing=0, classes=1, top source-provided coordinates when available (×69) |
| year | metadata | numeric | *Not specified.* | n=69, missing=0, range 2018–2018, mean 2018 ± 0 |
| date | metadata | categorical | *Not specified.* | n=69, missing=69, classes=0, — |
| species | metadata | categorical | *Not specified.* | n=69, missing=69, classes=0, — |
| genus | metadata | categorical | *Not specified.* | n=69, missing=69, classes=0, — |
| family | metadata | categorical | *Not specified.* | n=69, missing=69, classes=0, — |
| plant_part | metadata | categorical | *Not specified.* | n=69, missing=0, classes=1, top Leaf (×69) |
| canopy_or_leaf | metadata | categorical | *Not specified.* | n=69, missing=0, classes=1, top leaf (×69) |
| instrument | metadata | categorical | *Not specified.* | n=69, missing=0, classes=1, top Analytical Spectral Devices FieldSpec 3 (×69) |
| acquisition_mode | metadata | categorical | *Not specified.* | n=69, missing=0, classes=1, top Contact (×69) |
| signal_type | metadata | categorical | *Not specified.* | n=69, missing=0, classes=1, top reflectance (×69) |
| axis_unit | metadata | categorical | *Not specified.* | n=69, missing=0, classes=1, top nm (×69) |
| axis_min | metadata | numeric | *Not specified.* | n=69, missing=0, range 350–350, mean 350 ± 0 |
| axis_max | metadata | numeric | *Not specified.* | n=69, missing=0, range 2500–2500, mean 2500 ± 0 |
| n_points_original | metadata | numeric | *Not specified.* | n=69, missing=0, range 2151–2151, mean 2151 ± 0 |
| publication_doi | metadata | categorical | *Not specified.* | n=69, missing=0, classes=1, top 10.5440/1336812 \| 10.5440/1429875 \| 10.5440/1441203 (×69) |
| citation | metadata | categorical | *Not specified.* | n=69, missing=0, classes=1, top Shawn Serbin Alistair Rogers Jennifer Liebig. 2018. NGEE Arctic Leaf Spectral Reflectance Utqiagvik (Barrow) Alaska 2013. Data set. Available on-line [http://ecosis.org] from the Ecological Spectral Information System (EcoSIS). 10.5440/1441203 (×69) |
| license | metadata | categorical | *Not specified.* | n=69, missing=0, classes=1, top not specified (×69) |
| rights_status | metadata | categorical | *Not specified.* | n=69, missing=0, classes=1, top manual_review_needed (×69) |
| usage_scope | metadata | categorical | *Not specified.* | n=69, missing=0, classes=1, top private_use_only (×69) |
| notes | metadata | categorical | *Not specified.* | n=69, missing=0, classes=1, top EcoSIS package ngee-arctic-leaf-spectral-reflectance-utqiagvik--barrow--alaska-2013, no interpolation applied by project. (×69) |
| source_Sample_ID | metadata | categorical | *Not specified.* | n=69, missing=0, classes=69, top 1236 (×1) |
| source_A470 | metadata | numeric | *Not specified.* | n=69, missing=0, range -9999–-9999, mean -9999 ± 0 |
| source_A470bc | metadata | numeric | *Not specified.* | n=69, missing=0, range -9999–-9999, mean -9999 ± 0 |
| source_Carot_tot_L | metadata | numeric | *Not specified.* | n=69, missing=0, range -9999–-9999, mean -9999 ± 0 |
| source_Carot_tot_area_L | metadata | numeric | *Not specified.* | n=69, missing=0, range -9999–-9999, mean -9999 ± 0 |
| source_Sample_Date | metadata | categorical | *Not specified.* | n=69, missing=0, classes=1, top 20130725 (×69) |
| source_Instrument_Manufacturer | metadata | categorical | *Not specified.* | n=69, missing=0, classes=1, top Analytical Spectral Devices (×69) |
| source_Instrument_Model | metadata | categorical | *Not specified.* | n=69, missing=0, classes=1, top ASD_FieldSpec_3 (×69) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- *Not specified.* — kind `url`, access `open`, license *Not specified.*: `https://data.ecosis.org/dataset/ngee-arctic-leaf-spectral-reflectance-utqiagvik--barrow--alaska-2013`
- standardization script (maintainer-only) — kind `script`, access `manual`, license *Not specified.*: `source_to_standard.py`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Curation identity contract: Sample identifier declared in M
- **Curated views:** M: 0 fields, Y: 31 fields, measurements: 0 fields, passport: 38 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Research and benchmarking; private use only.
- **Access policy:** Manual download / private-use-only per source.

### Related publications

- NGEE Arctic Leaf Spectral Reflectance, Barrow, Alaska 2013 — [10.5440/1441203](https://doi.org/10.5440/1441203)
- Leaf Chlorophyll and Total Carotenoid Content, Barrow, Alaska, 2013-2015 — [10.5440/1429875](https://doi.org/10.5440/1429875)
- Leaf Mass Area, Leaf Carbon and Nitrogen Content, Barrow, Alaska, 2012-2016 — [10.5440/1336812](https://doi.org/10.5440/1336812)

## Distribution

- **License:** LicenseRef-not-cleared
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** EcoSIS license is missing or unclear; private/internal conversion only by v0.5 policy.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.2.0 | **schema/protocol:** 2.0
- **Content hash:** `501c2d691e9c33715fbd337b2db95fa223a7a7305e8019dba24baac9e42eaece`
- **Processing hash:** `2e32d49730cd5a02bc441b6fe116c724ca13371168e114df9aa134d48c036e68` | **metadata hash:** `0e295bd351093d1596fd71683b2ba568bbd186236c69986bbe0b931db523360c`
