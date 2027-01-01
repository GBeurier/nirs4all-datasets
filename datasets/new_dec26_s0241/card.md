# Datasheet — Acid mine drainage minerals and water

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Geology and minerals
- **Description:** NIR + MIR · Geology and minerals. 5 spectral block(s) in the reviewed conversion of S0241. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0241, NIR, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 36 sample(s), 103 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Mineral_MWIR-LWIR_lab.csv | *Not specified.* | MIR | 2500–1.537e+04 nm | 26 | 1797 |
| X2 | Mineral_VNIR-SWIR-MWIR-LWIR_lab.csv | *Not specified.* | other | 350–1.537e+04 nm | 26 | 3948 |
| X3 | Mineral_VNIR-SWIR_insitu.csv | *Not specified.* | VSWIR | 350–2500 nm | 16 | 2151 |
| X4 | Mineral_VNIR-SWIR_lab.csv | *Not specified.* | VSWIR | 350–2500 nm | 26 | 2151 |
| X5 | Water_VNIR_in_situ.csv | *Not specified.* | VSWIR | 337.2–823 nm | 9 | 1024 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| scan_code | metadata | text | *Not specified.* | *Not specified.* |
| lab_code | metadata | text | *Not specified.* | *Not specified.* |
| material | metadata | text | *Not specified.* | *Not specified.* |
| mineral_pH | target | numeric | 1 | n=103, missing=10, range 3.46–6.64, mean 4.531 ± 0.6932 |
| xrf_SiO2 | target | numeric | % | n=103, missing=10, range 48.65–77.95, mean 64.8 ± 7.844 |
| xrf_TiO2 | target | numeric | % | n=103, missing=10, range 0.1–0.92, mean 0.5494 ± 0.185 |
| xrf_Al2O3 | target | numeric | % | n=103, missing=10, range 4.54–24.6, mean 17.2 ± 4.367 |
| xrf_Fe2O3 | target | numeric | % | n=103, missing=10, range 0.47–9.87, mean 4.269 ± 2.621 |
| xrf_MnO | target | numeric | % | n=103, missing=10, range 0.01–1.37, mean 0.2842 ± 0.3545 |
| xrf_MgO_native | metadata | text | *Not specified.* | *Not specified.* |
| xrf_MgO | target | numeric | % | n=103, missing=17, range 0.04–4.59, mean 1.318 ± 1.131 |
| xrf_CaO_native | metadata | text | *Not specified.* | *Not specified.* |
| xrf_CaO | target | numeric | % | n=103, missing=24, range 0.08–10.29, mean 1.923 ± 3.006 |
| xrf_Na2O_native | metadata | text | *Not specified.* | *Not specified.* |
| xrf_Na2O | target | numeric | % | n=103, missing=17, range 0.03–4.94, mean 1.114 ± 1.398 |
| xrf_K2O_native | metadata | text | *Not specified.* | *Not specified.* |
| xrf_K2O | target | numeric | % | n=103, missing=13, range 0.01–3.97, mean 1.497 ± 1.266 |
| xrf_P2O5 | target | numeric | % | n=103, missing=10, range 0.07–0.28, mean 0.1425 ± 0.05124 |
| xrf_L_O_I | metadata | text | *Not specified.* | *Not specified.* |
| xrf_SUM | metadata | text | *Not specified.* | *Not specified.* |
| icp_Units | metadata | text | *Not specified.* | *Not specified.* |
| icp_Ag_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Ag | target | numeric | ppm | n=103, missing=34, range 1–120, mean 16.93 ± 31.38 |
| icp_As | target | numeric | ppm | n=103, missing=10, range 20–1.5e+04, mean 680.9 ± 2652 |
| icp_Au_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Ba | target | numeric | ppm | n=103, missing=10, range 7–3230, mean 421 ± 672.9 |
| icp_Bi | target | numeric | ppm | n=103, missing=10, range 2–2110, mean 147.6 ± 385.3 |
| icp_Cd_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Cd | target | numeric | ppm | n=103, missing=13, range 2–325, mean 41.77 ± 69.7 |
| icp_Ce | target | numeric | ppm | n=103, missing=10, range 10–105, mean 35.81 ± 17.6 |
| icp_Co_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Co | target | numeric | ppm | n=103, missing=25, range 2–45, mean 6.256 ± 8.8 |
| icp_Cr | target | numeric | ppm | n=103, missing=10, range 40–160, mean 78.71 ± 29.7 |
| icp_Cu | target | numeric | ppm | n=103, missing=10, range 11–2.395e+04, mean 1006 ± 4217 |
| icp_Dy_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Dy | target | numeric | ppm | n=103, missing=46, range 1–4, mean 2.105 ± 0.9197 |
| icp_Er_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Er | target | numeric | ppm | n=103, missing=63, range 1–2, mean 1.275 ± 0.4522 |
| icp_Eu_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Eu | target | numeric | ppm | n=103, missing=66, range 1–2, mean 1.108 ± 0.3148 |
| icp_Ga | target | numeric | ppm | n=103, missing=10, range 10–150, mean 42.73 ± 35.75 |
| icp_Gd_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Gd | target | numeric | ppm | n=103, missing=17, range 2–6, mean 3.116 ± 1.1 |
| icp_Ge_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Hf_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Hf | target | numeric | ppm | n=103, missing=83, range 1–2, mean 1.2 ± 0.4104 |
| icp_Hg | target | numeric | ppm | n=103, missing=10, range 0.03–2.87, mean 0.2874 ± 0.5123 |
| icp_Ho_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Ir_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_La | target | numeric | ppm | n=103, missing=10, range 5–105, mean 20.84 ± 16.87 |
| icp_Li | target | numeric | ppm | n=103, missing=10, range 2–300, mean 35.77 ± 54.81 |
| icp_Lu_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Mo_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Mo | target | numeric | ppm | n=103, missing=24, range 1–40, mean 5.101 ± 8.266 |
| icp_Nb | target | numeric | ppm | n=103, missing=10, range 1–10, mean 6.699 ± 1.718 |
| icp_Nd | target | numeric | ppm | n=103, missing=10, range 5–32, mean 15.1 ± 5.842 |
| icp_Ni_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Ni | target | numeric | ppm | n=103, missing=13, range 6–125, mean 35.59 ± 25.21 |
| icp_Pb | target | numeric | ppm | n=103, missing=10, range 30–1.57e+04, mean 4564 ± 4490 |
| icp_Pd_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Pd | target | numeric | ppm | n=103, missing=91, range 1–2, mean 1.333 ± 0.4924 |
| icp_Pr | target | numeric | ppm | n=103, missing=10, range 1–10, mean 4.075 ± 1.746 |
| icp_Pt_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Rb_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Rb | target | numeric | ppm | n=103, missing=16, range 1–100, mean 36.07 ± 27.37 |
| icp_Re_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Rh_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Ru_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Sb | target | numeric | ppm | n=103, missing=10, range 7–955, mean 114.1 ± 228.6 |
| icp_Sc | target | numeric | ppm | n=103, missing=10, range 2–17, mean 9.452 ± 3.925 |
| icp_Sm | target | numeric | ppm | n=103, missing=10, range 2–6, mean 3.548 ± 1.027 |
| icp_Sn_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Sn | target | numeric | ppm | n=103, missing=14, range 7–210, mean 27.21 ± 35.17 |
| icp_Sr | target | numeric | ppm | n=103, missing=10, range 6–840, mean 125.8 ± 192.2 |
| icp_Ta_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Ta | target | numeric | ppm | n=103, missing=26, range 1–4, mean 1.403 ± 0.6932 |
| icp_Tb_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Tb | target | numeric | ppm | n=103, missing=99, range 2–2, mean 2 ± 0 |
| icp_Te_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Te | target | numeric | ppm | n=103, missing=79, range 1–2, mean 1.125 ± 0.3378 |
| icp_Tl_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Tl | target | numeric | ppm | n=103, missing=27, range 1–90, mean 11.86 ± 17.18 |
| icp_Tm_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_U_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_U | target | numeric | ppm | n=103, missing=16, range 2–70, mean 13.55 ± 17.7 |
| icp_V | target | numeric | ppm | n=103, missing=10, range 22–135, mean 74.54 ± 31.42 |
| icp_Y | target | numeric | ppm | n=103, missing=10, range 1–25, mean 6.785 ± 5.579 |
| icp_Yb_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Yb | target | numeric | ppm | n=103, missing=73, range 1–2, mean 1.267 ± 0.4498 |
| icp_Zn | target | numeric | ppm | n=103, missing=10, range 22–1.065e+04, mean 1995 ± 2608 |
| icp_Th | target | numeric | ppm | n=103, missing=10, range 4–20, mean 10.45 ± 3.431 |
| icp_W | target | numeric | ppm | n=103, missing=10, range 1–120, mean 10.3 ± 20.65 |
| icp_Zr_native | metadata | text | *Not specified.* | *Not specified.* |
| icp_Zr | target | numeric | ppm | n=103, missing=13, range 1–10, mean 3.867 ± 2.72 |
| icp_Total_Carbon__C | metadata | text | *Not specified.* | *Not specified.* |
| icp_Total_Sulphur_S | metadata | text | *Not specified.* | *Not specified.* |
| icp_LOI | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Units | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Mode | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Ag | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Al | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_As | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Au | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Ba | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Bal | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Bi | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Ca | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Cd | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Cl | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Co | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Cr | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Cu | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Fe | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Hf | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Hg | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_K | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Mg | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Mn | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Mo | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Nb | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Ni | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_P | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Pb | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Pd | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Rb | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Re | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_S | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Sb | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Se | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Si | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Sn | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Sr | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Ta | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Th | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Ti | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_U | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_V | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_W | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Y | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Zn | metadata | text | *Not specified.* | *Not specified.* |
| field_xrf_Zr | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Qz | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Dol | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Pl | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Afs | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Chl | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Kln | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Ilt_Ms | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Sme | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Gp | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Tlc | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Gn | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Py | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Sp | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Hem | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Gth | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Cal | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Mcal | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Cer | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Ep | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Ank | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Jrs | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Tnt | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Eng | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Brt | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Aik | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Jrd | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Luz | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Ang | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Ccp | metadata | text | *Not specified.* | *Not specified.* |
| xrd_Krk | metadata | text | *Not specified.* | *Not specified.* |
| image_calibration_only | metadata | text | *Not specified.* | *Not specified.* |
| water_pH | target | numeric | 1 | n=103, missing=94, range 3.3–8.3, mean 7.289 ± 1.597 |
| amd_Temperature__C | metadata | text | *Not specified.* | *Not specified.* |
| amd_Electrical_Conductivity_at_25oC__μS_cm | target | numeric | μS/cm | n=103, missing=94, range 723–1870, mean 1298 ± 402.8 |
| amd_Ca__mg_l | target | numeric | mg/l | n=103, missing=94, range 86.3–302, mean 173 ± 77.63 |
| amd_Mg__mg_l | target | numeric | mg/l | n=103, missing=94, range 24.6–95, mean 58.61 ± 25.14 |
| amd_Na__mg_l | target | numeric | mg/l | n=103, missing=94, range 10.6–32.6, mean 27.57 ± 6.906 |
| amd_K__mg_l | target | numeric | mg/l | n=103, missing=94, range 2.1–5, mean 2.956 ± 0.8932 |
| amd_CO3__mg_l | target | numeric | mg/l | n=103, missing=94, range 0–0, mean 0 ± 0 |
| amd_HCO3__mg_l | target | numeric | mg/l | n=103, missing=94, range 0–315, mean 231.7 ± 99.11 |
| amd_Cl__mg_l | target | numeric | mg/l | n=103, missing=94, range 14.4–41.1, mean 33.53 ± 7.658 |
| amd_SO4__mg_l | target | numeric | mg/l | n=103, missing=94, range 117–1030, mean 572.6 ± 329 |
| amd_NO3__mg_l_native | metadata | text | *Not specified.* | *Not specified.* |
| amd_NO3__mg_l | target | numeric | mg/l | n=103, missing=102, range 10.8–10.8, mean 10.8 ± 0 |
| amd_NO2__mg_l_native | metadata | text | *Not specified.* | *Not specified.* |
| amd_NH4__mg_l_native | metadata | text | *Not specified.* | *Not specified.* |
| amd_NH4__mg_l | target | numeric | mg/l | n=103, missing=101, range 0.06–0.09, mean 0.075 ± 0.02121 |
| amd_Total_hardness__mg_l_CaCO3 | metadata | text | *Not specified.* | *Not specified.* |
| amd_Temporary_Hardness__mg_l_CaCO3 | metadata | text | *Not specified.* | *Not specified.* |
| amd_Permanent_Hardness__mg_l_CaCO3 | metadata | text | *Not specified.* | *Not specified.* |
| amd_TDS__mg_l | metadata | text | *Not specified.* | *Not specified.* |
| amd_DOC__mg_l | target | numeric | mg/l | n=103, missing=94, range 1.59–5.6, mean 2.892 ± 1.358 |
| dissolved_SiO2__mg_l | target | numeric | mg/l | n=103, missing=94, range 9.5–21.4, mean 15.42 ± 4.096 |
| dissolved_Li__μg_l_native | metadata | text | *Not specified.* | *Not specified.* |
| dissolved_Li__μg_l | target | numeric | μg/l | n=103, missing=96, range 5–27, mean 14.71 ± 8.015 |
| dissolved_Fe__μg_l_native | metadata | text | *Not specified.* | *Not specified.* |
| dissolved_Fe__μg_l | target | numeric | μg/l | n=103, missing=98, range 20–3600, mean 784.6 ± 1575 |
| dissolved_Ni__μg_l_native | metadata | text | *Not specified.* | *Not specified.* |
| dissolved_Ni__μg_l | target | numeric | μg/l | n=103, missing=95, range 11–470, mean 130.9 ± 170.1 |
| dissolved_Mn__μg_l | target | numeric | μg/l | n=103, missing=94, range 9–3.7e+04, mean 8579 ± 1.227e+04 |
| dissolved_Cr__μg_l_native | metadata | text | *Not specified.* | *Not specified.* |
| dissolved_Cr__μg_l | target | numeric | μg/l | n=103, missing=102, range 21–21, mean 21 ± 0 |
| dissolved_Pb__μg_l_native | metadata | text | *Not specified.* | *Not specified.* |
| dissolved_Pb__μg_l | target | numeric | μg/l | n=103, missing=100, range 5–760, mean 257.7 ± 435 |
| dissolved_Cu__μg_l_native | metadata | text | *Not specified.* | *Not specified.* |
| dissolved_Cu__μg_l | target | numeric | μg/l | n=103, missing=101, range 6–3600, mean 1803 ± 2541 |
| dissolved_Zn__μg_l_native | metadata | text | *Not specified.* | *Not specified.* |
| dissolved_Zn__μg_l | target | numeric | μg/l | n=103, missing=95, range 230–1.1e+05, mean 2.015e+04 ± 3.784e+04 |
| dissolved_As__μg_l_native | metadata | text | *Not specified.* | *Not specified.* |
| dissolved_As__μg_l | target | numeric | μg/l | n=103, missing=102, range 80–80, mean 80 ± 0 |
| dissolved_Cd__μg_l_native | metadata | text | *Not specified.* | *Not specified.* |
| dissolved_Cd__μg_l | target | numeric | μg/l | n=103, missing=95, range 1–1000, mean 140.2 ± 347.7 |
| dissolved_Ba__μg_l | target | numeric | μg/l | n=103, missing=94, range 13–54, mean 35.56 ± 16.7 |
| dissolved_Sr__μg_l | target | numeric | μg/l | n=103, missing=94, range 140–920, mean 594.4 ± 254.1 |
| dissolved_Al__μg_l_native | metadata | text | *Not specified.* | *Not specified.* |
| dissolved_Al__μg_l | target | numeric | μg/l | n=103, missing=99, range 13–1.4e+04, mean 3514 ± 6991 |
| dissolved_Sb__μg_l_native | metadata | text | *Not specified.* | *Not specified.* |
| dissolved_Co__μg_l_native | metadata | text | *Not specified.* | *Not specified.* |
| dissolved_Co__μg_l | target | numeric | μg/l | n=103, missing=99, range 8–44, mean 24 ± 17.38 |
| dissolved_Bi__μg_l_native | metadata | text | *Not specified.* | *Not specified.* |
| dissolved_Se__μg_l_native | metadata | text | *Not specified.* | *Not specified.* |
| dissolved_U__μg_l_native | metadata | text | *Not specified.* | *Not specified.* |
| dissolved_U__μg_l | target | numeric | μg/l | n=103, missing=98, range 5–67, mean 19.4 ± 26.75 |
| dissolved_Ag__μg_l_native | metadata | text | *Not specified.* | *Not specified.* |
| field_water_Method | metadata | text | *Not specified.* | *Not specified.* |
| field_water_Barometer__mmHg | metadata | text | *Not specified.* | *Not specified.* |
| field_water_Conductivity__µS_cm | metadata | text | *Not specified.* | *Not specified.* |
| field_water_Specific_Conductivity__µS_cm | metadata | text | *Not specified.* | *Not specified.* |
| field_water_Total_dissolved_solids__mg_l | metadata | text | *Not specified.* | *Not specified.* |
| field_water_Salinity__PSU | metadata | text | *Not specified.* | *Not specified.* |
| field_water_Non_Linear_Function_Conductivity__µS_cm | metadata | text | *Not specified.* | *Not specified.* |
| field_water_Depth__m | metadata | text | *Not specified.* | *Not specified.* |
| field_water_Vertical_Position__m | metadata | text | *Not specified.* | *Not specified.* |
| field_water_Pressure__PSI__Absolute | metadata | text | *Not specified.* | *Not specified.* |
| field_water_Dissolved_Oxygen___Saturation | metadata | text | *Not specified.* | *Not specified.* |
| field_water_Dissolved_Oxygen__mg_l | metadata | text | *Not specified.* | *Not specified.* |
| field_water_Oxidation_Reduction_Potential__mV | metadata | text | *Not specified.* | *Not specified.* |
| field_water_pH | metadata | text | *Not specified.* | *Not specified.* |
| field_water_pH__mV | metadata | text | *Not specified.* | *Not specified.* |
| field_water_Temperature__C | metadata | text | *Not specified.* | *Not specified.* |
| field_water_Turbidity__FNU | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- Acid mine drainage minerals and water — kind `url`, access `open`, license *Not specified.*: `https://zenodo.org/records/20202088`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The source review covers a subset of the original material.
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
- **Processing hash:** `19ada0038a5b0a0228e4b37a4ad95e3c277118026f95393944b1d05d6ef16125` | **metadata hash:** `c4434a512191217fc2624752c7c591d8c4d7d51ce7b64a9ad917b2740d85538a`
