# Datasheet — OSSL v1.3 — KSSL (MIR)

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** MIR · Soil science. 13 spectral block(s) in the reviewed conversion of S0112. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0112, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 61502 sample(s), 61502 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | chunk_1 | *Not specified.* | MIR | 600–4000 cm-1 | 5000 | 1701 |
| X2 | chunk_2 | *Not specified.* | MIR | 600–4000 cm-1 | 5000 | 1701 |
| X3 | chunk_3 | *Not specified.* | MIR | 600–4000 cm-1 | 5000 | 1701 |
| X4 | chunk_4 | *Not specified.* | MIR | 600–4000 cm-1 | 5000 | 1701 |
| X5 | chunk_5 | *Not specified.* | MIR | 600–4000 cm-1 | 5000 | 1701 |
| X6 | chunk_6 | *Not specified.* | MIR | 600–4000 cm-1 | 5000 | 1701 |
| X7 | chunk_7 | *Not specified.* | MIR | 600–4000 cm-1 | 5000 | 1701 |
| X8 | chunk_8 | *Not specified.* | MIR | 600–4000 cm-1 | 5000 | 1701 |
| X9 | chunk_9 | *Not specified.* | MIR | 600–4000 cm-1 | 5000 | 1701 |
| X10 | chunk_10 | *Not specified.* | MIR | 600–4000 cm-1 | 5000 | 1701 |
| X11 | chunk_11 | *Not specified.* | MIR | 600–4000 cm-1 | 5000 | 1701 |
| X12 | chunk_12 | *Not specified.* | MIR | 600–4000 cm-1 | 5000 | 1701 |
| X13 | chunk_13 | *Not specified.* | MIR | 600–4000 cm-1 | 1502 | 1701 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| id.scan_local_c | metadata | text | *Not specified.* | *Not specified.* |
| id.sample_local_c | metadata | text | *Not specified.* | *Not specified.* |
| id.layer_local_c | metadata | text | *Not specified.* | *Not specified.* |
| layer.upper.depth_usda_cm | metadata | numeric | *Not specified.* | *Not specified.* |
| layer.lower.depth_usda_cm | metadata | numeric | *Not specified.* | *Not specified.* |
| acidity_usda.a795_cmolc.kg | target | numeric | cmolc/kg | *Not specified.* |
| aggstb_usda.a1_w.pct | target | numeric | % | *Not specified.* |
| al.dith_usda.a65_w.pct | target | numeric | % | *Not specified.* |
| al.ext_usda.a1056_mg.kg | target | numeric | mg/kg | *Not specified.* |
| al.ext_usda.a69_cmolc.kg | target | numeric | cmolc/kg | *Not specified.* |
| al.ox_usda.a59_w.pct | target | numeric | % | *Not specified.* |
| awc.33.1500kPa_usda.c80_w.frac | metadata | numeric | *Not specified.* | *Not specified.* |
| bd_usda.a21_g.cm3 | target | numeric | g/cm3 | *Not specified.* |
| bd_usda.a4_g.cm3 | target | numeric | g/cm3 | *Not specified.* |
| c.tot_usda.a622_w.pct | target | numeric | % | *Not specified.* |
| ca.ext_usda.a1059_mg.kg | target | numeric | mg/kg | *Not specified.* |
| ca.ext_usda.a722_cmolc.kg | target | numeric | cmolc/kg | *Not specified.* |
| caco3_usda.a54_w.pct | target | numeric | % | *Not specified.* |
| cec_usda.a723_cmolc.kg | target | numeric | cmolc/kg | *Not specified.* |
| cf_usda.c236_w.pct | metadata | numeric | *Not specified.* | *Not specified.* |
| clay.tot_usda.a334_w.pct | target | numeric | % | *Not specified.* |
| cu.ext_usda.a1063_mg.kg | target | numeric | mg/kg | *Not specified.* |
| ec_usda.a364_ds.m | target | numeric | dS/m | *Not specified.* |
| fe.dith_usda.a66_w.pct | target | numeric | % | *Not specified.* |
| fe.ext_usda.a1064_mg.kg | target | numeric | mg/kg | *Not specified.* |
| fe.ox_usda.a60_w.pct | target | numeric | % | *Not specified.* |
| k.ext_usda.a1065_mg.kg | target | numeric | mg/kg | *Not specified.* |
| k.ext_usda.a725_cmolc.kg | target | numeric | cmolc/kg | *Not specified.* |
| mg.ext_usda.a1066_mg.kg | target | numeric | mg/kg | *Not specified.* |
| mg.ext_usda.a724_cmolc.kg | target | numeric | cmolc/kg | *Not specified.* |
| mn.ext_usda.a1067_mg.kg | target | numeric | mg/kg | *Not specified.* |
| mn.ext_usda.a70_mg.kg | target | numeric | mg/kg | *Not specified.* |
| n.tot_usda.a623_w.pct | target | numeric | % | *Not specified.* |
| na.ext_usda.a1068_mg.kg | target | numeric | mg/kg | *Not specified.* |
| na.ext_usda.a726_cmolc.kg | target | numeric | cmolc/kg | *Not specified.* |
| oc_usda.c1059_w.pct | metadata | numeric | *Not specified.* | *Not specified.* |
| oc_usda.c729_w.pct | metadata | numeric | *Not specified.* | *Not specified.* |
| p.ext_usda.a1070_mg.kg | target | numeric | mg/kg | *Not specified.* |
| p.ext_usda.a270_mg.kg | target | numeric | mg/kg | *Not specified.* |
| p.ext_usda.a274_mg.kg | target | numeric | mg/kg | *Not specified.* |
| p.ext_usda.a652_mg.kg | target | numeric | mg/kg | *Not specified.* |
| ph.cacl2_usda.a477_index | target | numeric | index | *Not specified.* |
| ph.cacl2_usda.a481_index | target | numeric | index | *Not specified.* |
| ph.h2o_usda.a268_index | target | numeric | index | *Not specified.* |
| s.tot_usda.a624_w.pct | target | numeric | % | *Not specified.* |
| sand.tot_usda.c405_w.pct | metadata | numeric | *Not specified.* | *Not specified.* |
| sand.tot_usda.c60_w.pct | metadata | numeric | *Not specified.* | *Not specified.* |
| silt.tot_usda.c407_w.pct | metadata | numeric | *Not specified.* | *Not specified.* |
| silt.tot_usda.c62_w.pct | metadata | numeric | *Not specified.* | *Not specified.* |
| wr.10kPa_usda.a414_w.pct | target | numeric | % | *Not specified.* |
| wr.10kPa_usda.a8_w.pct | target | numeric | % | *Not specified.* |
| wr.1500kPa_usda.a417_w.pct | target | numeric | % | *Not specified.* |
| wr.33kPa_usda.a415_w.pct | target | numeric | % | *Not specified.* |
| wr.33kPa_usda.a9_w.pct | target | numeric | % | *Not specified.* |
| zn.ext_usda.a1073_mg.kg | target | numeric | mg/kg | *Not specified.* |
| efferv_usda.a479_class | target | categorical | *Not specified.* | *Not specified.* |
| site_group | metadata | numeric | *Not specified.* | *Not specified.* |
| lab_match | metadata | numeric | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- OSSL v1.3 — KSSL (MIR) — kind `url`, access `manual`, license *Not specified.*: `https://docs.soilspectroscopy.org/datasets/KSSL.html`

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
- **Processing hash:** `a43a8fc287bba0f418349ca3b8c26c78c4cf3ea6bbf0ce29510b9445a4cfcd5b` | **metadata hash:** `e4cbdf395d666c1450198f787acad516eb42e253299ee9ae615c36e8d194bfc1`
