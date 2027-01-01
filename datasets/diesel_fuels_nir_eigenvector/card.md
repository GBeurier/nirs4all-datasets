# Datasheet — Diesel fuels — NIR (Eigenvector)

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** diesel
- **Description:** Diesel fuels NIR Eigenvector. v2.0 standardized NIRS package: 1 spectral source(s), 7 declared target(s). Auto-generated from dataset_card.json (verify before publication).
- **Keywords:** nir, v2, diesel
- **Contributor:** Eigenvector data sets

## Composition

- **Alignment:** sample level; 784 sample(s), 784 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | diesel_spec | unknown | NIR | 750–1550 nm | 784 | 401 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| BP50 | target | numeric | *Not specified.* | n=784, missing=389, range 182–297, mean 258.4 ± 20.72 |
| CN | target | numeric | *Not specified.* | n=784, missing=403, range 36.9–61.3, mean 49.16 ± 3.52 |
| D4052 | target | numeric | *Not specified.* | n=784, missing=389, range 0.7818–0.8728, mean 0.8446 ± 0.01542 |
| FLASH | target | numeric | *Not specified.* | n=784, missing=389, range 23–96, mean 62.43 ± 8.648 |
| FREEZE | target | numeric | *Not specified.* | n=784, missing=389, range -59.5–6.6, mean -14.01 ± 11.68 |
| TOTAL | target | numeric | *Not specified.* | n=784, missing=389, range 8.3–47.2, mean 30.75 ± 6.759 |
| VISC | target | numeric | *Not specified.* | n=784, missing=389, range 1.12–4.05, mean 2.517 ± 0.5284 |
| source_sample_label | metadata | categorical | *Not specified.* | n=784, missing=0, classes=784, top 17366 (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- Provider page and access terms — kind `url`, access `manual`, license *Not specified.*: `https://eigenvector.com/resources/data-sets/`
- *Not specified.* — kind `url`, access `manual`, license *Not specified.*: `https://eigenvector.com/wp-content/uploads/2019/06/SWRI_Diesel_NIR_CSV.zip`
- standardization script (maintainer-only) — kind `script`, access `manual`, license *Not specified.*: `source_to_standard.py`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Curation identity contract: Sample identifier declared in M
- **Curated views:** M: 0 fields, Y: 7 fields, measurements: 0 fields, passport: 5 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Research and benchmarking; private use only.
- **Access policy:** Manual download / private-use-only per source.

### Related publications

- *No related publication.*

## Distribution

- **License:** LicenseRef-not-cleared
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** license unknown, redistribution not cleared
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.2.0 | **schema/protocol:** 2.0
- **Content hash:** `9f00c564cc9223f3d8e28be547fad99da5f18589166d1f95c889cc057cbc093c`
- **Processing hash:** `33e1a14e2f0d6a3edf6a888475656e5c4c3c5caa59e6a270a5b021c5cd7d377c` | **metadata hash:** `b075c50fe73bba5ba644abec7e9565d44aeb48ab4ce3751822c58174ac9abeb6`
