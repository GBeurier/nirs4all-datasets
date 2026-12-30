# Datasheet — SISpec Antarctic snow

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Water
- **Description:** Surface reflectance and microphysical field measurements in Antarctica.
- **Keywords:** Water, VSWIR
- **Contributor:** Salzano, Roberto; Salvatori, Rosamaria; Boldrini, Enrico; Roncella, Roberto

## Composition

- **Alignment:** sample level; 47 sample(s), 47 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | reflectance | FieldSpec FSP350-2500P | VSWIR | 350–2500 nm | 47 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| station | metadata | categorical | *Not specified.* | n=47, missing=0, classes=20, top 343 (×6) |
| instrument | metadata | categorical | *Not specified.* | n=47, missing=0, classes=1, top Fieldspec FSP350-2500P (Analytical Spectral Device inc.) (×47) |
| serial | metadata | categorical | *Not specified.* | n=47, missing=0, classes=1, top serial number 634 (×47) |
| lat | metadata | numeric | *Not specified.* | n=47, missing=0, range -75.38–-72.68, mean -74.52 ± 0.4567 |
| lon | metadata | numeric | *Not specified.* | n=47, missing=0, range 160.6–165.5, mean 163.8 ± 0.8157 |
| time | metadata | numeric | *Not specified.* | n=47, missing=0, range 9.111e+08–9.125e+08, mean 9.116e+08 ± 4.529e+05 |
| rough_code | target | numeric | *Not specified.* | n=47, missing=0, range 1–5, mean 2.319 ± 1.534 |
| rough_lat | target | numeric | cm | n=47, missing=5, range 0–200, mean 22.86 ± 42.02 |
| rough_vert | target | numeric | cm | n=47, missing=2, range 0–80, mean 10.91 ± 19.2 |
| air_temp | metadata | numeric | *Not specified.* | n=47, missing=0, range -25.5–-1.9, mean -8.668 ± 7.261 |
| cloud | metadata | numeric | *Not specified.* | n=47, missing=2, range 0–100, mean 30.16 ± 41.08 |
| wind | metadata | numeric | *Not specified.* | n=47, missing=0, range 1–4, mean 1.787 ± 0.8581 |
| main_type_1 | metadata | numeric | *Not specified.* | n=47, missing=0, range 3–9, mean 5.404 ± 1.974 |
| sub_type_1 | metadata | numeric | *Not specified.* | n=47, missing=0, range 12–35, mean 19.89 ± 8.181 |
| snow_temp | target | numeric | °C | n=47, missing=10, range -31.1–-4, mean -14.25 ± 9.312 |
| density | target | numeric | kg/m³ | n=47, missing=17, range 120–470, mean 296.3 ± 87.83 |
| thickness | metadata | numeric | *Not specified.* | n=47, missing=5, range 0.5–7, mean 2.524 ± 2.012 |
| hardness | target | numeric | *Not specified.* | n=47, missing=9, range 1–5, mean 2.632 ± 1.125 |
| wetness | metadata | numeric | *Not specified.* | n=47, missing=10, range 1–1, mean 1 ± 0 |
| main_type_2 | metadata | numeric | *Not specified.* | n=47, missing=22, range 1–7, mean 3.88 ± 1.054 |
| main_type_3 | metadata | numeric | *Not specified.* | n=47, missing=36, range 3–7, mean 4.455 ± 1.036 |
| sub_type_2 | metadata | numeric | *Not specified.* | n=47, missing=22, range 4–26, mean 14.2 ± 3.64 |
| sub_type_3 | metadata | numeric | *Not specified.* | n=47, missing=36, range 13–26, mean 16.09 ± 3.807 |
| fraction_1 | target | numeric | % | n=47, missing=9, range 30–100, mean 73.68 ± 23.07 |
| fraction_2 | target | numeric | % | n=47, missing=22, range 10–50, mean 32 ± 16.83 |
| fraction_3 | target | numeric | % | n=47, missing=36, range 10–40, mean 18.18 ± 10.79 |
| size_1 | target | numeric | mm | n=47, missing=9, range 0.2–3, mean 0.6474 ± 0.8113 |
| size_2 | target | numeric | mm | n=47, missing=22, range 0.2–2.5, mean 0.752 ± 0.6577 |
| size_3 | target | numeric | mm | n=47, missing=36, range 0.3–1.25, mean 0.5045 ± 0.3244 |
| alt | metadata | numeric | *Not specified.* | n=47, missing=5, range 1–2960, mean 631.2 ± 845.2 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Surface reflectance and microphysical field measurements in Antarctica.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Snow hyperspectral measurements in Terra Nova Bay (Antarctica) and supplementary materials — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/5534929/files/SISPEC_netcdf.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Group observations by station. Grain fields retain their reported order.
- **Curated views:** M: 15 fields, Y: 12 fields, passport: 4 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Salzano, Roberto; Salvatori, Rosamaria; Boldrini, Enrico; Roncella, Roberto (2021). Snow hyperspectral measurements in Terra Nova Bay (Antarctica) and supplementary materials. Version v2. https://doi.org/10.5281/zenodo.5534929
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
- **Content hash:** `546a8f308babf5bc08394c1355aee44429f212f72566ba2b471ba653b55df6ab`
- **Processing hash:** `3733e5d018e1b37e654231f6dfd6e31c3be84ede8478e8a775571aaefde34f86` | **metadata hash:** `d98a96972de979e4937515551f241e26a39e5b57d1bd8ab29f70a67054c52dcd`
