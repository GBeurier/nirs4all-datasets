# Datasheet — Soil organic matter removal

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** Six initial soils and their treatments on resampled and replicate grids, with mineral and spiking references.
- **Keywords:** Soil science, MIR
- **Contributor:** Schiedung, Marcus; Margenot, Andrew; Dultz, Stefan; Rowley, Mike C.

## Composition

- **Alignment:** sample level; 18 sample(s), 276 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–28 (mean 9.2).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | bulk | Nicolet iS50 | MIR | 455–3999 cm-1 | 6 | 1773 |
| X2 | treated | Nicolet iS50 | MIR | 455–3999 cm-1 | 78 | 1773 |
| X3 | reference_minerals | Nicolet iS50 | MIR | 455–3999 cm-1 | 18 | 1773 |
| X4 | spiking | Nicolet iS50 | MIR | 455–3999 cm-1 | 7 | 1773 |
| X5 | replicates | Nicolet iS50 | MIR | 451.3–4000 cm-1 | 167 | 1841 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Soil | metadata | categorical | *Not specified.* | n=276, missing=25, classes=6, top Soil_A (×42) |
| Sample_unique | metadata | categorical | *Not specified.* | n=276, missing=25, classes=6, top C-HC (×42) |
| TOC_bulk_pc | target | numeric | % | n=276, missing=25, range 0.83–6.81, mean 3.651 ± 2.479 |
| TIC_bulk_pc | target | numeric | % | n=276, missing=192, range 0.32–0.55, mean 0.435 ± 0.1157 |
| Sample_nr | metadata | categorical | *Not specified.* | n=276, missing=43, classes=78, top 10 (×3) |
| rep | metadata | categorical | *Not specified.* | n=276, missing=43, classes=2, top a (×125) |
| Treatment | metadata | categorical | *Not specified.* | n=276, missing=43, classes=2, top thermal (×180) |
| Thermal_temp_degree | metadata | numeric | *Not specified.* | n=276, missing=96, range 550–550, mean 550 ± 0 |
| Thermal_duration_min | metadata | numeric | *Not specified.* | n=276, missing=96, range 15–180, mean 75 ± 58.64 |
| chemical_oxidant | metadata | categorical | *Not specified.* | n=276, missing=223, classes=2, top NaOCl (×36) |
| chemical_comment | metadata | categorical | *Not specified.* | n=276, missing=223, classes=2, top 80degree_pH9.5 (×36) |
| thermal_sample_g | metadata | numeric | *Not specified.* | n=276, missing=96, range 0.9515–1.876, mean 1.295 ± 0.2057 |
| thermal_sample_ash_g | metadata | numeric | *Not specified.* | n=276, missing=96, range 0.8135–1.845, mean 1.177 ± 0.2367 |
| thermal_LOI_pc | target | numeric | % | n=276, missing=96, range 1.45–20.95, mean 9.582 ± 6.228 |
| TC_IRMS_pc | target | numeric | % | n=276, missing=234, range 0.5–2.33, mean 0.8457 ± 0.4718 |
| TIC_IRMS | target | numeric | % | n=276, missing=234, range 0.4–0.87, mean 0.6193 ± 0.1162 |
| TOC_IRMS_pc | target | numeric | % | n=276, missing=151, range 0.01–1.46, mean 0.2074 ± 0.33 |
| TOC_residue_pc | metadata | numeric | *Not specified.* | n=276, missing=151, range 0.6–28.66, mean 5.415 ± 6.522 |
| ID | metadata | categorical | *Not specified.* | n=276, missing=84, classes=109, top Soil_A (×2) |
| material_ID | metadata | categorical | *Not specified.* | n=276, missing=251, classes=12, top Mineral (×3) |
| mineral | metadata | categorical | *Not specified.* | n=276, missing=258, classes=6, top Illite (×4) |
| unique_name | metadata | categorical | *Not specified.* | n=276, missing=258, classes=9, top Carbonate (×2) |
| type | metadata | categorical | *Not specified.* | n=276, missing=251, classes=4, top LOI (×11) |
| Replicate | metadata | numeric | *Not specified.* | n=276, missing=109, range 1–2, mean 1.497 ± 0.5015 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Six initial soils and their treatments on resampled and replicate grids, with mineral and spiking references.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset and R Script to Schiedung et al. (2026, Geoderma): Advancing Soil Organic Matter and Mineral Characterization by Mid-Infrared Spectroscopy using Spectral Subtraction — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/21097351/files/R_code_spectral_subtraction.zip?download=1`
- Dataset and R Script to Schiedung et al. (2026, Geoderma): Advancing Soil Organic Matter and Mineral Characterization by Mid-Infrared Spectroscopy using Spectral Subtraction — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/21097351/files/dat_soil_OM_removal.csv?download=1`
- Dataset and R Script to Schiedung et al. (2026, Geoderma): Advancing Soil Organic Matter and Mineral Characterization by Mid-Infrared Spectroscopy using Spectral Subtraction — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/21097351/files/spectra.zip?download=1`
- Dataset and R Script to Schiedung et al. (2026, Geoderma): Advancing Soil Organic Matter and Mineral Characterization by Mid-Infrared Spectroscopy using Spectral Subtraction — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/21097351/files/var_name_dat_soil_OM_removal.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Bulk traits are shared across treatments. Replicate spectra share assay results. Reference materials are separate.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 17 fields, Y: 6 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Schiedung, Marcus; Margenot, Andrew; Dultz, Stefan; Rowley, Mike C. (2026). Dataset and R Script to Schiedung et al. (2026, Geoderma): Advancing Soil Organic Matter and Mineral Characterization by Mid-Infrared Spectroscopy using Spectral Subtraction. Version v1. https://doi.org/10.5281/zenodo.21097351
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.geoderma.2026.117936](https://doi.org/10.1016/j.geoderma.2026.117936)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `c957d5b1e2d513eae75eba511e9b0e799b6bb4c72111aee5bd5ad0154dd77385`
- **Processing hash:** `9106cd98005e5f5891602c907dff61f253e3bab2cf01510bfbd6867ac47589fe` | **metadata hash:** `97ffb31bf92ee8e3ad676eee5a592b07e974ecbe7ce6276b2866d21fe33d1206`
