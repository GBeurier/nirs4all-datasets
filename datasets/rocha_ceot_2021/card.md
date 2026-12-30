# Datasheet — Rocha pear spectra and soluble solids from CEOT (2021)

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Task 15. Published measurement codes and original train and test files with soluble solids in degrees Brix. The derived task 21 is not counted again.
- **Keywords:** Food & beverages, NIR
- **Contributor:** Rui Guerra, Dário Passos and CEOT–University of Algarve

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 4008 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Rocha | *Not specified.* | NIR | 500.5–1102 nm | 4008 | 874 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| measurement | metadata | categorical | *Not specified.* | n=4008, missing=0, classes=4008, top 0 (×1) |
| brix | target | numeric | °Brix | n=4008, missing=0, range 8–17.6, mean 12.13 ± 1.325 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- **original** (documented, not applied): train: 3204, test: 804

## Collection process

- **Reference method:** Task 15. Published measurement codes and original train and test files with soluble solids in degrees Brix. The derived task 21 is not counted again.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- CEOT pear spectroscopy datasets, 15-CEOT_pear_2021_brix — kind `url`, access `open`, license CC-BY-4.0: `https://raw.githubusercontent.com/DeepLightLab/NIRBENCH_DL_v0.1/5228f229ac3b284f227b12b0c15884291ef9b2b2/datasets/15-CEOT_pear_2021_brix/data_test.csv`
- CEOT pear spectroscopy datasets, 15-CEOT_pear_2021_brix — kind `url`, access `open`, license CC-BY-4.0: `https://raw.githubusercontent.com/DeepLightLab/NIRBENCH_DL_v0.1/5228f229ac3b284f227b12b0c15884291ef9b2b2/datasets/15-CEOT_pear_2021_brix/data_train.csv`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Duplicate spectra cross native partitions. Physical fruit identity and signal representation remain unresolved.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Rui Guerra, Dário Passos and CEOT–University of Algarve, CEOT pear spectroscopy datasets, distributed through NIRBENCH-DL v0.1, CC BY 4.0. © 2026 Dário Passos. See https://doi.org/10.1016/j.postharvbio.2021.111562. Provided as-is without warranties.
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.postharvbio.2021.111562](https://doi.org/10.1016/j.postharvbio.2021.111562)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `c47e3eb7c2a3f07cdf4228aafb5eedc0dd3f66f9c85d5b41f2c03b9545d73ef7`
- **Processing hash:** `2303805388329633239f84d9d9415967e5705c14a184351a4a0ba397e0cfcbc8` | **metadata hash:** `06a4349bb3883bd7ed3629aeef3bb7c747d551c0c209c2635e2182f5fdf31dbe`
