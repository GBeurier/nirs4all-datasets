# Datasheet — Cerasoli, S et al. (2018): Hyperspectral reflectance in grassland plots undergoing different fertilization regimes in Central Portugal from March to June 2016

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plants and forests
- **Description:** NIR · Plants and forests. 1 spectral block(s) in the reviewed conversion of S0047. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0047, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 96 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Grassland | FieldSpec3 | VSWIR | 350–2299 nm | 96 | 1748 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| visit | metadata | categorical | *Not specified.* | n=96, missing=0, classes=4, — |
| plot | metadata | categorical | *Not specified.* | n=96, missing=0, classes=24, — |
| dark_respiration | target | numeric | µmol m⁻² s⁻¹ | n=96, missing=5, range 3.394–21.55, mean 10.48 ± 3.772 |
| fertilization | target | categorical | *Not specified.* | n=96, missing=0, classes=4, — |
| fpar | target | numeric | 1 | n=96, missing=3, range 0.1044–0.9761, mean 0.6711 ± 0.2515 |
| gpp_carbon | target | numeric | µmol m⁻² s⁻¹ | n=96, missing=5, range 7.173–33.97, mean 19.66 ± 7.301 |
| green_fpar | target | numeric | 1 | n=96, missing=3, range 0.03604–0.97, mean 0.3413 ± 0.2005 |
| green_plant_area_index | target | numeric | m² m⁻² | n=96, missing=3, range 0.1682–6.4, mean 1.544 ± 1.275 |
| greenness_index | target | numeric | 1 | n=96, missing=0, range 0.04448–1, mean 0.5428 ± 0.2597 |
| net_carbon_exchange | target | numeric | µmol m⁻² s⁻¹ | n=96, missing=4, range -20.05–0.6968, mean -9.08 ± 5.531 |
| plant_area_index | target | numeric | m² m⁻² | n=96, missing=3, range 0.26–7.48, mean 3.131 ± 2.094 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Cerasoli, S et al. (2018): Hyperspectral reflectance in grassland plots undergoing different fertilization regimes in Central Portugal from March to June 2016 — kind `url`, access `manual`, license *Not specified.*: `https://doi.pangaea.de/10.1594/PANGAEA.892839`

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
- **Processing hash:** `134f0764703198a1ad1c009bb96aaaab7e6a8222d086c21c429215135300552b` | **metadata hash:** `2aad50e53d768340940d3d1c03ec28c8e77d325bdd28997808657ed5d262ef3e`
