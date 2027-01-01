# Datasheet — OSSL v1.3 Geocradle

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** NIR · Soil science. 1 spectral block(s) in the reviewed conversion of S0036. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0036, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 1747 sample(s), 1753 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–3 (mean 1.003).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | X | *Not specified.* | NIR | 350–2500 nm | 1753 | 1076 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| id.layer_local_c | metadata | text | *Not specified.* | *Not specified.* |
| dataset.code_ascii_txt | metadata | text | *Not specified.* | *Not specified.* |
| id.layer_uuid_txt | metadata | text | *Not specified.* | *Not specified.* |
| latitude.point_wgs84_dd | metadata | text | *Not specified.* | *Not specified.* |
| longitude.point_wgs84_dd | metadata | text | *Not specified.* | *Not specified.* |
| observation.date_src_yyyy.mm.dd | metadata | text | *Not specified.* | *Not specified.* |
| layer.lower.depth_usda_cm | metadata | text | *Not specified.* | *Not specified.* |
| loc.country_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| site.clim.koeppen_src_code | metadata | text | *Not specified.* | *Not specified.* |
| site.alt_src_m | metadata | text | *Not specified.* | *Not specified.* |
| pedon.taxa_wrb_code | metadata | text | *Not specified.* | *Not specified.* |
| pedon.taxa_wrb_txt | metadata | text | *Not specified.* | *Not specified.* |
| pedon.taxa_usda_txt | metadata | text | *Not specified.* | *Not specified.* |
| layer.texture_usda_txt | metadata | text | *Not specified.* | *Not specified.* |
| sand.tot_usda.c405_w.pct | target | numeric | % | n=1753, missing=267, range 0.4–99, mean 53.54 ± 22.83 |
| clay.tot_usda.a334_w.pct | target | numeric | % | n=1753, missing=80, range 0–94.8, mean 21.23 ± 16 |
| silt.tot_usda.c407_w.pct | target | numeric | % | n=1753, missing=267, range 0–68, mean 26.65 ± 14.32 |
| oc_iso.10694_w.pct | target | numeric | % | n=1753, missing=135, range 0–20.75, mean 0.7418 ± 0.8436 |
| caco3_iso.10693_w.pct | target | numeric | % | n=1753, missing=389, range 0–89.99, mean 6.824 ± 14.87 |
| ph.h2o_usda.a268_index | target | numeric | index | n=1753, missing=1144, range 3.5–10.07, mean 7.221 ± 1.094 |
| ec_iso.11265_ds.m | target | numeric | dS/m | n=1753, missing=1412, range 0.0211–120, mean 2.293 ± 9.321 |
| layer_match | metadata | numeric | *Not specified.* | n=1753, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| group_id | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- OSSL v1.3 Geocradle — kind `url`, access `manual`, license *Not specified.*: `https://docs.soilspectroscopy.org/datasets/Geocradle.html`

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
- **Processing hash:** `381a43b9b407fefe4bad7aff3c4bd6e5d7eeaaf9d7134880f15656ef33ae4c66` | **metadata hash:** `e8638f47e90b0f16b74b4f9f9bd591f3fdf5a4fc8e81ab2ca15d9b06f68ba56c`
