# Datasheet — Vis-NIR / NIR Spectral data for soil organic carbon prediction - Châteaudun/Melle (France) - UMR Eco&Sols

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** NIR · Soil science. 3 spectral block(s) in the reviewed conversion of S0227. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0227, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 285 sample(s), 855 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | ChateaudunMelle_VNIR_lab_spectra.csv | ASD LabSpec 2500 | NIR | 350–2500 nm | 285 | 2151 |
| X2 | ChateaudunMelle_VNIR_field_spectra.csv | ASD LabSpec 2500 | NIR | 350–2500 nm | 285 | 2151 |
| X3 | ChateaudunMelle_NIR_spectra.csv | Foss NIRSystems 5000 | NIR | 1100–2498 nm | 285 | 700 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| id_sample | metadata | text | *Not specified.* | *Not specified.* |
| soc_content | target | numeric | g/kg | n=855, missing=0, range 5.741–26.27, mean 13.31 ± 3.404 |
| soc_stock | target | numeric | *Not specified.* | n=855, missing=0, range 7.858–27.72, mean 16.23 ± 3.319 |
| project | metadata | text | *Not specified.* | *Not specified.* |
| storage_location | metadata | text | *Not specified.* | *Not specified.* |
| sample_preparation | metadata | text | *Not specified.* | *Not specified.* |
| sample_drying | metadata | text | *Not specified.* | *Not specified.* |
| sample_sieving | metadata | text | *Not specified.* | *Not specified.* |
| sample_grinding | metadata | text | *Not specified.* | *Not specified.* |
| soc_measurement_method | metadata | text | *Not specified.* | *Not specified.* |
| soil_type | metadata | text | *Not specified.* | *Not specified.* |
| soil_texture | metadata | numeric | *Not specified.* | n=855, missing=855, range —, mean *Not specified.* ± *Not specified.* |
| sampling_sup_lim | metadata | numeric | *Not specified.* | n=855, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| sampling_inf_lim | metadata | numeric | *Not specified.* | n=855, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| sampling_date | metadata | text | *Not specified.* | *Not specified.* |
| sampling_location | metadata | text | *Not specified.* | *Not specified.* |
| sampling_type | metadata | text | *Not specified.* | *Not specified.* |
| spectral_range | metadata | text | *Not specified.* | *Not specified.* |
| spectrometer_model | metadata | text | *Not specified.* | *Not specified.* |
| spectrometer_location | metadata | text | *Not specified.* | *Not specified.* |
| technology_type | metadata | text | *Not specified.* | *Not specified.* |
| nbr_of_repetitions | metadata | numeric | *Not specified.* | n=855, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| nbr_of_scans | metadata | numeric | *Not specified.* | n=855, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| spectral_resolution | metadata | text | *Not specified.* | *Not specified.* |
| reference_acquisition_frequency | metadata | text | *Not specified.* | *Not specified.* |
| land_use | metadata | text | *Not specified.* | *Not specified.* |
| climate | metadata | text | *Not specified.* | *Not specified.* |
| soc_remeasurement | metadata | text | *Not specified.* | *Not specified.* |
| measurement_uncertainty | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- Vis-NIR / NIR Spectral data for soil organic carbon prediction - Châteaudun/Melle (France) - UMR Eco&Sols — kind `url`, access `open`, license *Not specified.*: `https://dataverse.ird.fr/dataset.xhtml?persistentId=doi%3A10.23708%2FXROLNI`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Source documents report conflicting units. Preserve the native scale and check the analytical basis before comparison.
- **Curated views:** *Not specified.*. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** *Not specified.*
- **Access policy:** Consult the original provider for its terms. The local conversion is restricted.

### Related publications

- *No related publication.*

## Distribution

- **License:** LicenseRef-LocalOnly
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** No redistribution grant for the assembled material.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `*Not specified.*`
- **Processing hash:** `54f536f16c39ac8042fc256782cd11f0cb8af7123fac605fea2705352c1dcc39` | **metadata hash:** `c6f2d696b35e89d6fb953502b38513fbb07c46cd963720da6e957b5f601fe578`
