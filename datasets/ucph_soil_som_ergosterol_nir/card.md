# Datasheet — Soils — organic matter and ergosterol, NIR (UCPH)

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** ucph
- **Description:** UCPH soil SOM ergosterol NIR. v2.0 standardized NIRS package: 1 spectral source(s), 2 declared target(s). Auto-generated from dataset_card.json (verify before publication).
- **Keywords:** nir, v2, ucph
- **Contributor:** NIR soil

## Composition

- **Alignment:** sample level; 108 sample(s), 108 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | soil NIR reflectance | *Not specified.* | NIR | 400–2498 nm | 108 | 1050 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| SOM | target | numeric | *Not specified.* | n=108, missing=0, range 42.91–95.85, mean 85.43 ± 10.82 |
| Ergogdw | target | numeric | *Not specified.* | n=108, missing=0, range 53.72–434.1, mean 207.4 ± 85.49 |
| sample_no | metadata | numeric | *Not specified.* | n=108, missing=0, range 1–108, mean 54.5 ± 31.32 |
| license | metadata | categorical | *Not specified.* | n=108, missing=0, classes=1, top NOASSERTION (×108) |
| rights_status | metadata | categorical | *Not specified.* | n=108, missing=0, classes=1, top manual_review_needed (×108) |
| usage_scope | metadata | categorical | *Not specified.* | n=108, missing=0, classes=1, top internal_benchmark_only_until_license_review (×108) |
| public_release_allowed | metadata | categorical | *Not specified.* | n=108, missing=0, classes=1, top False (×108) |
| spectroscopy_type | metadata | categorical | *Not specified.* | n=108, missing=0, classes=1, top NIR (×108) |
| axis_unit | metadata | categorical | *Not specified.* | n=108, missing=0, classes=1, top nm (×108) |
| axis_min | metadata | numeric | *Not specified.* | n=108, missing=0, range 400–400, mean 400 ± 0 |
| axis_max | metadata | numeric | *Not specified.* | n=108, missing=0, range 2498–2498, mean 2498 ± 0 |
| n_points_original | metadata | numeric | *Not specified.* | n=108, missing=0, range 1050–1050, mean 1050 ± 0 |
| notes | metadata | categorical | *Not specified.* | n=108, missing=0, classes=1, top SOM measured as loss on ignition at 550 C, ergosterol determined through HPLC per UCPH page. (×108) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- *Not specified.* — kind `url`, access `open`, license *Not specified.*: `https://sid.erda.dk/share_redirect/cFmELMw2C6/NIR%20Soil.zip`
- *Not specified.* — kind `url`, access `manual`, license *Not specified.*: `https://ucphchemometrics.com/soilnir/`
- standardization script (maintainer-only) — kind `script`, access `manual`, license *Not specified.*: `source_to_standard.py`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Curation identity contract: Source sample from the MAT file; grouped by the source column retained in M. Exported multiplicity does not prove the number of scans averaged upstream.
- **Curated views:** M: 0 fields, Y: 2 fields, measurements: 0 fields, passport: 15 fields. Original variables and the versioned mapping are retained separately.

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
- **Content hash:** `86975c6ad9e82f432de392c4160f1719bef6a1fb72d64a54494617ed3fb25eba`
- **Processing hash:** `1e6606b1a300e04fabe1d154e1a8f849c0e725c97f02343407c9e6e06fe64fd1` | **metadata hash:** `a63b01569507bd9ba59f6f25a7fd768c8ed17e8468bc17a333ec4252ede74991`
