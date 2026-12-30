# Datasheet — ATR-FTIR of cereal and mushroom glucan extracts

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Dry extracts with three acquisitions per named material. Native absorbance values, extract labels and scan codes are preserved.
- **Keywords:** Food & beverages, MIR
- **Contributor:** Alexandra Kremmyda; William Mac Naughtan; Dimitris Arapoglou; Christos Eliopoulos; Maria Metafa; Stephen E. Harding; Cleanthes Israilides

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 51 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Glucan extracts | Tensor 27 | MIR | 549.7–3998 cm-1 | 51 | 3577 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| native_label | metadata | identifier | *Not specified.* | *Not specified.* |
| extract_label | metadata | categorical | *Not specified.* | n=51, missing=0, classes=18, top Acheloos wheat (×3) |
| scan | metadata | categorical | *Not specified.* | n=51, missing=0, classes=3, top 1 (×17) |
| suffix | metadata | categorical | *Not specified.* | n=51, missing=0, classes=9, top 6 (×6) |
| extract_group | metadata | categorical | *Not specified.* | n=51, missing=0, classes=17, top Acheloos wheat (×3) |
| material | target | categorical | *Not specified.* | n=51, missing=0, classes=2, top cereal (×27) |
| extraction | metadata | categorical | *Not specified.* | n=51, missing=0, classes=2, top hot water (×27) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Material class from the native extract labels and the data paper. Keep triplicates grouped. Confounded with extraction protocol.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Fourier Transform Infra-Red databases of β-D-Glucan extracts from Mushrooms and Cereals — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-api/zip/4fp4rnds5f/download/1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The final digit in each scan name is an uninterpreted suffix. No concentration or purity targets. One Amanita spelling variant is grouped for triplicate checks only. Keep source codes and label-related fields out of predictors.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 1 fields, passport: 5 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Alexandra Kremmyda; William Mac Naughtan; Dimitris Arapoglou; Christos Eliopoulos; Maria Metafa; Stephen E. Harding; Cleanthes Israilides (2021). Fourier Transform Infra-Red databases of β-D-Glucan extracts from Mushrooms and Cereals. Version 1. https://doi.org/10.17632/4fp4rnds5f.1
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.dib.2021.107765](https://doi.org/10.1016/j.dib.2021.107765)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `15eddd914b1e8d3d61408039acf9335857d35f15075ce0d4981307dd9d9e86a8`
- **Processing hash:** `bbd233d072684f3394df385208d3a2f9b0363371fc58bf723d4d3eb81913f334` | **metadata hash:** `45c1dba6720ff632631d91076d5ad8430c83f90d6a91e52549b8f5bf262bc371`
