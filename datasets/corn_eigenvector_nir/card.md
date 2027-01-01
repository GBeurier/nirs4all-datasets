# Datasheet — Corn — NIR, three instruments (Eigenvector)

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** corn
- **Description:** CORN Eigenvector NIR. v2.0 standardized NIRS package: 3 spectral source(s), 4 declared target(s). Auto-generated from dataset_card.json (verify before publication).
- **Keywords:** nir, v2, corn
- **Contributor:** Eigenvector CORN

## Composition

- **Alignment:** sample level; 80 sample(s), 240 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | m5spec | m5 | NIR | 1100–2498 nm | 80 | 700 |
| X2 | mp5spec | mp5 | NIR | 1100–2498 nm | 80 | 700 |
| X3 | mp6spec | mp6 | NIR | 1100–2498 nm | 80 | 700 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Moisture | target | numeric | *Not specified.* | n=80, missing=0, range 9.377–10.99, mean 10.23 ± 0.3804 |
| Oil | target | numeric | *Not specified.* | n=80, missing=0, range 3.088–3.832, mean 3.498 ± 0.177 |
| Protein | target | numeric | *Not specified.* | n=80, missing=0, range 7.654–9.711, mean 8.668 ± 0.4986 |
| Starch | target | numeric | *Not specified.* | n=80, missing=0, range 62.83–66.47, mean 64.7 ± 0.8207 |
| source_dataset | metadata | categorical | *Not specified.* | n=80, missing=0, classes=1, top Eigenvector corn.mat (×80) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- *Not specified.* — kind `url`, access `manual`, license *Not specified.*: `https://www.eigenvector.com/data/`
- *Not specified.* — kind `url`, access `manual`, license *Not specified.*: `https://www.eigenvector.com/data/Corn/`
- *Not specified.* — kind `url`, access `manual`, license *Not specified.*: `https://eigenvector.com/wp-content/uploads/2019/06/corn.mat_.zip`
- *Not specified.* — kind `url`, access `manual`, license *Not specified.*: `https://www.eigenvector.com/data/Corn/corn.mat`
- standardization script (maintainer-only) — kind `script`, access `manual`, license *Not specified.*: `source_to_standard.py`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Curation identity contract: Sample identifier declared in M
- **Curated views:** M: 0 fields, Y: 4 fields, measurements: 0 fields, passport: 6 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Research and benchmarking; private use only.
- **Access policy:** Manual download / private-use-only per source.

### Related publications

- *No related publication.*

## Distribution

- **License:** LicenseRef-not-cleared
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** Eigenvector page says the data are available for download but no explicit redistribution license was detected.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.2.0 | **schema/protocol:** 2.0
- **Content hash:** `fad668163949b7af553784388bfaa896eec3b9482f81df360b0d9957e430d671`
- **Processing hash:** `f7050a1f4da0271292b2c323010550cc688ce830c94a24b7035c4e1491f916c8` | **metadata hash:** `4ce4144a0d52284ab662e7361f265c51908e28715ecbe61fd4906d7cd1ec2336`
