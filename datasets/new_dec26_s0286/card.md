# Datasheet — Vis-NIR Spectral data for Texture and Soil Organic Carbon prediction - La Peyne - France - UMR LISAH

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** NIR · Soil science. 1 spectral block(s) in the reviewed conversion of S0286. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0286, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; 148 sample(s), 148 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Vis-NIR_Spectral_Data/Peyne2009_VisNIR_reflectance_spectra.csv | ASD Field Spec III | NIR | 350–2500 nm | 148 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| id_sample | metadata | text | *Not specified.* | *Not specified.* |
| soc_content | target | numeric | g/kg | n=148, missing=0, range 3.96–34.2, mean 10.12 ± 4.529 |
| soc_stock | metadata | numeric | *Not specified.* | n=148, missing=148, range —, mean *Not specified.* ± *Not specified.* |
| project | metadata | text | *Not specified.* | *Not specified.* |
| storage_location | metadata | text | *Not specified.* | *Not specified.* |
| sample_preparation | metadata | text | *Not specified.* | *Not specified.* |
| sample_drying | metadata | text | *Not specified.* | *Not specified.* |
| sample_sieving | metadata | text | *Not specified.* | *Not specified.* |
| sample_grinding | metadata | text | *Not specified.* | *Not specified.* |
| soc_measurement_method | metadata | text | *Not specified.* | *Not specified.* |
| soil_type | metadata | text | *Not specified.* | *Not specified.* |
| sand | target | numeric | g/kg | n=148, missing=0, range 151–686, mean 435.6 ± 107.4 |
| silt | target | numeric | g/kg | n=148, missing=0, range 165–587, mean 331.5 ± 90.74 |
| clay | target | numeric | g/kg | n=148, missing=0, range 73–406, mean 232.8 ± 71.63 |
| sampling_sup_lim | metadata | numeric | *Not specified.* | n=148, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| sampling_inf_lim | metadata | numeric | *Not specified.* | n=148, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| sampling_date | metadata | numeric | *Not specified.* | n=148, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| sampling_location | metadata | text | *Not specified.* | *Not specified.* |
| sampling_type | metadata | text | *Not specified.* | *Not specified.* |
| spectral_range | metadata | text | *Not specified.* | *Not specified.* |
| spectrometer_model | metadata | text | *Not specified.* | *Not specified.* |
| spectrometer_location | metadata | text | *Not specified.* | *Not specified.* |
| technology_type | metadata | text | *Not specified.* | *Not specified.* |
| nbr_of_repetitions | metadata | numeric | *Not specified.* | n=148, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| nbr_of_scans | metadata | numeric | *Not specified.* | n=148, missing=0, range —, mean *Not specified.* ± *Not specified.* |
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

- Vis-NIR Spectral data for Texture and Soil Organic Carbon prediction - La Peyne - France - UMR LISAH — kind `url`, access `open`, license *Not specified.*: `https://dataverse.ird.fr/dataset.xhtml?persistentId=doi%3A10.23708%2F72HHXP`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** *Not specified.*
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
- **Processing hash:** `046002dad88fbed392b23c04d60c859e4461d3db5ebd89835f01baef041f0217` | **metadata hash:** `349fee86c52235f1167ae05e4abdd1c6f5ef19f739d83f3a5abd47749832bf75`
