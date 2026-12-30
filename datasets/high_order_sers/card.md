# Datasheet — High-order SERS across compounds, metals and laser conditions

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Nineteen condition-specific measurement groups with original Raman intensity and shift.
- **Keywords:** Chemistry, Raman
- **Contributor:** Kopal, Ivan; Kmetík, Matěj; Matějka, Pavel; Piliarik, Marek; Dendisová, Marcela

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 172 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Ag_4ABT_455nm_20x1s_1mW | *Not specified.* | Raman | 50.46–3402 cm-1 | 10 | 3477 |
| X10 | Ag_BT_633nm_2x10s_155microW | *Not specified.* | Raman | 101–3199 cm-1 | 10 | 3069 |
| X11 | Ag_BT_785nm_2x10s_1045microW | *Not specified.* | Raman | 101–3199 cm-1 | 10 | 3188 |
| X12 | Ag_MB_532nm_3x10s_103microW | *Not specified.* | Raman | 99–3199 cm-1 | 10 | 1948 |
| X13 | Ag_MB_633_3x10s_1360microW | *Not specified.* | Raman | 100–3201 cm-1 | 10 | 3077 |
| X14 | Ag_MB_785_1200_3x10s_91microW | *Not specified.* | Raman | 99–3200 cm-1 | 10 | 3206 |
| X15 | Au_4ABT_532nm_20x1s_1mW | *Not specified.* | Raman | 51.84–3413 cm-1 | 10 | 3487 |
| X16 | Au_4ABT_633nm_20x5s_1mW | *Not specified.* | Raman | 50.6–3402 cm-1 | 10 | 3477 |
| X17 | Au_4ABT_780nm_20x5s_1mW | *Not specified.* | Raman | 50.52–3402 cm-1 | 10 | 3477 |
| X18 | Cu_4ABT_455nm_20x10s_1mW | *Not specified.* | Raman | 50.46–3402 cm-1 | 10 | 3477 |
| X19 | Cu_4ABT_532nm_20x10s_1mW | *Not specified.* | Raman | 49.79–3401 cm-1 | 10 | 3477 |
| X2 | Ag_4ABT_532nm_20x1s_05mW | *Not specified.* | Raman | 49.79–3401 cm-1 | 10 | 3477 |
| X3 | Ag_4ABT_633nm_20x1s_1mW | *Not specified.* | Raman | 50.6–3402 cm-1 | 10 | 3477 |
| X4 | Ag_4ABT_780nm_20x1s_1mW | *Not specified.* | Raman | 50.52–3402 cm-1 | 10 | 3477 |
| X5 | Ag_AAP_532nm_1x15s_1030microW | *Not specified.* | Raman | 301–3202 cm-1 | 1 | 1845 |
| X6 | Ag_AAP_633nm_1x15s_13600microW | *Not specified.* | Raman | 300–3200 cm-1 | 1 | 2922 |
| X7 | Ag_BT_532nm_2x10s_0101microW | *Not specified.* | Raman | 99–3198 cm-1 | 10 | 1948 |
| X8 | Ag_BT_633nm_2x10s_081microW | *Not specified.* | Raman | 101–3199 cm-1 | 10 | 3069 |
| X9 | Ag_BT_633nm_2x10s_105microW | *Not specified.* | Raman | 101–3199 cm-1 | 10 | 3069 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| reading | metadata | categorical | *Not specified.* | n=172, missing=0, classes=172, top Ag_4ABT_455nm_20x1s_1mW_m01 (×1) |
| substrate | target | categorical | *Not specified.* | n=172, missing=0, classes=3, top Ag (×122) |
| compound_code | metadata | categorical | *Not specified.* | n=172, missing=0, classes=4, top 4ABT (×90) |
| laser_nm | metadata | numeric | nm | n=172, missing=0, range 455–785, mean 617.1 ± 108.3 |
| accumulations | metadata | numeric | *Not specified.* | n=172, missing=0, range 1–20, mean 11.58 ± 8.853 |
| duration_s | metadata | numeric | s | n=172, missing=0, range 1–15, mean 6.86 ± 4.121 |
| power_token | metadata | categorical | *Not specified.* | n=172, missing=0, classes=12, top 1mW (×80) |
| scan_code | metadata | categorical | *Not specified.* | n=172, missing=0, classes=11, top 01 (×19) |
| deposition_analyte | target | categorical | *Not specified.* | n=172, missing=0, classes=4, top 4-aminobenzenethiol (×90) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Decode the compound in each SPA name using the four archive names and the Zenodo description. This identifies the deposited reagent, not a reaction product. Read the Ag, Au or Cu substrate token from each SPA filename. Scan numbers do not establish independent substrates.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Underestimated Region: Reconstructing High-Order SERS Transitions to Reveal Surface Complex Formation — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20531921/files/4-ABT.zip?download=1`
- Underestimated Region: Reconstructing High-Order SERS Transitions to Reveal Surface Complex Formation — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20531921/files/AAP.zip?download=1`
- Underestimated Region: Reconstructing High-Order SERS Transitions to Reveal Surface Complex Formation — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20531921/files/BT.zip?download=1`
- Underestimated Region: Reconstructing High-Order SERS Transitions to Reveal Surface Complex Formation — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20531921/files/MB.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Scan codes indicate repetitions. Encoded power strings can omit decimal separators. No inferred power values or independent sample counts. Keep source codes and label-related fields out of predictors.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 6 fields, Y: 1 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Kopal, Ivan; Kmetík, Matěj; Matějka, Pavel; Piliarik, Marek; Dendisová, Marcela (2026). Underestimated Region: Reconstructing High-Order SERS Transitions to Reveal Surface Complex Formation. Version v1. https://doi.org/10.5281/zenodo.20531921
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.26434/chemrxiv-2025-6zkd9](https://doi.org/10.26434/chemrxiv-2025-6zkd9)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `32cb08230e2934c980737416b8d25b39156a9b222d130d0d52c6683140829665`
- **Processing hash:** `67fb0effffa074fa8514d5c6ffb59720cdb4610865dc79bc14f69ccd00e835a3` | **metadata hash:** `e5c12c565974e0ad0644dd82aa920f02cc85c495b313327f4b5a125d501f0229`
