# Datasheet — HyperspectralCameron/Investigating-the-Limits-of-Spectroscopy-for-the-Estimation-of-Foliar-N-and-P-in-Apple: Raw Data and Code accompanying C.Cullinan and A. Scomparon et al., 2025

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plants and forests
- **Description:** NIR · Plants and forests. 1 spectral block(s) in the reviewed conversion of S0045. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0045, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 1189 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | X | SR-3500 | NIR | 350–2500 nm | 1189 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| day | metadata | text | *Not specified.* | *Not specified.* |
| scan | metadata | numeric | *Not specified.* | *Not specified.* |
| tree | metadata | numeric | *Not specified.* | *Not specified.* |
| nutrient | metadata | text | *Not specified.* | *Not specified.* |
| partition | metadata | text | *Not specified.* | *Not specified.* |
| foliar_N | target | numeric | % | n=1189, missing=740, range 0.83–4.36, mean 1.997 ± 0.4696 |
| foliar_P | target | numeric | % | n=1189, missing=516, range 0.06–0.57, mean 0.1897 ± 0.06793 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- HyperspectralCameron/Investigating-the-Limits-of-Spectroscopy-for-the-Estimation-of-Foliar-N-and-P-in-Apple: Raw Data and Code accompanying C.Cullinan and A. Scomparon et al., 2025 — kind `url`, access `manual`, license *Not specified.*: `https://zenodo.org/records/15600558`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The source review covers a subset of the original material.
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
- **Processing hash:** `bf00eca180cd7181137234bb3aaa16abb35510550ad463f8b8816bfc085032f7` | **metadata hash:** `8c38ea520fcab5c103c1ed75929972eccfef736593bfdf700fda0a43204b9db8`
