# Datasheet — Munsell soil color chart: A hyperspectral dataset

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Materials and textiles
- **Description:** NIR · Materials and textiles. 1 spectral block(s) in the reviewed conversion of S0679. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0679, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 443 sample(s), 443 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | endmembers | IQ | VSWIR | 397.3–1004 nm | 443 | 204 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| page | metadata | categorical | *Not specified.* | n=443, missing=0, classes=13, — |
| chart_label | metadata | categorical | *Not specified.* | n=443, missing=0, classes=443, — |
| munsell_value | target | numeric | *Not specified.* | n=443, missing=0, range 2–9.5, mean 5.459 ± 1.939 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Munsell soil color chart: A hyperspectral dataset — kind `url`, access `open`, license *Not specified.*: `https://zenodo.org/records/8143355`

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
- **Processing hash:** `4c26acc284d7f02e5b7e7e3009574e131094fbd5ac9fa142e37ae9cd540a7090` | **metadata hash:** `24cee908f77101431a429543444d822ef9ceb5218e6aff6f55b34ea9bcbb57a8`
