# Datasheet — OSSL v1.3 — WS_SWIND

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** MIR · Soil science. 1 spectral block(s) in the reviewed conversion of S0115. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0115, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 182 sample(s), 182 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | WS_SWIND | Tensor 27 | MIR | 600–4000 cm-1 | 182 | 1701 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| id.layer_local_c | metadata | categorical | *Not specified.* | n=182, missing=0, classes=182, — |
| scan.id_local_c | metadata | categorical | *Not specified.* | n=182, missing=0, classes=182, — |
| dataset.code_ascii_txt | metadata | categorical | *Not specified.* | n=182, missing=0, classes=1, — |
| id.layer_uuid_txt | metadata | categorical | *Not specified.* | n=182, missing=0, classes=1, — |
| site.id_src_txt | metadata | categorical | *Not specified.* | n=182, missing=0, classes=10, — |
| site.pit_src_txt | metadata | categorical | *Not specified.* | n=182, missing=0, classes=9, — |
| layer.upper.depth_usda_cm | metadata | numeric | cm | n=182, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| layer.lower.depth_usda_cm | metadata | numeric | cm | n=182, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| lab_match | metadata | categorical | *Not specified.* | n=182, missing=0, classes=1, — |
| bd_iso.11272_g.cm3 | target | numeric | g.cm3 | n=182, missing=0, range 1.1–1.75, mean 1.436 ± 0.1292 |
| c.tot_iso.10694_w.pct | target | numeric | w.pct | n=182, missing=0, range 0.37–4.95, mean 1.6 ± 0.9557 |
| oc_iso.10694_w.pct | target | numeric | w.pct | n=182, missing=0, range 0.36–5.03, mean 1.32 ± 0.689 |
| n.tot_iso.13878_w.pct | target | numeric | w.pct | n=182, missing=0, range 0.04–0.31, mean 0.1152 ± 0.05756 |
| ph.cacl2_iso.10390_index | metadata | numeric | index | n=182, missing=9, range —, mean *Not specified.* ± *Not specified.* |
| ec_iso.11265_ds.m | metadata | numeric | ds.m | n=182, missing=19, range —, mean *Not specified.* ± *Not specified.* |
| cec_iso.11260_cmolc.kg | metadata | numeric | cmolc.kg | n=182, missing=9, range —, mean *Not specified.* ± *Not specified.* |
| clay.tot_iso.11277_w.pct | metadata | numeric | w.pct | n=182, missing=9, range —, mean *Not specified.* ± *Not specified.* |
| silt.tot_iso.11278_w.pct | metadata | numeric | w.pct | n=182, missing=9, range —, mean *Not specified.* ± *Not specified.* |
| sand.tot_iso.11279_w.pct | metadata | numeric | w.pct | n=182, missing=9, range —, mean *Not specified.* ± *Not specified.* |
| fe.ext_usda.a1064_mg.kg | metadata | numeric | mg.kg | n=182, missing=9, range —, mean *Not specified.* ± *Not specified.* |
| al.ext_usda.a1056_mg.kg | metadata | numeric | mg.kg | n=182, missing=9, range —, mean *Not specified.* ± *Not specified.* |
| k.ext_usda.a1065_mg.kg | metadata | numeric | mg.kg | n=182, missing=9, range —, mean *Not specified.* ± *Not specified.* |
| na.ext_usda.a1068_mg.kg | metadata | numeric | mg.kg | n=182, missing=9, range —, mean *Not specified.* ± *Not specified.* |
| ca.ext_usda.a1059_mg.kg | metadata | numeric | mg.kg | n=182, missing=9, range —, mean *Not specified.* ± *Not specified.* |
| p.ext_usda.a1070_mg.kg | metadata | numeric | mg.kg | n=182, missing=48, range —, mean *Not specified.* ± *Not specified.* |
| mg.ext_usda.a1066_mg.kg | metadata | numeric | mg.kg | n=182, missing=9, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- OSSL v1.3 — WS_SWIND — kind `url`, access `open`, license *Not specified.*: `https://docs.soilspectroscopy.org/datasets/WS_SWIND.html`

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
- **Processing hash:** `9ada7514826e124b3ab1c8c5cc877d6b3a9e7a6dfcd3c5668c291172aae7d533` | **metadata hash:** `705170b8d9e42bd69302690ce6b19657fe464e7e6b333b09b7f80de58493bc33`
