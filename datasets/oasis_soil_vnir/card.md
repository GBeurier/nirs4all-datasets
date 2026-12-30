# Datasheet — Lakeside oasis soil spectra

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** Native VNIR export of 82 soil spectra prior to external processing.
- **Keywords:** Soil science, VSWIR
- **Contributor:** Yi Luo

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 82 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** Not applicable.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | soil | *Not specified.* | VSWIR | 350–2500 nm | 82 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| *No variables (X-only dataset).* | | | | |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Native VNIR export of 82 soil spectra prior to external processing.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Soil hyperspectral and soil organic carbon — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/dbcpnvkw8c/files/87e634d1-90cc-485e-92ec-5facc1e6921c/file_downloaded`
- Soil hyperspectral and soil organic carbon — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/dbcpnvkw8c/files/88fba604-f249-439b-9289-ba5e37be903f/file_downloaded`
- Soil hyperspectral and soil organic carbon — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/dbcpnvkw8c/files/c2f78a5f-8804-42d3-b9a1-03f016cd1a95/file_downloaded`
- Soil hyperspectral and soil organic carbon — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/dbcpnvkw8c/files/f594883d-e705-460d-9dd3-ecbbbe8d912b/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** SOC values and coordinates lack a shared key. No positional assignment.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 0 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Yi Luo (2025). Soil hyperspectral and soil organic carbon. Version 1. https://doi.org/10.17632/dbcpnvkw8c.1
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *No related publication.*

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `a9b752e0396b318058b6233fed6b1e03d6aec1eb7cf60ba087b53b7376932f7e`
- **Processing hash:** `95aeaabb43b9da84a7ae98c6b685aa0e430f2f3e0314b992fe28780fb17b28d4` | **metadata hash:** `e79e0020fad1bf6e56ace86467094390d530a54096f4021fc56c9a0cef4c75a1`
