# Datasheet — Agroscope_SoilSpectralLibrary _2024

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** NIR · Soil science. 2 spectral block(s) in the reviewed conversion of S0205. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0205, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 134 sample(s), 1667 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | 02_spectraA_psr.csv | *Not specified.* | NIR | 350–2500 nm | 933 | 2151 |
| X2 | 03_spectraA_neo.csv | *Not specified.* | NIR | 1350–2550 nm | 734 | 601 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| plot_id | metadata | text | *Not specified.* | *Not specified.* |
| km_id | metadata | numeric | *Not specified.* | *Not specified.* |
| scantype | metadata | text | *Not specified.* | *Not specified.* |
| Culture | metadata | text | *Not specified.* | *Not specified.* |
| field | metadata | text | *Not specified.* | *Not specified.* |
| exp_id | metadata | numeric | *Not specified.* | *Not specified.* |
| moisture_pc | target | numeric | % | n=1667, missing=0, range 8.535–37.31, mean 23.13 ± 6.12 |
| clay_pc | target | numeric | % | n=1667, missing=0, range 11.35–55.46, mean 25.37 ± 12.81 |
| silt_pc | target | numeric | % | n=1667, missing=0, range 29.99–53.67, mean 42.05 ± 6.442 |
| sand_pc | target | numeric | % | n=1667, missing=0, range 10.04–56.56, mean 32.58 ± 12.81 |
| pH | target | numeric | 1 | n=1667, missing=0, range 5.196–8.311, mean 6.846 ± 0.7514 |
| carb_pc | target | numeric | % | n=1667, missing=0, range 0.0919–13.98, mean 0.824 ± 2.177 |
| OC_pc | target | numeric | % | n=1667, missing=0, range 0.7441–3.675, mean 1.774 ± 0.6834 |
| OM_pc | target | numeric | % | n=1667, missing=0, range 1.287–6.357, mean 3.07 ± 1.182 |
| N_tot_pc | target | numeric | % | n=1667, missing=0, range 0.0692–0.3987, mean 0.1965 ± 0.083 |
| C_N _ratio | target | numeric | 1 | n=1667, missing=0, range 7.59–14.67, mean 9.243 ± 0.9415 |
| P2O5_Ol_ppm | target | numeric | ppm | n=1667, missing=0, range 0.008–0.214, mean 0.06127 ± 0.03771 |
| CEC_meqKg | target | numeric | meq/kg | n=1667, missing=0, range 66.5–288.7, mean 144.5 ± 64.19 |
| K2O_ex_ppm | target | numeric | ppm | n=1667, missing=0, range 0.034–0.626, mean 0.2261 ± 0.1085 |
| MgO_ex_ppm | target | numeric | ppm | n=1667, missing=0, range 0.038–0.957, mean 0.2707 ± 0.2229 |
| CaO_ex_ppm | target | numeric | ppm | n=1667, missing=0, range 0.674–11.4, mean 4.081 ± 2.323 |
| P_tot_ppm | target | numeric | ppm | n=1667, missing=0, range 0.505–1.521, mean 0.8321 ± 0.199 |
| K_tot_ppm | target | numeric | ppm | n=1667, missing=0, range 11.2–26.36, mean 16.44 ± 4.04 |
| Mg_tot_ppm | target | numeric | ppm | n=1667, missing=0, range 3.289–23.23, mean 9.201 ± 3.808 |
| Ca_tot_ppm | target | numeric | ppm | n=1667, missing=0, range 1.992–42.64, mean 8.255 ± 6.872 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- Agroscope_SoilSpectralLibrary _2024 — kind `url`, access `open`, license *Not specified.*: `https://zenodo.org/records/11204174`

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
- **Processing hash:** `682b696551727f20b3dc7d1ec997bac1067d5c6ad0acc929e4a6eddfc11dd549` | **metadata hash:** `0b6380c9f141af5f6beac53633fda931d33ede7c6f590771181404c26bcc605e`
