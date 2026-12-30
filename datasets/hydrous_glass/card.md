# Datasheet — Hydrous glass Raman spectra

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Geology & planetary materials
- **Description:** Unprocessed hydrous glass spectra and reported water contents on their native grids.
- **Keywords:** Geology & planetary materials, Raman
- **Contributor:** Charles Le Losq; Daniel R. Neuville; Roberto Moretti; Jacques Roux

## Composition

- **Alignment:** sample level; 38 sample(s), 60 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–3 (mean 1.277).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | glass_01 | T64000 | Raman | 24.72–4000 cm-1 | 2 | 5566 |
| X10 | glass_10 | T64000 | Raman | 19.77–3900 cm-1 | 1 | 5675 |
| X11 | glass_11 | T64000 | Raman | 20.27–3900 cm-1 | 2 | 5315 |
| X12 | glass_12 | T64000 | Raman | 20.05–3900 cm-1 | 1 | 5266 |
| X13 | glass_13 | T64000 | Raman | 20.05–4000 cm-1 | 3 | 5534 |
| X14 | glass_14 | T64000 | Raman | 15.4–4000 cm-1 | 1 | 5370 |
| X15 | glass_15 | T64000 | Raman | 20.05–4000 cm-1 | 1 | 5321 |
| X16 | glass_16 | T64000 | Raman | 14.96–4000 cm-1 | 6 | 5330 |
| X17 | glass_17 | T64000 | Raman | 18.72–4000 cm-1 | 1 | 5101 |
| X2 | glass_02 | T64000 | Raman | 22.01–4000 cm-1 | 1 | 5570 |
| X3 | glass_03 | T64000 | Raman | 30.64–4000 cm-1 | 1 | 5302 |
| X4 | glass_04 | T64000 | Raman | 30.64–4000 cm-1 | 1 | 5557 |
| X5 | glass_05 | T64000 | Raman | 19.71–4000 cm-1 | 3 | 4731 |
| X6 | glass_06 | T64000 | Raman | 19.71–4000 cm-1 | 3 | 4726 |
| X7 | glass_07 | T64000 | Raman | 19.71–4000 cm-1 | 5 | 5607 |
| X8 | glass_08 | T64000 | Raman | 19.71–4000 cm-1 | 20 | 5787 |
| X9 | glass_09 | T64000 | Raman | 19.93–3900 cm-1 | 8 | 5308 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| product | target | categorical | *Not specified.* | n=38, missing=0, classes=12, top BI (×8) |
| water | target | numeric | wt% | n=38, missing=0, range 0–11.71, mean 2.879 ± 2.221 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Unprocessed hydrous glass spectra and reported water contents on their native grids.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Raman spectra dataset of hydrous glasses of Le Losq et al., 2012, Am. Min 97:779-790 — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/1183413/files/dataliste.csv?download=1`
- Raman spectra dataset of hydrous glasses of Le Losq et al., 2012, Am. Min 97:779-790 — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/1183413/files/spectra.tar.gz?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Group by glass product and reported water level. Two files have identical traces. Distinct filenames do not guarantee distinct specimens.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 0 fields, Y: 2 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Charles Le Losq; Daniel R. Neuville; Roberto Moretti; Jacques Roux (2018). Raman spectra dataset of hydrous glasses of Le Losq et al., 2012, Am. Min 97:779-790. Version v1. https://doi.org/10.5281/zenodo.1183413
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.2138/am.2012.3831](https://doi.org/10.2138/am.2012.3831)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `5f6e79e7769665ea63b865ea010e72f6d2b3111c1c9d87e9f2f020a0dc6fbc59`
- **Processing hash:** `1e51859f7a445aac8e5993fffcd3bcf8c77e7dc49bbbcac4c8d35e265f0c9e08` | **metadata hash:** `77c5efa9e4b9ec10ae328bb4ddde0c6b58a0193038275a3ae0800a332d36ce54`
