# Datasheet — 4TU yeast in a bioreactor

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Microbiology and bioprocessing
- **Description:** Raman · Microbiology and bioprocessing. 9 spectral block(s) in the reviewed conversion of S0519. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0519, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 129 sample(s), 554 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Raman 1 min | Kaiser Raman RXN2 | Raman | 100–3425 cm-1 | 65 | 3326 |
| X2 | Raman 2 min | Kaiser Raman RXN2 | Raman | 100–3425 cm-1 | 65 | 3326 |
| X3 | Raman 4 min | Kaiser Raman RXN2 | Raman | 100–3425 cm-1 | 65 | 3326 |
| X4 | Raman 6 min | Kaiser Raman RXN2 | Raman | 100–3425 cm-1 | 65 | 3326 |
| X5 | Raman 8 min | Kaiser Raman RXN2 | Raman | 100–3425 cm-1 | 65 | 3326 |
| X6 | Raman 10 min | Kaiser Raman RXN2 | Raman | 100–3425 cm-1 | 51 | 3326 |
| X7 | Supplemented Biomass [g/L] | Kaiser Raman RXN2 | Raman | 350–1800 cm-1 | 46 | 1451 |
| X8 | Supplemented Ethanol [mM] | Kaiser Raman RXN2 | Raman | 350–1800 cm-1 | 69 | 1451 |
| X9 | Supplemented Glucose [mM] | Kaiser Raman RXN2 | Raman | 350–1800 cm-1 | 63 | 1451 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Glucose [mM] | target | numeric | mM | n=554, missing=150, range —, mean *Not specified.* ± *Not specified.* |
| Ethanol [mM] | target | numeric | mM | n=554, missing=109, range —, mean *Not specified.* ± *Not specified.* |
| Biomass [g/L] | target | numeric | g/L | n=554, missing=132, range —, mean *Not specified.* ± *Not specified.* |
| source_label | metadata | text | *Not specified.* | *Not specified.* |
| source_member | metadata | text | *Not specified.* | *Not specified.* |
| reference_member | metadata | text | *Not specified.* | *Not specified.* |
| partition | metadata | text | *Not specified.* | *Not specified.* |
| standard_only | metadata | numeric | *Not specified.* | n=554, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| group_id | metadata | text | *Not specified.* | *Not specified.* |
| first_observation_id | metadata | text | *Not specified.* | *Not specified.* |
| window_minutes | metadata | numeric | *Not specified.* | n=554, missing=178, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- 4TU yeast in a bioreactor — kind `url`, access `open`, license *Not specified.*: `https://doi.org/10.4121/4fbcf35e-1954-48a4-a2a3-693e19c753e7`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** *Not specified.*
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
- **Processing hash:** `6f7bd7562a84f4d52c3603dc97bb8a9d74c6f48ae6f9c3a6214519b04fbbaa3e` | **metadata hash:** `0b3d168ebdcc6a523ac87155228bcf13bebdf8850708b2cdc899c39c1c119644`
