# Datasheet — GitHub - jianlin-cheng/SERSFormer2: Deep learning methods for multi-pesticide detection from SERS data · GitHub

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food and beverages
- **Description:** Raman · Food and beverages. 3 spectral block(s) in the reviewed conversion of S0621. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0621, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 33 sample(s), 33 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | X1 | *Not specified.* | Raman | 500.9–2000 cm-1 | 15 | 1556 |
| X2 | X2 | *Not specified.* | Raman | 500.7–2000 cm-1 | 3 | 1556 |
| X3 | X3 | *Not specified.* | Raman | 500.3–2000 cm-1 | 15 | 1556 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| matrix | metadata | text | *Not specified.* | *Not specified.* |
| mixture | target | categorical | *Not specified.* | n=33, missing=0, classes=3, — |
| nominal_ppm | target | numeric | ppm | n=33, missing=0, range 0–10, mean 3.364 ± 3.571 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- GitHub - jianlin-cheng/SERSFormer2: Deep learning methods for multi-pesticide detection from SERS data · GitHub — kind `url`, access `manual`, license *Not specified.*: `https://github.com/jianlin-cheng/SERSFormer2`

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
- **Processing hash:** `0da47d19ff3d24d05fc92b9323e2cc65bc2b58d3b777f8fdd41089dff42b4e36` | **metadata hash:** `5d1cf395dd9371b347ccf1ad76a030bdcd3e782547707b96433d398bffc74261`
