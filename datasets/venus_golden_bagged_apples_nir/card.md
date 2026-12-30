# Datasheet — Venus Golden apples through paper bags

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Apparent absorbance in three conditions per apple, empty paper controls, paired refractometer readings and instrumental CIE color.
- **Keywords:** Food & beverages, NIR
- **Contributor:** yunlei ren

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 393 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | through_bag_equator | Antaris II | NIR | 4000–1e+04 cm-1 | 130 | 1557 |
| X2 | through_bag_bottom | Antaris II | NIR | 4000–1e+04 cm-1 | 130 | 1557 |
| X3 | after_removal_equator | Antaris II | NIR | 4000–1e+04 cm-1 | 130 | 1557 |
| X4 | empty_bag_spectra | Antaris II | NIR | 4000–1e+04 cm-1 | 3 | 1557 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| ssc_reading_1_brix | target | numeric | °Brix | n=393, missing=3, range 10.5–18.3, mean 14.02 ± 1.661 |
| ssc_reading_2_brix | target | numeric | °Brix | n=393, missing=3, range 10.2–18.5, mean 14.09 ± 1.783 |
| ssc_mean_brix | metadata | numeric | °Brix | n=393, missing=3, range 10.7–17.75, mean 14.06 ± 1.658 |
| mature_class | metadata | categorical | *Not specified.* | n=393, missing=3, classes=2, top 0.0 (×267) |
| equator_L_star | target | numeric | 1 | n=393, missing=3, range 59.12–81.43, mean 77.14 ± 2.903 |
| equator_a_star | target | numeric | 1 | n=393, missing=3, range -11.86–-0.1, mean -5.383 ± 2.043 |
| equator_b_star | target | numeric | 1 | n=393, missing=3, range 28.88–52.91, mean 41.88 ± 4.422 |
| bottom_L_star | target | numeric | 1 | n=393, missing=3, range 65.63–79.69, mean 74.49 ± 2.851 |
| bottom_a_star | target | numeric | 1 | n=393, missing=3, range -15.49–-1.49, mean -6.561 ± 2.566 |
| bottom_b_star | target | numeric | 1 | n=393, missing=3, range 34.36–50.52, mean 42.22 ± 3.396 |
| mean_L_star | metadata | numeric | 1 | n=393, missing=3, range 65.75–79.23, mean 75.81 ± 2.266 |
| mean_a_star | metadata | numeric | 1 | n=393, missing=3, range -13.26–-1.51, mean -5.972 ± 2.208 |
| mean_b_star | metadata | numeric | 1 | n=393, missing=3, range 34.58–50.78, mean 42.05 ± 3.615 |
| original_fold_0 | metadata | categorical | *Not specified.* | n=393, missing=3, classes=5, top 2.0 (×78) |
| original_fold_1 | metadata | categorical | *Not specified.* | n=393, missing=3, classes=5, top 4.0 (×78) |
| original_fold_2 | metadata | categorical | *Not specified.* | n=393, missing=3, classes=5, top 0.0 (×78) |
| original_fold_3 | metadata | categorical | *Not specified.* | n=393, missing=3, classes=5, top 1.0 (×78) |
| original_fold_4 | metadata | categorical | *Not specified.* | n=393, missing=3, classes=5, top 4.0 (×78) |
| condition | metadata | categorical | *Not specified.* | n=393, missing=3, classes=3, top after_removal_equator (×130) |
| spectra_date_start | metadata | categorical | *Not specified.* | n=393, missing=3, classes=2, top 2026-10-29 (×260) |
| spectra_date_end | metadata | categorical | *Not specified.* | n=393, missing=3, classes=1, top 2026-10-31 (×390) |
| ssc_date | metadata | categorical | *Not specified.* | n=393, missing=3, classes=1, top 2026-10-31 (×390) |
| bag_condition | metadata | categorical | *Not specified.* | n=393, missing=390, classes=3, top double_layer (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Duplicate SSC refractometer readings and instrumental equator and bottom CIE L*a*b* per apple after removal. The stored means and maturity are derived metadata.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Near-infrared spectra, SSC and colour measurements of paper-bagged Venus Golden apples with reproducible maturity classification code — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/psg85kd2md/files/d25967e8-f592-4de6-ab3e-913a808337b5/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Five original folds are retained by repeat. Maturity is thresholded at mean SSC ≥15 °Brix. Dates are protocol ranges. Paper controls have no fruit labels.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 13 fields, Y: 8 fields, passport: 3 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. yunlei ren (2026). Near-infrared spectra, SSC and colour measurements of paper-bagged Venus Golden apples with reproducible maturity classification code. Version 1. https://doi.org/10.17632/psg85kd2md.1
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
- **Content hash:** `9441fe2d62a7bac940eda55865b24321d9b1f724a941f41e361e1084ab88e8e9`
- **Processing hash:** `7d196f059954e48f1d883c77054f3cce4671bb6dcc45e862210c3aee889dba20` | **metadata hash:** `64128cf91c4f00fd33f2779a8590522ed25ed19c25ab60c2d2ce22e05669eead`
