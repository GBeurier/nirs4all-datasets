# Datasheet — Polyaniline membrane preparation series

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** UV-visible and FTIR profiles of polyaniline preparations and membranes.
- **Keywords:** Polymers & manufactured materials, UV-Vis
- **Contributor:** Lili Xu

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 9 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | uv_vis | *Not specified.* | UV-Vis | 262–758 nm | 3 | 497 |
| X2 | ftir_pani | *Not specified.* | MIR | 650–2500 cm-1 | 3 | 1851 |
| X3 | ftir_membrane | *Not specified.* | MIR | 650–2000 cm-1 | 3 | 1351 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| preparation | target | categorical | *Not specified.* | n=6, missing=0, classes=6, top Memb-HCl-15 (×1) |
| family | metadata | categorical | *Not specified.* | n=6, missing=0, classes=2, top membrane (×3) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** UV-visible and FTIR profiles of polyaniline preparations and membranes.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Electrically tuneable polyaniline membranes: Influence of polymerization temperature on in-filtration electrical tuneability of flux and MWCO — kind `url`, access `open`, license CC-BY-4.0: `https://researchdata.bath.ac.uk/319/1/Data.xlsx`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Preparation suffixes identify experimental series. Conductivity keys refer to other material labels.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Lili Xu (2018). Electrically tuneable polyaniline membranes: Influence of polymerization temperature on in-filtration electrical tuneability of flux and MWCO. Version 1. https://doi.org/10.15125/BATH-00319
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.memsci.2018.01.070](https://doi.org/10.1016/j.memsci.2018.01.070)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `6b06e7c52dbf0d0a0b40d46962d43ef0393788aa59e0e339ee61dc2cadec5999`
- **Processing hash:** `5527cf839e937648a3eb5435978e93f8ee196460729753b03ef12a29b8c8874c` | **metadata hash:** `603e8a7f50a43ae9c06115a83bb549d77321af9b0d35ffb548c70d83bc556d3f`
