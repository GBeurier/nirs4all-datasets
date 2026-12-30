# Datasheet — Water ice and lunar highlands simulant

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Geology & planetary materials
- **Description:** Laboratory mixtures and pure water ice with abundance, size, shape and viewing conditions.
- **Keywords:** Geology & planetary materials, VSWIR
- **Contributor:** de Castro, Nina

## Composition

- **Alignment:** sample level; 25 sample(s), 785 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 2–51 (mean 20.13).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | condensation | *Not specified.* | VSWIR | 350–2500 nm | 12 | 2151 |
| X2 | abundance | *Not specified.* | VSWIR | 350–2500 nm | 101 | 2151 |
| X3 | shape | *Not specified.* | VSWIR | 1–2151 index | 188 | 2151 |
| X4 | mixture_angles | *Not specified.* | VSWIR | 1–2151 index | 214 | 2151 |
| X5 | ice_angles | *Not specified.* | VSWIR | 1–2151 index | 270 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| file_label | metadata | categorical | *Not specified.* | n=785, missing=0, classes=753, top 23_10_4_63_vRM_3wt_n_60_00004.asd (×2) |
| sheet | metadata | categorical | *Not specified.* | n=785, missing=0, classes=19, top angular_(>53µm) (×132) |
| source_column | metadata | numeric | *Not specified.* | n=785, missing=0, range 2–144, mean 34.04 ± 28.77 |
| time_s | target | numeric | s | n=785, missing=773, range 0–20, mean 5.938 ± 6.225 |
| ice_percent | target | numeric | % | n=785, missing=470, range 0–50, mean 12.26 ± 11.81 |
| phase_deg | target | numeric | ° | n=785, missing=200, range 0–105, mean 53.82 ± 34.86 |
| size_bin | target | categorical | *Not specified.* | n=785, missing=327, classes=14, top 106-125 (×67) |
| grain_shape | target | categorical | *Not specified.* | n=785, missing=597, classes=2, top angular (×132) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Laboratory mixtures and pure water ice with abundance, size, shape and viewing conditions.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Data for de Castro & Li (2025) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14667999/files/processed_figure_data_compiled.xlsx?download=1`
- Data for de Castro & Li (2025) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14667999/files/raw_data_condensation_test.xlsx?download=1`
- Data for de Castro & Li (2025) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14667999/files/raw_data_ice_abundance_mixtures.xlsx?download=1`
- Data for de Castro & Li (2025) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14667999/files/raw_data_particle_shape.xlsx?download=1`
- Data for de Castro & Li (2025) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14667999/files/raw_data_particle_size.xlsx?download=1`
- Data for de Castro & Li (2025) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14667999/files/raw_data_viewing_geometry_mixtures.xlsx?download=1`
- Data for de Castro & Li (2025) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14667999/files/raw_data_viewing_geometry_pure_ice.xlsx?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Three experiments lack wavelength columns. Their channel numbers are not wavelengths. Keep shared preparations together.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 8 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. de Castro, Nina (2025). Data for de Castro & Li (2025). Version v1. https://doi.org/10.5281/zenodo.14667999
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
- **Content hash:** `90bff94b03edf01854b544a6e3d6d9148048a16ea88ee5263b624cefd73215a8`
- **Processing hash:** `eeae6dfce652381a563ebf178ffa78dab7b4be24fdf9084b1c7a64dba96b7a35` | **metadata hash:** `c178efbafe41d088694d9617811092415cce7906d7371814dce4c65dcdbc4a83`
