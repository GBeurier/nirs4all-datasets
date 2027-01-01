# Datasheet — CHSOS • Pigments Checker

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Cultural heritage
- **Description:** Raman · Cultural heritage. 33 spectral block(s) in the reviewed conversion of S0155. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0155, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; *Not specified.* sample(s), 123 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | X1 | *Not specified.* | Raman | 119.9–2000 none | 2 | 1794 |
| X2 | X2 | *Not specified.* | Raman | 120–1700 none | 36 | 951 |
| X3 | X3 | *Not specified.* | Raman | 119.5–1700 none | 20 | 1460 |
| X4 | X4 | *Not specified.* | Raman | 119.3–2000 none | 5 | 1171 |
| X5 | X5 | *Not specified.* | Raman | 120.2–1900 none | 2 | 970 |
| X6 | X6 | *Not specified.* | Raman | 119.9–1700 none | 2 | 951 |
| X7 | X7 | *Not specified.* | Raman | 119.3–1700 none | 2 | 845 |
| X8 | X8 | *Not specified.* | Raman | 120.6–1700 none | 6 | 845 |
| X9 | X9 | *Not specified.* | Raman | 119.6–1200 none | 1 | 936 |
| X10 | X10 | *Not specified.* | Raman | 119.5–1700 none | 7 | 1461 |
| X11 | X11 | *Not specified.* | Raman | 120.6–1700 none | 7 | 846 |
| X12 | X12 | *Not specified.* | Raman | 120.4–3125 none | 1 | 3395 |
| X13 | X13 | *Not specified.* | Raman | 2600–3125 none | 1 | 432 |
| X14 | X14 | *Not specified.* | Raman | 120.4–1800 none | 2 | 1568 |
| X15 | X15 | *Not specified.* | Raman | 120.4–1700 none | 1 | 1391 |
| X16 | X16 | *Not specified.* | Raman | 120.5–1925 none | 1 | 1942 |
| X17 | X17 | *Not specified.* | Raman | 119.6–1800 none | 1 | 1032 |
| X18 | X18 | *Not specified.* | Raman | 120.4–1800 none | 1 | 907 |
| X19 | X19 | *Not specified.* | Raman | 120–1700 none | 1 | 1385 |
| X20 | X20 | *Not specified.* | Raman | 119.9–2000 none | 1 | 1793 |
| X21 | X21 | *Not specified.* | Raman | 119.9–1700 none | 1 | 1458 |
| X22 | X22 | *Not specified.* | Raman | 119.6–1764 none | 1 | 1010 |
| X23 | X23 | *Not specified.* | Raman | 120.4–1800 none | 1 | 906 |
| X24 | X24 | *Not specified.* | Raman | 120–3124 none | 7 | 2305 |
| X25 | X25 | *Not specified.* | Raman | 120.1–3126 none | 1 | 2103 |
| X26 | X26 | *Not specified.* | Raman | 120.3–3125 none | 1 | 4048 |
| X27 | X27 | *Not specified.* | Raman | 120.3–3125 none | 3 | 4046 |
| X28 | X28 | *Not specified.* | Raman | 119.7–3125 none | 2 | 2285 |
| X29 | X29 | *Not specified.* | Raman | 120.2–3126 none | 2 | 2101 |
| X30 | X30 | *Not specified.* | Raman | 120.3–3126 none | 1 | 2099 |
| X31 | X31 | *Not specified.* | Raman | 120.3–2447 none | 1 | 3133 |
| X32 | X32 | *Not specified.* | Raman | 120.4–3125 none | 1 | 2083 |
| X33 | X33 | *Not specified.* | Raman | 120.1–3125 none | 1 | 3990 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| sg_label | metadata | text | *Not specified.* | *Not specified.* |
| sg_method | metadata | text | *Not specified.* | *Not specified.* |
| sg_colour | target | categorical | *Not specified.* | n=123, missing=2, classes=7, — |
| sg_laser_wl | target | categorical | *Not specified.* | n=123, missing=0, classes=3, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- CHSOS • Pigments Checker — kind `url`, access `manual`, license *Not specified.*: `https://effemm2.de/spectragryph/down_databases.html`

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
- **Processing hash:** `93f24420ed3539f537b9c794976eb59ac396323ca805daf25fcfcb2f873da3bd` | **metadata hash:** `ef6d187bb37181852397891745fabefdaf4178063a5fa1372a6e5765b47560ed`
