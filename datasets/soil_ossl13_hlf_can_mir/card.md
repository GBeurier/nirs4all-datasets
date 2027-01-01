# Datasheet — OSSL v1.3 — HLF_CAN

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** MIR · Soil science. 1 spectral block(s) in the reviewed conversion of S0111. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0111, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 271 sample(s), 271 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | HLF_CAN | Tensor 27 | MIR | 600–4000 cm-1 | 271 | 1701 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| id.layer_local_c | metadata | categorical | *Not specified.* | n=271, missing=0, classes=271, — |
| dataset.code_ascii_txt | metadata | categorical | *Not specified.* | n=271, missing=0, classes=1, — |
| id.layer_uuid_txt | metadata | categorical | *Not specified.* | n=271, missing=12, classes=259, — |
| longitude.point_wgs84_dd | metadata | numeric | degree | n=271, missing=12, range —, mean *Not specified.* ± *Not specified.* |
| latitude.point_wgs84_dd | metadata | numeric | degree | n=271, missing=12, range —, mean *Not specified.* ± *Not specified.* |
| id.dataset.site_ascii_txt | metadata | categorical | *Not specified.* | n=271, missing=12, classes=93, — |
| layer.upper.depth_usda_cm | metadata | numeric | cm | n=271, missing=12, range —, mean *Not specified.* ± *Not specified.* |
| layer.lower.depth_usda_cm | metadata | numeric | cm | n=271, missing=12, range —, mean *Not specified.* ± *Not specified.* |
| lab_match | metadata | categorical | *Not specified.* | n=271, missing=0, classes=2, — |
| bd_iso.11272_g.cm3 | target | numeric | g.cm3 | n=271, missing=12, range 0.4815–1.715, mean 1.275 ± 0.246 |
| n.tot_iso.13878_w.pct | target | numeric | w.pct | n=271, missing=32, range 0.021–0.679, mean 0.09669 ± 0.09082 |
| c.tot_iso.10694_w.pct | target | numeric | w.pct | n=271, missing=12, range 0.002096–15.68, mean 1.771 ± 1.997 |
| oc_iso.10694_w.pct | target | numeric | w.pct | n=271, missing=12, range 0.0677–11.84, mean 1.534 ± 1.879 |
| ph.cacl2_iso.10390_index | metadata | numeric | index | n=271, missing=21, range —, mean *Not specified.* ± *Not specified.* |
| ec_iso.11265_ds.m | metadata | numeric | ds.m | n=271, missing=21, range —, mean *Not specified.* ± *Not specified.* |
| clay.tot_iso.11277_w.pct | metadata | numeric | w.pct | n=271, missing=21, range —, mean *Not specified.* ± *Not specified.* |
| silt.tot_iso.11277_w.pct | metadata | numeric | w.pct | n=271, missing=21, range —, mean *Not specified.* ± *Not specified.* |
| sand.tot_iso.11277_w.pct | metadata | numeric | w.pct | n=271, missing=21, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- OSSL v1.3 — HLF_CAN — kind `url`, access `open`, license *Not specified.*: `https://docs.soilspectroscopy.org/datasets/HLF_CAN.html`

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
- **Processing hash:** `dc91f9421431a333ca85825c91a1a8a1df55e14ec1f1b17ad15773e6c6d1664f` | **metadata hash:** `b762d1b1f8c2eca376584f0e888f1e78f31a5af0a2bc0004efa28d459ceb1dfb`
