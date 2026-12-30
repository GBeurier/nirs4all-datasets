# Datasheet — Brazilian Soil Spectral Library v002

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** Brazilian topsoil reflectance with a paired mid-infrared subset.
- **Keywords:** Soil science, VSWIR
- **Contributor:** Demattê, José A. M.; Novais, Jean Jesus; Rosin, Nicolas Augusto; Rosas, Jorge T. F.; Poppiel, Raul Roberto; Dotto, André Carnieletto; Paiva, Ariane F. S.

## Composition

- **Alignment:** sample level; 16084 sample(s), 17867 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | visnir | FieldSpec 3 | VSWIR | 350–2500 nm | 16084 | 2151 |
| X2 | mir | ALPHA | MIR | 600–4000 cm-1 | 1783 | 681 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| ID_Unique | metadata | numeric | *Not specified.* | n=16084, missing=0, range 1–3.892e+04, mean 1.967e+04 ± 1.161e+04 |
| Owner_code | metadata | categorical | *Not specified.* | n=16084, missing=0, classes=47, top JAMD (×4919) |
| Vis_NIR_SWIR_availability | metadata | categorical | *Not specified.* | n=16084, missing=0, classes=1, top YES (×16084) |
| MIR_availability | metadata | categorical | *Not specified.* | n=16084, missing=0, classes=2, top NO (×14301) |
| Sampling | metadata | categorical | *Not specified.* | n=16084, missing=2028, classes=2, top Auger (×12660) |
| Depth_cm | metadata | categorical | *Not specified.* | n=16084, missing=0, classes=1, top 0-20 (×16084) |
| Lat | metadata | categorical | *Not specified.* | n=16084, missing=9225, classes=3467, top -23.4 (×776) |
| Long | metadata | numeric | *Not specified.* | n=16084, missing=9225, range -72.67–-34.88, mean -50.21 ± 5.441 |
| Region | metadata | categorical | *Not specified.* | n=16084, missing=0, classes=5, top Southeast (×7272) |
| Municipality | metadata | categorical | *Not specified.* | n=16084, missing=9912, classes=476, top PR (×776) |
| State | metadata | categorical | *Not specified.* | n=16084, missing=0, classes=25, top Sao Paulo (×6120) |
| Vegetation | metadata | categorical | *Not specified.* | n=16084, missing=2817, classes=10, top Seasonal Semideciduous Forest (×4339) |
| Bioma | metadata | categorical | *Not specified.* | n=16084, missing=2577, classes=6, top Mata Atlantica (×7287) |
| Geology | metadata | categorical | *Not specified.* | n=16084, missing=2577, classes=3, top Igneous Rock (×7439) |
| Sand_gkg | target | numeric | g/kg | n=16084, missing=959, range 4.667–954, mean 541.7 ± 282.6 |
| Clay_gkg | target | numeric | g/kg | n=16084, missing=977, range 7–961, mean 311.5 ± 215.8 |
| SOM_gkg | target | numeric | g/kg | n=16084, missing=2737, range 1.333–120.7, mean 21.15 ± 14.37 |
| pH_H2O | target | numeric | *Not specified.* | n=16084, missing=12601, range 3.1–7, mean 4.636 ± 0.6055 |
| Ca_mmolkg | target | numeric | mmol/kg | n=16084, missing=3588, range 0.05–252, mean 19.49 ± 22.66 |
| Mg_mmolkg | target | numeric | mmol/kg | n=16084, missing=3585, range 0.1–186.2, mean 8.381 ± 10.45 |
| Na_mmolkg | target | numeric | mmol/kg | n=16084, missing=15423, range 0.01–189, mean 7.269 ± 21.67 |
| CEC_Ph7_mmolkg | target | numeric | mmol/kg | n=16084, missing=3588, range 2.2–189.9, mean 53.33 ± 33.4 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Brazilian topsoil reflectance with a paired mid-infrared subset.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- The Brazilian Soil Spectral Library (VIS-NIR-SWIR-MIR) Database: Open Access — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8361419/files/BSSL_DB_V002.xlsx?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Keep the MIR subset and the contributor codes. Geographic metadata and assays are incomplete.
- **Curated views:** M: 12 fields, Y: 8 fields, passport: 3 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Demattê, José A. M.; Novais, Jean Jesus; Rosin, Nicolas Augusto; Rosas, Jorge T. F.; Poppiel, Raul Roberto; Dotto, André Carnieletto; Paiva, Ariane F. S. (2023). The Brazilian Soil Spectral Library (VIS-NIR-SWIR-MIR) Database: Open Access. Version V.002. https://doi.org/10.5281/zenodo.8361419
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.geoderma.2019.05.043](https://doi.org/10.1016/j.geoderma.2019.05.043)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `f9282815717132aa5b277261a5e628085326d3503d8eb9ced852ce48cd45b593`
- **Processing hash:** `0ac359d79f4583f8bbdaf66b8541737e16ab0d7bc6f54714e3cf444bb1b881df` | **metadata hash:** `64b68629909894595b5f8ed7f24c6eceb5d46eb353bc3f5059428b0bbccaf0de`
