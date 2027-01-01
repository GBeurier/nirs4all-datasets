# Datasheet — Carbon and nitrogen isotopes

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Medicine and biology
- **Description:** NIR · Medicine and biology. 1 spectral block(s) in the reviewed conversion of S0278. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0278, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 274 sample(s), 822 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 3–3 (mean 3).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | isotopes | FieldSpec 3 | NIR | 350–2500 nm | 822 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Sample | metadata | text | *Not specified.* | *Not specified.* |
| folded | metadata | text | *Not specified.* | *Not specified.* |
| lab_sample | metadata | text | *Not specified.* | *Not specified.* |
| d13c | target | numeric | ‰ | n=822, missing=183, range —, mean *Not specified.* ± *Not specified.* |
| d15n | target | numeric | ‰ | n=822, missing=183, range —, mean *Not specified.* ± *Not specified.* |
| perc_c | target | numeric | % | n=822, missing=183, range —, mean *Not specified.* ± *Not specified.* |
| perc_n | target | numeric | % | n=822, missing=183, range —, mean *Not specified.* ± *Not specified.* |
| cn_ratio | target | numeric | 1 | n=822, missing=183, range —, mean *Not specified.* ± *Not specified.* |
| has_isotope_reference | metadata | numeric | *Not specified.* | n=822, missing=0, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- Carbon and nitrogen isotopes — kind `url`, access `manual`, license *Not specified.*: `https://doi.org/10.18710/5px1gj`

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
- **Processing hash:** `a09d94354fa7ba46f4883c010625b35bfd1fc7d896542664941796e4b134af7c` | **metadata hash:** `b0969877b8e9092508bcfe256f9926b74fcdaedb34ab136c970c5365309601a3`
