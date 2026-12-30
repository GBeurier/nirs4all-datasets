# Datasheet — Skim milk protein and temperature by ATR-MIR

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Eight calibration preparations with matched Kjeldahl aliquots and two independent thermal preparations. Distinct fixed acquisition sequences and warming trajectory retain their own grids.
- **Keywords:** Food & beverages, MIR
- **Contributor:** Kris Stefanidis; Tobias Low; Derek Long; John Billingsley

## Composition

- **Alignment:** sample level; 10 sample(s), 27 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–7 (mean 2.455).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Skim milk calibration | ReactIR 702L | MIR | 599.5–3993 cm-1 | 8 | 1654 |
| X2 | Skim milk fixed TS0506 | ReactIR 702L | MIR | 599.5–3997 cm-1 | 6 | 1656 |
| X3 | Skim milk fixed TS0486 | ReactIR 702L | MIR | 1061–1100 cm-1 | 6 | 20 |
| X4 | Skim milk warming | ReactIR 702L | MIR | 599.4–3993 cm-1 | 7 | 1654 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| source_variable | metadata | categorical | *Not specified.* | n=27, missing=0, classes=6, top DataComb_FullMIRSpectra_DTS (×8) |
| workflow_status | metadata | categorical | *Not specified.* | n=27, missing=19, classes=1, top active_model_input (×8) |
| model_window | metadata | categorical | *Not specified.* | n=27, missing=0, classes=2, top Full MIR (×21) |
| source_row_1based | metadata | numeric | *Not specified.* | n=27, missing=19, range 1–8, mean 4.5 ± 2.449 |
| instrument_row_label | metadata | categorical | *Not specified.* | n=27, missing=19, classes=8, top 310118_1.0 (×1) |
| acquisition_matlab_datenum | metadata | numeric | d | n=27, missing=0, range 7.371e+05–7.373e+05, mean 7.372e+05 ± 105.1 |
| skim_milk_powder_g | metadata | numeric | g | n=27, missing=19, range 2.51–45.17, mean 21.32 ± 14.51 |
| distilled_water_g | metadata | numeric | g | n=27, missing=19, range 250.1–250.8, mean 250.4 ± 0.2584 |
| powder_to_water_ratio_percent | metadata | numeric | % | n=27, missing=0, range 1–18.06, mean 6.084 ± 3.41 |
| kjeldahl_protein_percent | target | numeric | % | n=27, missing=19, range 0.34–5.07, mean 2.525 ± 1.604 |
| kjeldahl_method_code | metadata | categorical | *Not specified.* | n=27, missing=19, classes=1, top PROT010201 (×8) |
| nitrogen_to_protein_factor | metadata | numeric | *Not specified.* | n=27, missing=19, range 6.38–6.38, mean 6.38 ± 0 |
| condition | metadata | categorical | *Not specified.* | n=27, missing=8, classes=3, top passive_warming (×7) |
| condition_temperature_C | metadata | numeric | °C | n=27, missing=15, range 4.1–20.7, mean 12.4 ± 8.669 |
| technical_scan_number | metadata | numeric | *Not specified.* | n=27, missing=15, range 1–3, mean 2 ± 0.8528 |
| technical_scan_id | metadata | categorical | *Not specified.* | n=27, missing=15, classes=3, top scan_1 (×4) |
| source_scan_label | metadata | categorical | *Not specified.* | n=27, missing=8, classes=19, top Equi_TS0486_190918_1_9.0 (×1) |
| source_scan_family | metadata | categorical | *Not specified.* | n=27, missing=8, classes=3, top TS5_06 (×7) |
| provenance_status | metadata | categorical | *Not specified.* | n=27, missing=8, classes=3, top author_confirmed_TS5_06_passive_warming_sequence (×7) |
| nominal_formulation_id | metadata | categorical | *Not specified.* | n=27, missing=8, classes=1, top S2W (×19) |
| formulation_associated_protein_comparator_percent | metadata | numeric | % | n=27, missing=8, range 1.61–1.61, mean 1.61 ± 0 |
| comparator_basis | metadata | categorical | *Not specified.* | n=27, missing=8, classes=2, top separate S2W calibration preparation; same powder batch and nominal formulation; fixed sample not directly Kjeldahl analysed (×12) |
| equilibration_minutes | metadata | numeric | min | n=27, missing=15, range 60–60, mean 60 ± 0 |
| replicate_type | metadata | categorical | *Not specified.* | n=27, missing=8, classes=2, top technical_scan (×12) |
| used_in_active_analysis | metadata | categorical | *Not specified.* | n=27, missing=8, classes=1, top 1.0 (×19) |
| sequential_scan_number | metadata | numeric | *Not specified.* | n=27, missing=20, range 1–7, mean 4 ± 2.16 |
| sequential_scan_id | metadata | categorical | *Not specified.* | n=27, missing=20, classes=7, top warming_scan_02C (×1) |
| scan_temperature_C | metadata | numeric | °C | n=27, missing=20, range 2–20, mean 11 ± 6.481 |
| source_raw_spectrum_variable | metadata | categorical | *Not specified.* | n=27, missing=20, classes=7, top TS5_06_060418_02 (×1) |
| physical_preparation_id | metadata | categorical | *Not specified.* | n=27, missing=20, classes=1, top passive_warming_preparation (×7) |
| temperature_trigger_basis | metadata | categorical | *Not specified.* | n=27, missing=20, classes=1, top scan acquired when the passively warming sample reached the recorded temperature (×7) |
| elapsed_time_status | metadata | categorical | *Not specified.* | n=27, missing=20, classes=1, top elapsed time not recorded (×7) |
| probe_handling | metadata | categorical | *Not specified.* | n=27, missing=20, classes=1, top probe inserted before 2 C scan and not removed or cleaned until sequence complete (×7) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Kjeldahl total nitrogen times 6.38, DTS method PROT 01 02.01. Protein as mass percentage of liquid in a separate aliquot of each calibration preparation. No thermal preparation was assayed.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- ATR-MIR spectral data and PLS outputs for protein measurement in reconstituted skim milk during passive warming — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/mf2pgbjrbd/files/0a09ff20-d79f-4cd4-809f-13acc077ba54/file_downloaded`
- ATR-MIR spectral data and PLS outputs for protein measurement in reconstituted skim milk during passive warming — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/mf2pgbjrbd/files/25c09bbf-061f-4833-8c02-3f72f6640c65/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Only the eight calibration rows have laboratory reference values. The S2W comparator is a separate measurement. The warming sequence confounds time and temperature.
- **Curated views:** M: 18 fields, Y: 1 fields, passport: 15 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Kris Stefanidis; Tobias Low; Derek Long; John Billingsley (2026). ATR-MIR spectral data and PLS outputs for protein measurement in reconstituted skim milk during passive warming. Version 3. https://doi.org/10.17632/mf2pgbjrbd.3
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
- **Content hash:** `d5609c3999a9cf1c827eb16dd152277723ce5fb4b9d4b66f99f25670c094ff06`
- **Processing hash:** `794d1492518a9454ef138a2807415f32cb095f073f528e70a3881ac42d9bad56` | **metadata hash:** `98aa73c23f39c5555795cff92141f4e2adeeec303f410f87a80867e022e31f61`
