# Datasheet — OSSL v1.3 — GEMAS

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** MIR · Soil science. 1 spectral block(s) in the reviewed conversion of S0110. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0110, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; 4131 sample(s), 4131 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | S0110 | *Not specified.* | MIR | 600–4000 cm-1 | 4131 | 1701 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| id.scan_local_c | metadata | text | *Not specified.* | *Not specified.* |
| id.layer_local_c | metadata | text | *Not specified.* | *Not specified.* |
| c.tot_iso.10694_w.pct | target | numeric | % (m/m) | n=4131, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| oc_iso.10694_w.pct | target | numeric | % (m/m) | n=4131, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| cec_usda.a723_cmolc.kg | target | numeric | cmolc/kg | n=4131, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| ph.cacl2_iso.10390_index | target | numeric | pH | n=4131, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| dataset.code_ascii_txt | metadata | text | *Not specified.* | *Not specified.* |
| id.layer_uuid_txt | metadata | text | *Not specified.* | *Not specified.* |
| loc.country_src_code | metadata | text | *Not specified.* | *Not specified.* |
| site.land.use_src_code | metadata | text | *Not specified.* | *Not specified.* |
| site.alt_src_m | metadata | text | *Not specified.* | *Not specified.* |
| longitude.point_wgs84_dd | metadata | text | *Not specified.* | *Not specified.* |
| latitude.point_wgs84_dd | metadata | text | *Not specified.* | *Not specified.* |
| layer.upper.depth_usda_cm | metadata | text | *Not specified.* | *Not specified.* |
| layer.lower.depth_usda_cm | metadata | text | *Not specified.* | *Not specified.* |
| layer.sequence_usda_uint16 | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- OSSL v1.3 — GEMAS — kind `url`, access `manual`, license *Not specified.*: `https://docs.soilspectroscopy.org/datasets/GEMAS.html`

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
- **Processing hash:** `1d21348b1cb9b5a8465fc18b25797331d4a6160603f5b603414045b2d8d56869` | **metadata hash:** `74baef315ea9ae0fe10bc51b5134e14437f57df536b8a0d0ee0cd0c4734c0824`
