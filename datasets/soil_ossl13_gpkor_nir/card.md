# Datasheet — OSSL v1.3 — GPKOR

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** NIR · Soil science. 1 spectral block(s) in the reviewed conversion of S0037. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0037, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 1500 sample(s), 1500 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | GPKOR | SpectraStar XT | NIR | 1400–2500 nm | 1500 | 551 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| id.layer_local_c | metadata | categorical | *Not specified.* | n=1500, missing=0, classes=1500, — |
| dataset.code_ascii_txt | metadata | categorical | *Not specified.* | n=1500, missing=0, classes=1, — |
| id.layer_uuid_txt | metadata | categorical | *Not specified.* | n=1500, missing=0, classes=1500, — |
| loc.region_src_txt | metadata | categorical | *Not specified.* | n=1500, missing=0, classes=28, — |
| site.land.use_src_txt | metadata | categorical | *Not specified.* | n=1500, missing=0, classes=11, — |
| site.elevation_src_m | metadata | numeric | m | n=1500, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| observation.date_src_yyyy.mm.dd | metadata | categorical | *Not specified.* | n=1500, missing=0, classes=8, — |
| latitude.point_wgs84_dd | metadata | numeric | degree | n=1500, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| longitude.point_wgs84_dd | metadata | numeric | degree | n=1500, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| layer.upper.depth_usda_cm | metadata | numeric | cm | n=1500, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| layer.lower.depth_usda_cm | metadata | numeric | cm | n=1500, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| lab_match | metadata | categorical | *Not specified.* | n=1500, missing=0, classes=1, — |
| oc_iso.10694_w.pct | target | numeric | w.pct | n=1500, missing=788, range 0.1–10.5, mean 2.777 ± 1.801 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- OSSL v1.3 — GPKOR — kind `url`, access `open`, license *Not specified.*: `https://docs.soilspectroscopy.org/datasets/GPKOR.html`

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
- **Processing hash:** `9df05612f46c08696073ffd0968c80fd03ab61fe7166d04a613cb1f5e2a75f01` | **metadata hash:** `9dd090add72b17f8c85fdb56222e4e2bc1304845b9fe4d2c2441ba5a7388e288`
