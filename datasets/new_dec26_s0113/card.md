# Datasheet — OSSL v1.3 — NEON

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** MIR · Soil science. 1 spectral block(s) in the reviewed conversion of S0113. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0113, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 361 sample(s), 665 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | X | *Not specified.* | MIR | 600–4000 cm-1 | 665 | 1701 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| id.scan.lab_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| id.scan_local_c | metadata | text | *Not specified.* | *Not specified.* |
| id.layer_local_c | metadata | text | *Not specified.* | *Not specified.* |
| dataset.code_ascii_txt | metadata | text | *Not specified.* | *Not specified.* |
| id.layer_uuid_txt | metadata | text | *Not specified.* | *Not specified.* |
| id.biogeo_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| site.domain_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| site.id_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| site.pit_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| observation.date_src_yyyy.mm.dd | metadata | text | *Not specified.* | *Not specified.* |
| site.pit.name_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| pedon.horizon_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| layer.upper.depth_usda_cm | metadata | text | *Not specified.* | *Not specified.* |
| layer.lower.depth_usda_cm | metadata | text | *Not specified.* | *Not specified.* |
| c.tot_usda.a622_w.pct | target | numeric | % | n=665, missing=28, range 0.02–55.51, mean 3.981 ± 9.007 |
| n.tot_usda.a623_w.pct | target | numeric | % | n=665, missing=77, range 0.01–1.82, mean 0.1994 ± 0.3247 |
| s.tot_usda.a624_w.pct | target | numeric | % | n=665, missing=294, range 0.01–2.01, mean 0.04841 ± 0.1562 |
| oc_usda.c729_w.pct | target | numeric | % | n=665, missing=28, range 0–55.5, mean 3.527 ± 9.072 |
| ph.h2o_usda.a268_index | target | numeric | index | n=665, missing=30, range 3.1–8.7, mean 5.708 ± 1.507 |
| ph.cacl2_usda.a481_index | target | numeric | index | n=665, missing=30, range 3.8–9.2, mean 6.387 ± 1.407 |
| ec_usda.a364_ds.m | target | numeric | dS/m | n=665, missing=32, range 0.01–7.7, mean 0.4134 ± 1.082 |
| caco3_usda.a54_w.pct | target | numeric | % | n=665, missing=28, range 0–68, mean 3.761 ± 10.14 |
| ca.ext_usda.a722_cmolc.kg | target | numeric | cmolc/kg | n=665, missing=28, range 0–142, mean 16.5 ± 21.6 |
| k.ext_usda.a725_cmolc.kg | target | numeric | cmolc/kg | n=665, missing=28, range 0–4.3, mean 0.4549 ± 0.6675 |
| mg.ext_usda.a724_cmolc.kg | target | numeric | cmolc/kg | n=665, missing=28, range 0–70.7, mean 3.638 ± 6.226 |
| na.ext_usda.a726_cmolc.kg | target | numeric | cmolc/kg | n=665, missing=28, range 0–36.4, mean 0.83 ± 3.725 |
| cec_usda.a723_cmolc.kg | target | numeric | cmolc/kg | n=665, missing=28, range 0–100.3, mean 16.04 ± 16.19 |
| al.ext_usda.a69_cmolc.kg | target | numeric | cmolc/kg | n=665, missing=333, range 0–11.8, mean 2.141 ± 2.53 |
| cf_usda.c232_w.pct | target | numeric | % | n=665, missing=28, range 0–36.8, mean 5.342 ± 6.872 |
| cf_usda.c235_w.pct | target | numeric | % | n=665, missing=28, range 0–72.8, mean 6.167 ± 10.7 |
| sand.tot_usda.c60_w.pct | target | numeric | % | n=665, missing=50, range 1.6–97.6, mean 51.51 ± 27.86 |
| silt.tot_usda.c62_w.pct | target | numeric | % | n=665, missing=50, range 1.3–78.8, mean 30.74 ± 17.65 |
| clay.tot_usda.a334_w.pct | target | numeric | % | n=665, missing=50, range 0–60.3, mean 17.75 ± 14.4 |
| bd_usda.a4_g.cm3 | target | numeric | g/cm3 | n=665, missing=40, range 0.0264–2.271, mean 1.235 ± 0.42 |
| layer_match | metadata | numeric | *Not specified.* | *Not specified.* |
| group_id | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- OSSL v1.3 — NEON — kind `url`, access `manual`, license *Not specified.*: `https://docs.soilspectroscopy.org/datasets/NEON.html`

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
- **Processing hash:** `2e36c00db5295d2332f98238caaebf10c0eca9922e31c3920a2b15dbfa6c41e5` | **metadata hash:** `96a70e7d3ab16d042b1724d614ea87de0f1221175df5d1ac2958f8f329b7d728`
