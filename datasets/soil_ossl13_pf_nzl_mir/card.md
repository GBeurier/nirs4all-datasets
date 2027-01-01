# Datasheet — OSSL v1.3 — PF_NZL

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** MIR · Soil science. 1 spectral block(s) in the reviewed conversion of S0114. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0114, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 775 sample(s), 775 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | PF_NZL | Invenio-S FT-IR | MIR | 600–4000 cm-1 | 775 | 1701 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| id.layer_local_c | metadata | categorical | *Not specified.* | *Not specified.* |
| id.sample_local_c | metadata | categorical | *Not specified.* | *Not specified.* |
| dataset.code_ascii_txt | metadata | categorical | *Not specified.* | *Not specified.* |
| id.layer_uuid_txt | metadata | categorical | *Not specified.* | *Not specified.* |
| id.trial_src_txt | metadata | categorical | *Not specified.* | *Not specified.* |
| id.period_src_txt | metadata | categorical | *Not specified.* | *Not specified.* |
| id.site_src_txt | metadata | categorical | *Not specified.* | *Not specified.* |
| layer.upper.depth_usda_cm | metadata | numeric | cm | *Not specified.* |
| layer.lower.depth_usda_cm | metadata | numeric | cm | *Not specified.* |
| latitude.point_wgs84_dd | metadata | numeric | degree | *Not specified.* |
| longitude.point_wgs84_dd | metadata | numeric | degree | *Not specified.* |
| observation.date_src_yyyy.mm.dd | metadata | categorical | *Not specified.* | *Not specified.* |
| site.altitude_src_m | metadata | numeric | m | *Not specified.* |
| site.slope_src_deg | metadata | numeric | degree | *Not specified.* |
| site.aspect_src_deg | metadata | numeric | degree | *Not specified.* |
| layer.texture_usda_txt | metadata | categorical | *Not specified.* | *Not specified.* |
| site.species_src_txt | metadata | categorical | *Not specified.* | *Not specified.* |
| id.site.name_src_txt | metadata | categorical | *Not specified.* | *Not specified.* |
| site.physiography_src_txt | metadata | categorical | *Not specified.* | *Not specified.* |
| site.slope.shape_src_txt | metadata | categorical | *Not specified.* | *Not specified.* |
| id.treatment_src_txt | metadata | categorical | *Not specified.* | *Not specified.* |
| lab_match | metadata | categorical | *Not specified.* | *Not specified.* |
| clay.tot_usda.a334_w.pct | target | numeric | w.pct | n=775, missing=639, range 3–100, mean 41.88 ± 27.64 |
| sand.tot_usda.c60_w.pct | target | numeric | w.pct | n=775, missing=639, range 0–79, mean 37.93 ± 19.61 |
| silt.tot_usda.c62_w.pct | target | numeric | w.pct | n=775, missing=639, range 0–61, mean 20.14 ± 15.33 |
| bd_usda.a4_g.cm3 | target | numeric | g.cm3 | n=775, missing=297, range 0.2398–1.694, mean 0.9089 ± 0.3033 |
| wr.10kPa_usda.a414_w.pct | target | numeric | w.pct | n=775, missing=744, range 10.85–143.3, mean 46.19 ± 27.64 |
| wr.1500kPa_usda.a417_w.pct | target | numeric | w.pct | n=775, missing=744, range 1.6–62.65, mean 20.17 ± 13.37 |
| c.tot_usda.a622_w.pct | target | numeric | w.pct | n=775, missing=1, range 0.03187–21.56, mean 3.13 ± 2.268 |
| n.tot_usda.a623_w.pct | target | numeric | w.pct | n=775, missing=3, range 0.001161–1.153, mean 0.2055 ± 0.1441 |
| p.ext_usda.a274_mg.kg | target | numeric | mg.kg | n=775, missing=648, range 0–29.07, mean 4.348 ± 4.965 |
| p.ext_usda.a270_mg.kg | target | numeric | mg.kg | n=775, missing=648, range 0.9744–328.4, mean 14.93 ± 32.09 |
| cec_usda.a723_cmolc.kg | target | numeric | cmolc.kg | n=775, missing=491, range 0.5113–71.62, mean 16.07 ± 10.05 |
| ca.ext_usda.a722_cmolc.kg | target | numeric | cmolc.kg | n=775, missing=491, range 0–29.03, mean 2.263 ± 3.629 |
| mg.ext_usda.a724_cmolc.kg | target | numeric | cmolc.kg | n=775, missing=491, range 0.01099–32.38, mean 1.172 ± 3.451 |
| k.ext_usda.a725_cmolc.kg | target | numeric | cmolc.kg | n=775, missing=491, range 0–1.299, mean 0.2856 ± 0.2528 |
| na.ext_usda.a726_cmolc.kg | target | numeric | cmolc.kg | n=775, missing=491, range 0–1.636, mean 0.259 ± 0.2192 |
| ph.h2o_usda.a268_index | target | numeric | index | n=775, missing=216, range 3.4–6.689, mean 4.989 ± 0.5241 |
| b.ext_mel3_mg.kg | target | numeric | mg.kg | n=775, missing=331, range 0.03229–1.203, mean 0.2532 ± 0.1733 |
| al.ext_usda.a1056_mg.kg | target | numeric | mg.kg | n=775, missing=216, range 33.22–4953, mean 1444 ± 643.5 |
| na.ext_usda.a1068_mg.kg | target | numeric | mg.kg | n=775, missing=216, range 2.532–280.3, mean 34.96 ± 26.61 |
| mg.ext_usda.a1066_mg.kg | target | numeric | mg.kg | n=775, missing=216, range 1.384–2380, mean 90.19 ± 203.5 |
| p.ext_usda.a652_mg.kg | target | numeric | mg.kg | n=775, missing=219, range 0.1084–376.2, mean 18.82 ± 27.87 |
| k.ext_usda.a1065_mg.kg | target | numeric | mg.kg | n=775, missing=216, range 4.901–1362, mean 84.64 ± 85.99 |
| ca.ext_usda.a1059_mg.kg | target | numeric | mg.kg | n=775, missing=216, range 5.147–7908, mean 311.4 ± 568.2 |
| mn.ext_usda.a1067_mg.kg | target | numeric | mg.kg | n=775, missing=217, range 0.05796–336.9, mean 21.42 ± 39.93 |
| fe.ext_usda.a1064_mg.kg | target | numeric | mg.kg | n=775, missing=216, range 10.12–668.3, mean 166.8 ± 121 |
| cu.ext_usda.a1063_mg.kg | target | numeric | mg.kg | n=775, missing=218, range 0.04081–32.81, mean 1.485 ± 2.388 |
| zn.ext_usda.a1073_mg.kg | target | numeric | mg.kg | n=775, missing=228, range 0.08729–9.214, mean 1.653 ± 1.319 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- OSSL v1.3 — PF_NZL — kind `url`, access `open`, license *Not specified.*: `https://docs.soilspectroscopy.org/datasets/PF_NZL.html`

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
- **Processing hash:** `211f0e482a9c214968be1cdf8c0c54ec57b30241399b7dae0f1245127a0facc6` | **metadata hash:** `9a75d84b4bcdbc14c058a20fc2c7c2c933e374ef84ec944a816870411b593ebb`
