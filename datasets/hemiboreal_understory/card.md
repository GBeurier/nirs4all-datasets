# Datasheet — Understory reflectance in Estonia and Czechia

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plant ecology & vegetation
- **Description:** Release 2. Fifteen positions in each of 31 stands. Stand characteristics joined by stand number.
- **Keywords:** Plant ecology & vegetation, VSWIR
- **Contributor:** Petri R. Forsström; Aarne Hovi; Jussi Juola; Miina Rautiainen

## Composition

- **Alignment:** sample level; 465 sample(s), 465 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Understory | ASD FieldSpec 4 | VSWIR | 350–2500 nm | 465 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Stand nr | metadata | categorical | *Not specified.* | n=465, missing=0, classes=31, top 10 (×15) |
| Position | metadata | categorical | *Not specified.* | n=465, missing=0, classes=15, top 1 (×31) |
| Study site | metadata | categorical | *Not specified.* | n=465, missing=0, classes=3, top HB (×195) |
| ID | metadata | categorical | *Not specified.* | n=465, missing=0, classes=31, top JS_plot21 (×15) |
| Year | metadata | categorical | *Not specified.* | n=465, missing=0, classes=2, top 2019 (×270) |
| Basal area [m² ha⁻¹] | target | numeric | m² ha⁻¹ | n=465, missing=0, range 3.493–65.85, mean 26.89 ± 17.6 |
| Tree height [m] | target | numeric | m | n=465, missing=0, range 4.437–42.65, mean 23.22 ± 12.19 |
| DIFN | target | numeric | 1 | n=465, missing=0, range 0.008917–0.8311, mean 0.2466 ± 0.2488 |
| PAIe | target | numeric | m² m⁻² | n=465, missing=0, range 0.2853–7.333, mean 3.014 ± 1.833 |
| %-Pine | target | numeric | % | n=465, missing=0, range 0–100, mean 6.538 ± 24.17 |
| %-Spruce | target | numeric | % | n=465, missing=0, range 0–100, mean 31.56 ± 42.66 |
| %-Broadleaf | target | numeric | % | n=465, missing=0, range 0–100, mean 61.91 ± 44.85 |
| Vascular plant | target | numeric | 1 | n=465, missing=0, range 0.0025–0.955, mean 0.4573 ± 0.3092 |
| Non-vascular plant | target | numeric | 1 | n=465, missing=0, range 0–0.3575, mean 0.04516 ± 0.07535 |
| Intact plant litter | target | numeric | 1 | n=465, missing=0, range 0.045–0.985, mean 0.4361 ± 0.2823 |
| Decomposed plant litter | target | numeric | 1 | n=465, missing=0, range 0–0.5375, mean 0.06113 ± 0.1218 |
| Lichen | target | numeric | 1 | n=465, missing=0, range 0–0.0025, mean 0.0002419 ± 0.0007399 |
| position_key | metadata | categorical | *Not specified.* | n=465, missing=0, classes=465, top 10:1 (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Percentage of stand basal area contributed by broadleaved trees. Percentage of stand basal area contributed by pine. Percentage of stand basal area contributed by spruce. Stand-level stem basal area measured at 1.3 m per hectare of ground area. Stand-level diffuse non-interceptance from hemispherical photographs, a light availability fraction. Stand-level fractional cover of decomposed organic litter. Stand-level fractional cover of intact dead plant material. Stand-level fractional cover of lichens on the forest floor. Stand-level fractional cover of nonvascular plants including mosses. Stand-level effective plant area index from hemispherical photographs, including woody components. Inventory estimate of stand tree height. The median population depends on the inventory protocol documented in Readme. Stand-level fractional cover of vascular plants on the forest floor.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset of tree canopy structure, understory reflectance spectra and fractional cover in hemiboreal and temperate forest areas in Estonia and the Czech Republic — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/9dx32rszp8/files/850326c0-c4b6-4b8e-876e-75bb4dcb59ab/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Fractional cover is measured per stand. Position and stand numbers are local to this release. Keep source codes and label-related fields out of predictors.
- **Curated views:** M: 6 fields, Y: 12 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Petri R. Forsström; Aarne Hovi; Jussi Juola; Miina Rautiainen (2024). Dataset of tree canopy structure, understory reflectance spectra and fractional cover in hemiboreal and temperate forest areas in Estonia and the Czech Republic. Version 2. https://doi.org/10.17632/9dx32rszp8.2
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.agrformet.2023.109481](https://doi.org/10.1016/j.agrformet.2023.109481)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `10065ee5aaa6067c8c7febf5c702e253b7301c70955d1aee01dd70c33d90c89e`
- **Processing hash:** `fe161900c1b6210f48660f019ea01688b93c3ac73bfa8d596eab801b7cdf3c86` | **metadata hash:** `47c6e58dbb655ff849498182e6834020003a0ec339d924d0f940e8c2141ba9c1`
