# Datasheet — OSSL v1.3 — MTQ

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** NIR · Soil science. 1 spectral block(s) in the reviewed conversion of S0039. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0039, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; 407 sample(s), 407 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | X | *Not specified.* | NIR | 1100–2498 nm | 407 | 700 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| id.layer_local_c | metadata | text | *Not specified.* | *Not specified.* |
| dataset.code_ascii_txt | metadata | text | *Not specified.* | *Not specified.* |
| id.layer_uuid_txt | metadata | text | *Not specified.* | *Not specified.* |
| site.id_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| loc.region_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| loc.municipality_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| latitude.point_wgs84_dd | metadata | text | *Not specified.* | *Not specified.* |
| longitude.point_wgs84_dd | metadata | text | *Not specified.* | *Not specified.* |
| pedon.taxa_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| site.land.use_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| site.land.history_src_txt | metadata | text | *Not specified.* | *Not specified.* |
| layer.upper.depth_usda_cm | metadata | text | *Not specified.* | *Not specified.* |
| layer.lower.depth_usda_cm | metadata | text | *Not specified.* | *Not specified.* |
| layer.sequence_usda_uint16 | metadata | text | *Not specified.* | *Not specified.* |
| oc_iso.10694_w.pct | target | numeric | % | n=407, missing=0, range 0.09–8.85, mean 1.578 ± 1.173 |
| n.tot_iso.13878_w.pct | target | numeric | % | n=407, missing=0, range 0.01–0.585, mean 0.1439 ± 0.1004 |
| clay.tot_iso.11277_w.pct | target | numeric | % | n=407, missing=176, range 7.1–82.4, mean 48.3 ± 19.31 |
| bd_iso.11277_g.cm3 | target | numeric | g/cm3 | n=407, missing=0, range 0.347–1.315, mean 0.9136 ± 0.1591 |
| cf_iso.11464_w.pct | target | numeric | % | n=407, missing=311, range 2.6–75.3, mean 34.17 ± 13.16 |
| sand.tot_iso.11277_w.pct | target | numeric | % | n=407, missing=176, range 2.3–77.4, mean 31.48 ± 19.33 |
| silt.tot_iso.11277_w.pct | target | numeric | % | n=407, missing=176, range 6.4–34.3, mean 20.26 ± 6.097 |
| layer_match | metadata | numeric | *Not specified.* | n=407, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| group_id | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- OSSL v1.3 — MTQ — kind `url`, access `manual`, license *Not specified.*: `https://docs.soilspectroscopy.org/datasets/MTQ.html`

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
- **Processing hash:** `dacb07ae7f9e400eba023606dae05e40b71eb1689a999675016127511bb91d71` | **metadata hash:** `c35b3bb8eea33d2d07fc04ececba348e6a55f75dda074dda17761db4f4f2242f`
