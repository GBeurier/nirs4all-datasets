# Datasheet — SpectroFood apple cubes, nonzero pixel means

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Dry matter as recorded for each apple code in the companion table. No numerical scaling applied.
- **Keywords:** Food & beverages, hyperspectral
- **Contributor:** Malounas, Ioannis; Fountas, Spyros; Vierbergen, Wout; Van Beek, Jonathan; Zude-Sasse, Manuela; Kutluk, Sezer; Yang, Kai; Ming, Zhao; Argyropoulos, Dimitrios; Ampe, Eva

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 480 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Nonzero pixel means | Cubert ULTRIS S20 | hyperspectral | 430–990 nm | 240 | 141 |
| X2 | Published apple means | *Not specified.* | hyperspectral | 430–990 nm | 240 | 141 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| pixel_count | metadata | numeric | *Not specified.* | n=240, missing=0, range 2081–4124, mean 3007 ± 429.2 |
| dry_matter | target | numeric | fraction (0-1) | n=240, missing=0, range 0.135–0.1743, mean 0.1552 ± 0.008437 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Dry matter as recorded for each apple code in the companion table. No numerical scaling applied.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- SpectroFood dataset Apple — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/10301753/files/Apple.mat?download=1`
- SpectroFood dataset Apple — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8362947/files/SpectroFood_dataset.csv`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Two views of the same apples. Published means differ from the calculated pixel means. The notice mentions percent but the reference column is unscaled and consistent with fractions.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 1 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Malounas, Ioannis; Fountas, Spyros; Vierbergen, Wout; Van Beek, Jonathan; Zude-Sasse, Manuela; Kutluk, Sezer; Yang, Kai; Ming, Zhao; Argyropoulos, Dimitrios; Ampe, Eva (2023). SpectroFood dataset Apple. Version v1. https://doi.org/10.5281/zenodo.10301753
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.dib.2024.110040](https://doi.org/10.1016/j.dib.2024.110040)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `e824b9205baba043de9ff2bbf881a574cfccf57f0c03b135f9bd88e4bbc728d9`
- **Processing hash:** `5e00a1971864c81764c0a56bda9f74bb55f36916da4925b4698efd6e51f246e7` | **metadata hash:** `16b06c999039ee9ce6d057d9394b0cad970f3cb95a27adb7357731def5b46013`
