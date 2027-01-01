# Datasheet — OSSL v1.3 — CAF

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** MIR · Soil science. 1 spectral block(s) in the reviewed conversion of S0109. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0109, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; 1578 sample(s), 1578 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | S0109 | *Not specified.* | MIR | 600–4000 cm-1 | 1578 | 1701 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| id.layer_local_c | metadata | text | *Not specified.* | *Not specified.* |
| c.tot_usda.a622_w.pct | target | numeric | % (m/m) | n=1578, missing=16, range —, mean *Not specified.* ± *Not specified.* |
| n.tot_usda.a623_w.pct | target | numeric | % (m/m) | n=1578, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| ph.h2o_usda.a268_index | target | numeric | pH | n=1578, missing=1095, range —, mean *Not specified.* ± *Not specified.* |
| clay.tot_usda.a334_w.pct | target | numeric | % (m/m) | n=1578, missing=1067, range —, mean *Not specified.* ± *Not specified.* |
| silt.tot_usda.c62_w.pct | target | numeric | % (m/m) | n=1578, missing=1114, range —, mean *Not specified.* ± *Not specified.* |
| sand.tot_usda.c60_w.pct | target | numeric | % (m/m) | n=1578, missing=1114, range —, mean *Not specified.* ± *Not specified.* |
| al.ext_aquaregia_g.kg | target | numeric | g/kg | n=1578, missing=1085, range —, mean *Not specified.* ± *Not specified.* |
| fe.ext_aquaregia_g.kg | target | numeric | g/kg | n=1578, missing=1085, range —, mean *Not specified.* ± *Not specified.* |
| ca.ext_aquaregia_mg.kg | target | numeric | mg/kg | n=1578, missing=1085, range —, mean *Not specified.* ± *Not specified.* |
| mg.ext_aquaregia_mg.kg | target | numeric | mg/kg | n=1578, missing=1085, range —, mean *Not specified.* ± *Not specified.* |
| k.ext_aquaregia_mg.kg | target | numeric | mg/kg | n=1578, missing=1085, range —, mean *Not specified.* ± *Not specified.* |
| mn.ext_aquaregia_mg.kg | target | numeric | mg/kg | n=1578, missing=1085, range —, mean *Not specified.* ± *Not specified.* |
| na.ext_aquaregia_mg.kg | target | numeric | mg/kg | n=1578, missing=1085, range —, mean *Not specified.* ± *Not specified.* |
| p.ext_aquaregia_mg.kg | target | numeric | mg/kg | n=1578, missing=1085, range —, mean *Not specified.* ± *Not specified.* |
| dataset.code_ascii_txt | metadata | text | *Not specified.* | *Not specified.* |
| id.layer_uuid_txt | metadata | text | *Not specified.* | *Not specified.* |
| id.loc_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| loc.country_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| loc.country_src_code | metadata | text | *Not specified.* | *Not specified.* |
| loc.province_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| loc.subdiv.name_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| loc.subdiv.type_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| observation.date_src_yyyy.mm.dd | metadata | text | *Not specified.* | *Not specified.* |
| layer.upper.depth_usda_cm | metadata | text | *Not specified.* | *Not specified.* |
| layer.lower.depth_usda_cm | metadata | text | *Not specified.* | *Not specified.* |
| longitude.point_wgs84_dd | metadata | text | *Not specified.* | *Not specified.* |
| latitude.point_wgs84_dd | metadata | text | *Not specified.* | *Not specified.* |
| location.point.error_any_m | metadata | text | *Not specified.* | *Not specified.* |
| site.alt_src_m | metadata | text | *Not specified.* | *Not specified.* |
| site.land.use_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| site.crop_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| site.forest_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| layer.sequence_usda_uint16 | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- OSSL v1.3 — CAF — kind `url`, access `manual`, license *Not specified.*: `https://docs.soilspectroscopy.org/datasets/CAF.html`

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
- **Processing hash:** `f7554e1df623082574e0714bac715411563f4b0e3d3866eea85da223d755132c` | **metadata hash:** `27e3053c38d76e8b5587378d1f526cfd99bc74a69729c0655636a58fe9aad6a0`
