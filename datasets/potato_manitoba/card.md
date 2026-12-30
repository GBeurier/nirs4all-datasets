# Datasheet — Manitoba Russet Burbank potato plots

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Agriculture
- **Description:** Plot averages for canopy, fresh leaf and dried powder with petiole nitrate nitrogen.
- **Keywords:** Agriculture, VSWIR
- **Contributor:** Ehsan Chatraei; Nasem Badreldin

## Composition

- **Alignment:** sample level; 60 sample(s), 180 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | field_canopy | FieldSpec Pro | VSWIR | 350–2500 nm | 60 | 2151 |
| X2 | lab_fresh_leaf | FieldSpec Pro | VSWIR | 350–2500 nm | 60 | 2151 |
| X3 | lab_powder | FieldSpec Pro | VSWIR | 350–2500 nm | 60 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| plot_id | metadata | categorical | *Not specified.* | n=180, missing=0, classes=60, top 2024-N1 (×3) |
| plot_num | metadata | numeric | *Not specified.* | n=180, missing=0, range 1–60, mean 30.5 ± 17.37 |
| year | metadata | numeric | *Not specified.* | n=180, missing=0, range 2024–2024, mean 2024 ± 0 |
| crop | metadata | categorical | *Not specified.* | n=180, missing=0, classes=1, top Potato (×180) |
| cultivar | metadata | categorical | *Not specified.* | n=180, missing=0, classes=1, top Russet Burbank (×180) |
| location_name | metadata | categorical | *Not specified.* | n=180, missing=0, classes=1, top Carberry, Manitoba, Canada (×180) |
| growth_stage | metadata | categorical | *Not specified.* | n=180, missing=0, classes=1, top Row closure (×180) |
| treatment_id | metadata | categorical | *Not specified.* | n=180, missing=0, classes=15, top T7 (×12) |
| block | metadata | numeric | *Not specified.* | n=180, missing=0, range 1–4, mean 2.5 ± 1.121 |
| instrument | metadata | categorical | *Not specified.* | n=180, missing=0, classes=1, top ASD FieldSpec Pro (×180) |
| software | metadata | categorical | *Not specified.* | n=180, missing=0, classes=1, top RS3 and ViewSpec Pro v6.2 (×180) |
| wavelength_min_nm | metadata | numeric | *Not specified.* | n=180, missing=0, range 350–350, mean 350 ± 0 |
| wavelength_max_nm | metadata | numeric | *Not specified.* | n=180, missing=0, range 2500–2500, mean 2500 ± 0 |
| spectral_interval_nm | metadata | numeric | *Not specified.* | n=180, missing=0, range 1–1, mean 1 ± 0 |
| fertilizer_source | metadata | categorical | *Not specified.* | n=180, missing=0, classes=7, top Urea + AS (×48) |
| N_rate_kg_ha | metadata | numeric | *Not specified.* | n=180, missing=0, range 0–235, mean 163.3 ± 61.94 |
| treatment_notes | metadata | categorical | *Not specified.* | n=180, missing=132, classes=4, top Full amount pre-planting. (×12) |
| PNN_percent | target | numeric | % | n=180, missing=0, range 0.0797–2.791, mean 1.407 ± 0.6872 |
| original_plot_id | metadata | categorical | *Not specified.* | n=180, missing=0, classes=60, top 2024-1 (×3) |
| pnn_source_file | metadata | categorical | *Not specified.* | n=180, missing=0, classes=1, top PetioleN_2024only.csv (×180) |
| sample_type | metadata | categorical | *Not specified.* | n=180, missing=0, classes=3, top field_canopy (×60) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Plot averages for canopy, fresh leaf and dried powder with petiole nitrate nitrogen.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Plot-level VNIR–SWIR hyperspectral reflectance dataset for potato under nitrogen fertilization and field-to-laboratory measurement conditions — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/vtw96y8k47/files/080e9bee-0dce-403c-88da-8c961f14609f/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The three reflectance means per plot share one nitrate assay. Preserve the source blocks.
- **Curated views:** M: 8 fields, Y: 1 fields, passport: 13 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Ehsan Chatraei; Nasem Badreldin (2026). Plot-level VNIR–SWIR hyperspectral reflectance dataset for potato under nitrogen fertilization and field-to-laboratory measurement conditions. Version 2. https://doi.org/10.17632/vtw96y8k47.2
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
- **Content hash:** `c0c90bea0e235cd9ae595e5fe0795d2bb282760ad9f0b3b966db672bc9a1f46b`
- **Processing hash:** `4c8625faa192ce710f8cff6aa60fc7864bd8e22685d2d15d0ada15d7f0080c7a` | **metadata hash:** `fb6b302b663728df5c0c11315c1bff5b415e30d4877163daad4cfca82528cc24`
