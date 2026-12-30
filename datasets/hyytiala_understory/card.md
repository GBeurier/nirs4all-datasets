# Datasheet — Boreal forest understory reflectance in Hyytiälä

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plant ecology & vegetation
- **Description:** Release 3. Fifteen positions in each of 36 stands. Stand characteristics joined by stand number.
- **Keywords:** Plant ecology & vegetation, VSWIR
- **Contributor:** Petri R. Forsström; Jussi Juola; Aarne Hovi; Miina Rautiainen

## Composition

- **Alignment:** sample level; 540 sample(s), 540 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Understory | ASD FieldSpec 4 | VSWIR | 350–2500 nm | 540 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Stand nr | metadata | categorical | *Not specified.* | n=540, missing=0, classes=36, top 10 (×15) |
| Position | metadata | categorical | *Not specified.* | n=540, missing=0, classes=15, top 1 (×36) |
| Study site | metadata | categorical | *Not specified.* | n=540, missing=0, classes=1, top SB (×540) |
| ID | metadata | categorical | *Not specified.* | n=540, missing=0, classes=36, top HY_16 (×15) |
| Year | metadata | categorical | *Not specified.* | n=540, missing=0, classes=2, top 2018 (×330) |
| Basal area [m² ha⁻¹] | target | numeric | m² ha⁻¹ | n=540, missing=0, range 4.602–49, mean 25.75 ± 9.045 |
| Tree height [m] | target | numeric | m | n=540, missing=0, range 6.8–34.25, mean 21 ± 5.418 |
| DIFN | target | numeric | 1 | n=540, missing=0, range 0.08092–0.6032, mean 0.2622 ± 0.1384 |
| PAIe | target | numeric | m² m⁻² | n=540, missing=0, range 0.7261–3.917, mean 2.206 ± 0.8851 |
| %-Pine | target | numeric | % | n=540, missing=0, range 0–100, mean 46.13 ± 47.18 |
| %-Spruce | target | numeric | % | n=540, missing=0, range 0–100, mean 36.05 ± 42.98 |
| %-Broadleaf | target | numeric | % | n=540, missing=0, range 0–100, mean 17.82 ± 32.77 |
| Vascular plant | target | numeric | 1 | n=540, missing=0, range 0.0675–0.7925, mean 0.4476 ± 0.2307 |
| Non-vascular plant | target | numeric | 1 | n=540, missing=0, range 0–0.53, mean 0.2076 ± 0.1635 |
| Intact plant litter | target | numeric | 1 | n=540, missing=0, range 0.025–0.84, mean 0.3202 ± 0.1726 |
| Decomposed plant litter | metadata | categorical | *Not specified.* | n=540, missing=0, classes=1, top 0.0 (×540) |
| Lichen | target | numeric | 1 | n=540, missing=0, range 0–0.3825, mean 0.02465 ± 0.07223 |
| position_key | metadata | categorical | *Not specified.* | n=540, missing=0, classes=540, top 10:1 (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Percentage of stand basal area contributed by broadleaved trees. Percentage of stand basal area contributed by pine. Percentage of stand basal area contributed by spruce. Stand-level stem basal area measured at 1.3 m per hectare of ground area. Stand-level diffuse non-interceptance from hemispherical photographs, a light availability fraction. Stand-level fractional cover of intact dead plant material. Stand-level fractional cover of lichens on the forest floor. Stand-level fractional cover of nonvascular plants including mosses. Stand-level effective plant area index from hemispherical photographs, including woody components. Inventory estimate of stand tree height. The median population depends on the inventory protocol documented in Readme. Stand-level fractional cover of vascular plants on the forest floor.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset of understory reflectance spectra and fractional cover in a boreal forest area in Finland — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/2g9nkcdj53/files/852862c0-45d4-4a95-894e-cc13498ea8f2/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Four empty spectral rows and 39 partially masked rows are preserved. Cover fractions are stand-level metadata. Keep source codes and label-related fields out of predictors.
- **Curated views:** M: 5 fields, Y: 11 fields, passport: 3 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Petri R. Forsström; Jussi Juola; Aarne Hovi; Miina Rautiainen (2024). Dataset of understory reflectance spectra and fractional cover in a boreal forest area in Finland. Version 3. https://doi.org/10.17632/2g9nkcdj53.3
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
- **Content hash:** `4db9549999f7de5c8875d70770e1330300f5e275e6b4b55d3bae8c1f53187322`
- **Processing hash:** `02b7f3a004ddb1c278ebb6672854488dad39314bc6b9708eabd2e4f8cd6589ad` | **metadata hash:** `5b4c8d3c5a47bc3be6e4d026fe93bd1af6251f5a77208c0593c50f0658978e77`
