# Datasheet — OSSL Kellogg soils — Vis-NIR

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** ossl
- **Description:** ossl kellogg visnir soil all y. v2.0 standardized NIRS package: 1 spectral source(s), 53 declared target(s). Auto-generated from dataset_card.json (verify before publication).
- **Keywords:** nir, v2, ossl
- **Contributor:** NIRS DB

## Composition

- **Alignment:** sample level; 85669 sample(s), 85669 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | recovered_spectra | unknown | NIR | 350–2500 nm | 85669 | 1076 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| acidity_usda_a795_cmolc_kg | target | numeric | *Not specified.* | n=85669, missing=57221, range 0–282.7, mean 15.35 ± 25.23 |
| aggstb_usda_a1_w_pct | target | numeric | *Not specified.* | n=85669, missing=82452, range 0–106, mean 37.04 ± 30.39 |
| al_dith_usda_a65_w_pct | target | numeric | *Not specified.* | n=85669, missing=54846, range 0–7.704, mean 0.1958 ± 0.3123 |
| al_ext_aquaregia_g_kg | target | numeric | *Not specified.* | n=85669, missing=85669, range —, mean *Not specified.* ± *Not specified.* |
| al_ext_usda_a1056_mg_kg | target | numeric | *Not specified.* | n=85669, missing=84203, range 0–6748, mean 900.5 ± 781 |
| al_ext_usda_a69_cmolc_kg | target | numeric | *Not specified.* | n=85669, missing=71508, range 0–63.01, mean 2.33 ± 3.517 |
| al_ox_usda_a59_w_pct | target | numeric | *Not specified.* | n=85669, missing=57670, range 0–8.802, mean 0.2591 ± 0.5004 |
| awc_33_1500kPa_usda_c80_w_frac | target | numeric | *Not specified.* | n=85669, missing=69747, range 0–0.784, mean 0.1538 ± 0.0723 |
| b_ext_mel3_mg_kg | target | numeric | *Not specified.* | n=85669, missing=85669, range —, mean *Not specified.* ± *Not specified.* |
| bd_usda_a4_g_cm3 | target | numeric | *Not specified.* | n=85669, missing=36164, range 0.00877–8.102, mean 1.161 ± 0.4158 |
| c_tot_usda_a622_w_pct | target | numeric | *Not specified.* | n=85669, missing=0, range 0–78.45, mean 6.762 ± 13.05 |
| ca_ext_aquaregia_mg_kg | target | numeric | *Not specified.* | n=85669, missing=85669, range —, mean *Not specified.* ± *Not specified.* |
| ca_ext_usda_a1059_mg_kg | target | numeric | *Not specified.* | n=85669, missing=84203, range 3.094–4.472e+04, mean 5392 ± 9073 |
| ca_ext_usda_a722_cmolc_kg | target | numeric | *Not specified.* | n=85669, missing=33064, range 0–410.4, mean 22.08 ± 32.57 |
| caco3_usda_a54_w_pct | target | numeric | *Not specified.* | n=85669, missing=52831, range 8e-05–98.22, mean 6.961 ± 12.44 |
| cec_usda_a723_cmolc_kg | target | numeric | *Not specified.* | n=85669, missing=33069, range 0–584.6, mean 21.41 ± 23.63 |
| cf_usda_c236_w_pct | target | numeric | *Not specified.* | n=85669, missing=30557, range 0–100, mean 8.181 ± 16.59 |
| clay_tot_usda_a334_w_pct | target | numeric | *Not specified.* | n=85669, missing=36285, range 0–96.14, mean 22.88 ± 16.14 |
| cu_ext_usda_a1063_mg_kg | target | numeric | *Not specified.* | n=85669, missing=84203, range 0–77.82, mean 2.529 ± 3.552 |
| ec_usda_a364_ds_m | target | numeric | *Not specified.* | n=85669, missing=54376, range 0–313.1, mean 2.941 ± 12.33 |
| efferv_usda_a479_class | target | categorical | *Not specified.* | n=85669, missing=2701, classes=5, top none (×51856) |
| fe_dith_usda_a66_w_pct | target | numeric | *Not specified.* | n=85669, missing=54843, range 0–28.44, mean 1.25 ± 1.6 |
| fe_ext_aquaregia_g_kg | target | numeric | *Not specified.* | n=85669, missing=85669, range —, mean *Not specified.* ± *Not specified.* |
| fe_ext_usda_a1064_mg_kg | target | numeric | *Not specified.* | n=85669, missing=84203, range 0–2708, mean 136.6 ± 153.2 |
| fe_ox_usda_a60_w_pct | target | numeric | *Not specified.* | n=85669, missing=57671, range 0–22.27, mean 0.4203 ± 0.6243 |
| k_ext_aquaregia_mg_kg | target | numeric | *Not specified.* | n=85669, missing=85669, range —, mean *Not specified.* ± *Not specified.* |
| k_ext_usda_a1065_mg_kg | target | numeric | *Not specified.* | n=85669, missing=84203, range 0–3051, mean 187 ± 193.9 |
| k_ext_usda_a725_cmolc_kg | target | numeric | *Not specified.* | n=85669, missing=33066, range 0–32.33, mean 0.6649 ± 1.036 |
| mg_ext_aquaregia_mg_kg | target | numeric | *Not specified.* | n=85669, missing=85669, range —, mean *Not specified.* ± *Not specified.* |
| mg_ext_usda_a1066_mg_kg | target | numeric | *Not specified.* | n=85669, missing=84203, range 0–5609, mean 485.5 ± 524.4 |
| mg_ext_usda_a724_cmolc_kg | target | numeric | *Not specified.* | n=85669, missing=33064, range 0–172.6, mean 5.425 ± 8.361 |
| mn_ext_aquaregia_mg_kg | target | numeric | *Not specified.* | n=85669, missing=85669, range —, mean *Not specified.* ± *Not specified.* |
| mn_ext_usda_a1067_mg_kg | target | numeric | *Not specified.* | n=85669, missing=84203, range 0–544.2, mean 74.21 ± 79.08 |
| mn_ext_usda_a70_mg_kg | target | numeric | *Not specified.* | n=85669, missing=71511, range 0–9787, mean 14.39 ± 111.1 |
| n_tot_usda_a623_w_pct | target | numeric | *Not specified.* | n=85669, missing=1, range 0–41.9, mean 0.347 ± 0.6337 |
| na_ext_aquaregia_mg_kg | target | numeric | *Not specified.* | n=85669, missing=85669, range —, mean *Not specified.* ± *Not specified.* |
| na_ext_usda_a1068_mg_kg | target | numeric | *Not specified.* | n=85669, missing=84203, range 0–1.521e+04, mean 187.4 ± 779.3 |
| na_ext_usda_a726_cmolc_kg | target | numeric | *Not specified.* | n=85669, missing=33066, range 0–868.4, mean 3.913 ± 23.38 |
| oc_usda_c729_w_pct | target | numeric | *Not specified.* | n=85669, missing=0, range 0–78.45, mean 6.434 ± 13.12 |
| p_ext_aquaregia_mg_kg | target | numeric | *Not specified.* | n=85669, missing=85669, range —, mean *Not specified.* ± *Not specified.* |
| p_ext_usda_a1070_mg_kg | target | numeric | *Not specified.* | n=85669, missing=60267, range 0–2.443e+04, mean 31.74 ± 161.6 |
| p_ext_usda_a270_mg_kg | target | numeric | *Not specified.* | n=85669, missing=78555, range 0–1437, mean 20.12 ± 45.8 |
| p_ext_usda_a274_mg_kg | target | numeric | *Not specified.* | n=85669, missing=70446, range 0–686.3, mean 13.79 ± 21.94 |
| ph_cacl2_usda_a481_index | target | numeric | *Not specified.* | n=85669, missing=33413, range 2.14–10.68, mean 5.897 ± 1.378 |
| ph_h2o_usda_a268_index | target | numeric | *Not specified.* | n=85669, missing=33491, range 1.97–10.7, mean 6.4 ± 1.314 |
| s_ext_mel3_mg_kg | target | numeric | *Not specified.* | n=85669, missing=85669, range —, mean *Not specified.* ± *Not specified.* |
| s_tot_usda_a624_w_pct | target | numeric | *Not specified.* | n=85669, missing=3, range 0–25.24, mean 0.1636 ± 0.9745 |
| sand_tot_usda_c60_w_pct | target | numeric | *Not specified.* | n=85669, missing=36276, range 0.1–100, mean 38.06 ± 28.98 |
| silt_tot_usda_c62_w_pct | target | numeric | *Not specified.* | n=85669, missing=36275, range 0–94.5, mean 39.06 ± 20.37 |
| wr_10kPa_usda_a414_w_pct | target | numeric | *Not specified.* | n=85669, missing=82636, range 0.6781–540, mean 31.96 ± 27.89 |
| wr_1500kPa_usda_a417_w_pct | target | numeric | *Not specified.* | n=85669, missing=45973, range 0.02004–244.2, mean 14.74 ± 16.31 |
| wr_33kPa_usda_a415_w_pct | target | numeric | *Not specified.* | n=85669, missing=67408, range 0.2564–2125, mean 26.8 ± 28.55 |
| zn_ext_usda_a1073_mg_kg | target | numeric | *Not specified.* | n=85669, missing=84203, range 0–314.7, mean 2.345 ± 9.097 |
| ID_sample | metadata | categorical | *Not specified.* | n=85669, missing=0, classes=85669, top 28a0c9c0d533319c0bf38f2abb3eca72 (×1) |
| SpectralRep | metadata | numeric | *Not specified.* | n=85669, missing=0, range 1–1, mean 1 ± 0 |
| dataset | metadata | categorical | *Not specified.* | n=85669, missing=0, classes=1, top OSSL snapshot v1.2 (×85669) |
| collection_name | metadata | categorical | *Not specified.* | n=85669, missing=0, classes=1, top ossl_visnir (×85669) |
| dataset_code | metadata | categorical | *Not specified.* | n=85669, missing=0, classes=1, top KSSL.SSL (×85669) |
| dataset_title | metadata | categorical | *Not specified.* | n=85669, missing=0, classes=1, top Kellogg Soil Survey Laboratory database (×85669) |
| dataset_owner | metadata | categorical | *Not specified.* | n=85669, missing=0, classes=1, top USDA, Soil and Plant Science Division, National Soil Survey Center (×85669) |
| dataset_slug | metadata | categorical | *Not specified.* | n=85669, missing=0, classes=1, top KSSL.SSL (×85669) |
| task_type | metadata | categorical | *Not specified.* | n=85669, missing=0, classes=1, top regression (×85669) |
| trait_header | metadata | categorical | *Not specified.* | n=85669, missing=0, classes=1, top oc_usda_c729_w_pct (×85669) |
| trait_header_original | metadata | categorical | *Not specified.* | n=85669, missing=0, classes=1, top oc_usda.c729_w.pct (×85669) |
| spectral_kind | metadata | categorical | *Not specified.* | n=85669, missing=0, classes=1, top visnir (×85669) |
| scan_local_id | metadata | categorical | *Not specified.* | n=85669, missing=0, classes=85669, top 100533XS (×1) |
| scan_lab | metadata | categorical | *Not specified.* | n=85669, missing=85669, classes=0, — |
| scan_model_name | metadata | categorical | *Not specified.* | n=85669, missing=65922, classes=1, top ASD Labspec 2500 (×19747) |
| scan_model_code | metadata | categorical | *Not specified.* | n=85669, missing=65922, classes=1, top ASD_Labspec_2500 (×19747) |
| scan_optics | metadata | categorical | *Not specified.* | n=85669, missing=65922, classes=1, top ASD MugLight (×19747) |
| scan_preparation | metadata | categorical | *Not specified.* | n=85669, missing=65922, classes=1, top Sieved <2 mm (×19747) |
| country_iso3166 | metadata | categorical | *Not specified.* | n=85669, missing=0, classes=1, top USA (×85669) |
| upper_depth_cm | metadata | numeric | *Not specified.* | n=85669, missing=415, range 0–1148, mean 33.25 ± 44.19 |
| lower_depth_cm | metadata | numeric | *Not specified.* | n=85669, missing=3010, range 0–1219, mean 56.24 ± 54.82 |
| texture_class | metadata | categorical | *Not specified.* | n=85669, missing=52368, classes=992, top Silt loam (×4675) |
| pedon_taxa | metadata | categorical | *Not specified.* | n=85669, missing=49742, classes=3354, top Mixed, thermic Lamellic Ustipsamment (×256) |
| horizon_designation | metadata | categorical | *Not specified.* | n=85669, missing=17549, classes=2752, top A (×5969) |
| raw_label | metadata | categorical | *Not specified.* | n=85669, missing=0, classes=15326, top 0.1 (×392) |
| reference_value | metadata | numeric | *Not specified.* | n=85669, missing=0, range 0–78.45, mean 6.434 ± 13.12 |
| class_index | metadata | categorical | *Not specified.* | n=85669, missing=85669, classes=0, — |
| class_label | metadata | categorical | *Not specified.* | n=85669, missing=85669, classes=0, — |
| feature_count_per_dimension | metadata | numeric | *Not specified.* | n=85669, missing=0, range 1076–1076, mean 1076 ± 0 |
| dimensions | metadata | categorical | *Not specified.* | n=85669, missing=0, classes=1, top 1D (×85669) |
| wavelength_note | metadata | categorical | *Not specified.* | n=85669, missing=0, classes=1, top ossl_visnir_350_2500_nm_step_2 (×85669) |
| active_status | metadata | categorical | *Not specified.* | n=85669, missing=0, classes=1, top active (×85669) |
| replaces_dataset_id | metadata | categorical | *Not specified.* | n=85669, missing=0, classes=1, top ossl_soil_clay_tot_usda_a334_w_pct_kellogg_nirs_ossl \| ossl_soil_oc_usda_c729_w_pct_kellogg_nirs_ossl \| ossl_soil_ph_h2o_usda_a268_index_kellogg_nirs_ossl (×85669) |
| site_id | metadata | identifier | *Not specified.* | *Not specified.* |
| longitude | metadata | numeric | *Not specified.* | n=85669, missing=47325, range -173.2–-64.76, mean -101.3 ± 18.5 |
| latitude | metadata | numeric | *Not specified.* | n=85669, missing=47325, range 17.95–71.32, mean 41.31 ± 6.984 |
| campaign_date_begin | metadata | datetime | *Not specified.* | *Not specified.* |
| campaign_date_end | metadata | datetime | *Not specified.* | *Not specified.* |
| location_error_m | metadata | numeric | *Not specified.* | n=85669, missing=47325, range 30–30, mean 30 ± 0 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- **original** (documented, not applied): all: 85669

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- *Not specified.* — kind `url`, access `open`, license *Not specified.*: `https://storage.googleapis.com/soilspec4gg-public/ossl_soillab_L1_v1.2.csv.gz`
- *Not specified.* — kind `url`, access `open`, license *Not specified.*: `https://storage.googleapis.com/soilspec4gg-public/ossl_visnir_L0_v1.2.csv.gz`
- *Not specified.* — kind `url`, access `open`, license *Not specified.*: `https://storage.googleapis.com/soilspec4gg-public/ossl_soilsite_L0_v1.2.csv.gz`
- standardization script (maintainer-only) — kind `script`, access `manual`, license *Not specified.*: `source_to_standard.py`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Curation identity contract: Sample identifier declared in M
- **Curated views:** M: 9 fields, Y: 43 fields, measurements: 1 fields, passport: 49 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Research and benchmarking; private use only.
- **Access policy:** Manual download / private-use-only per source.

### Related publications

- *No related publication.*

## Distribution

- **License:** LicenseRef-not-cleared
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** Recovered from local initial-source exports; rights not cleared for redistribution.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.2.0 | **schema/protocol:** 2.0
- **Content hash:** `53fbc1a0884931b3ee53ae45349a47d2c4320c100945693688e7265c34412572`
- **Processing hash:** `cc103e700b0eda0e4ca79758d6f9f237548343055c793774c829c4971ccdc01e` | **metadata hash:** `0071bf2be9d6dcb7c4336dce1b0a24a8400f6727e9e40a8755da0b4b133c18ca`
