# Datasheet — Cell counts and nine spectral bands

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Water
- **Description:** Chlorella and Monoraphidium filter measurements with reported cell counts and original partitions.
- **Keywords:** Water, UV-Vis
- **Contributor:** Yuan Ju Teoh; Wei Kitt Wong; Jessica Siew Kiong Ling; Sie Yon Lau

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 1761 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | filters | *Not specified.* | UV-Vis | 415–890 nm | 1761 | 9 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| genus | metadata | categorical | *Not specified.* | n=1761, missing=0, classes=2, top Chlorella (×900) |
| source_partition | metadata | categorical | *Not specified.* | n=1761, missing=0, classes=2, top training (×1409) |
| cells_per_ml | target | numeric | cells/mL | n=1761, missing=0, range 5.4e+04–2.882e+09, mean 2.547e+08 ± 5.151e+08 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Chlorella and Monoraphidium filter measurements with reported cell counts and original partitions.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Microalgae Model Training and Testing Datasets — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/5gx78878rm/files/2b4e72ca-a01e-47c2-8962-99d5f1e140e0/file_downloaded`
- Microalgae Model Training and Testing Datasets — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/5gx78878rm/files/a96e20f1-e1ab-4c2a-ab74-eee4c44335b8/file_downloaded`
- Microalgae Model Training and Testing Datasets — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/5gx78878rm/files/d707ea34-a097-4c67-9c27-aef7c5b1aa13/file_downloaded`
- Microalgae Model Training and Testing Datasets — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/5gx78878rm/files/dd58de08-4c80-4d47-bafe-dd2b8f7d5f58/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Band midpoints are derived from ranges. Keep native partitions and avoid assuming independent cultures.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 1 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Yuan Ju Teoh; Wei Kitt Wong; Jessica Siew Kiong Ling; Sie Yon Lau (2025). Microalgae Model Training and Testing Datasets. Version 1. https://doi.org/10.17632/5gx78878rm.1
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
- **Content hash:** `c57ec671e2464a8a223dfb66bc5670cbd2b8b00ca2617c11fae2f16471229edb`
- **Processing hash:** `416dde3bcd1329ee8becfe6d06811f34c96e5b22820450eb4053f2d0217e68b1` | **metadata hash:** `da4001e603a980ab76deccf4c2298cc3ff822fbcab6d95c22dc036d1c23cb914`
