# Datasheet — Wheat kernels — NIR transmittance (UCPH)

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** ucph
- **Description:** UCPH wheat kernel NIT. v2.0 standardized NIRS package: 1 spectral source(s), 1 declared target(s). Auto-generated from dataset_card.json (verify before publication).
- **Keywords:** nir, v2, ucph
- **Contributor:** Wheat Kernels

## Composition

- **Alignment:** sample level; 523 sample(s), 523 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | single wheat kernel NIT | *Not specified.* | NIR | 850–1048 nm | 523 | 100 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Y_reference | target | numeric | *Not specified.* | n=523, missing=0, range 6.77–16.95, mean 9.958 ± 1.604 |
| original_split | metadata | categorical | *Not specified.* | n=523, missing=0, classes=2, top calibration (×415) |
| license | metadata | categorical | *Not specified.* | n=523, missing=0, classes=1, top NOASSERTION (×523) |
| rights_status | metadata | categorical | *Not specified.* | n=523, missing=0, classes=1, top manual_review_needed (×523) |
| usage_scope | metadata | categorical | *Not specified.* | n=523, missing=0, classes=1, top internal_benchmark_only_until_license_review (×523) |
| public_release_allowed | metadata | categorical | *Not specified.* | n=523, missing=0, classes=1, top False (×523) |
| spectroscopy_type | metadata | categorical | *Not specified.* | n=523, missing=0, classes=1, top NIT (×523) |
| axis_unit | metadata | categorical | *Not specified.* | n=523, missing=0, classes=1, top nm (×523) |
| axis_min | metadata | numeric | *Not specified.* | n=523, missing=0, range 850–850, mean 850 ± 0 |
| axis_max | metadata | numeric | *Not specified.* | n=523, missing=0, range 1048–1048, mean 1048 ± 0 |
| n_points_original | metadata | numeric | *Not specified.* | n=523, missing=0, range 100–100, mean 100 ± 0 |
| notes | metadata | categorical | *Not specified.* | n=523, missing=0, classes=1, top Public UCPH/ERDA dataset, local readme does not state explicit redistribution license or semantic name of Y variable. (×523) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- *Not specified.* — kind `url`, access `open`, license *Not specified.*: `https://sid.erda.dk/share_redirect/dLQ6VHNshw/Wheat%20kernels%20.zip`
- *Not specified.* — kind `url`, access `manual`, license *Not specified.*: `https://ucphchemometrics.com/datasets/`
- standardization script (maintainer-only) — kind `script`, access `manual`, license *Not specified.*: `source_to_standard.py`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Curation identity contract: Sample identifier declared in M
- **Curated views:** M: 0 fields, Y: 1 fields, measurements: 0 fields, passport: 16 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Research and benchmarking; private use only.
- **Access policy:** Manual download / private-use-only per source.

### Related publications

- *No related publication.*

## Distribution

- **License:** LicenseRef-not-cleared
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** No explicit redistribution license found on checked UCPH/ERDA source.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.2.0 | **schema/protocol:** 2.0
- **Content hash:** `ffd6bca16fca15a66a46a18bc40b37e65b5a8b792c840448df2d2b513a004e43`
- **Processing hash:** `83abcad946429a759b7d4b85337d724c8bcb69585e44fde52b17a063cddd226c` | **metadata hash:** `5f824dd87122de914f7c15fc43a1b456108957c5b4d08c6fa18659bdc6ac61f9`
