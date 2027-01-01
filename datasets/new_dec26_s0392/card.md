# Datasheet — Arctic and alpine tundra nutrients

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plants and forests
- **Description:** NIR · Plants and forests. 3 spectral block(s) in the reviewed conversion of S0392. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0392, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 572 sample(s), 1267 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Carbon .zip | *Not specified.* | NIR | 350–2500 nm | 424 | 2151 |
| X2 | Nitrogen .zip | *Not specified.* | NIR | 350–2500 nm | 552 | 2151 |
| X3 | Phosphorus .zip | *Not specified.* | NIR | 350–2500 nm | 291 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Sample_ID | metadata | text | *Not specified.* | *Not specified.* |
| C | target | numeric | % | n=1267, missing=843, range 32.56–56.22, mean 46.05 ± 2.833 |
| C_perDW | metadata | numeric | *Not specified.* | *Not specified.* |
| Season | metadata | text | *Not specified.* | *Not specified.* |
| Functional_group | metadata | text | *Not specified.* | *Not specified.* |
| Method_C | metadata | text | *Not specified.* | *Not specified.* |
| Species | metadata | text | *Not specified.* | *Not specified.* |
| Origin | metadata | text | *Not specified.* | *Not specified.* |
| River_catchment_Fennoscandia_only | metadata | text | *Not specified.* | *Not specified.* |
| Habitat_Alps_only | metadata | text | *Not specified.* | *Not specified.* |
| split_group | metadata | numeric | *Not specified.* | *Not specified.* |
| profile_across_views | metadata | numeric | *Not specified.* | *Not specified.* |
| description_conflict | metadata | text | *Not specified.* | *Not specified.* |
| N | target | numeric | % | n=1267, missing=715, range 0.3355–6.013, mean 2.335 ± 1.077 |
| N_perDW | metadata | numeric | *Not specified.* | *Not specified.* |
| Method_N | metadata | text | *Not specified.* | *Not specified.* |
| P | target | numeric | % | n=1267, missing=977, range 0.04037–0.6961, mean 0.208 ± 0.129 |
| P_perDW | metadata | numeric | *Not specified.* | *Not specified.* |
| Method_P | metadata | text | *Not specified.* | *Not specified.* |
| negative_P | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- Arctic and alpine tundra nutrients — kind `url`, access `open`, license *Not specified.*: `https://doi.org/10.18710/cxrcuw`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The source review covers a subset of the original material.
- **Curated views:** *Not specified.*. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** *Not specified.*
- **Access policy:** Consult the original provider for its terms. The local conversion is restricted.

### Related publications

- *No related publication.*

## Distribution

- **License:** LicenseRef-LocalOnly
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** No redistribution grant for the assembled material.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `*Not specified.*`
- **Processing hash:** `a75dff5ac767001a3d30b4b8f0f84eeef4c804ef2daef30b59cef1b052a79ac3` | **metadata hash:** `35e9ed49abdff4e35f6fe1704a08f65b41e2a91f5a41ac6490cfadeb47c37c45`
