# Datasheet — EthanolLevel — spirit spectra (UCR/UEA)

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** timeseries
- **Description:** spiritueux_whisky_bouteille_taux_ethanol_ts. v2.0 standardized NIRS package: 1 spectral source(s), 1 declared target(s). Auto-generated from dataset_card.json (verify before publication).
- **Keywords:** nir, v2, timeseries
- **Contributor:** timeseries_classif_nirs_database

## Composition

- **Alignment:** sample level; 1004 sample(s), 1004 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | recovered_spectra | unknown | UV-Vis | 226–1101 nm | 1004 | 1751 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| taux_ethanol | target | numeric | *Not specified.* | n=1004, missing=0, range 0–3, mean 1.498 ± 1.119 |
| ID_sample | metadata | categorical | *Not specified.* | n=1004, missing=0, classes=1004, top EthanolLevel_train_0001 (×1) |
| SpectralRep | metadata | numeric | *Not specified.* | n=1004, missing=0, range 1–1, mean 1 ± 0 |
| dataset | metadata | categorical | *Not specified.* | n=1004, missing=0, classes=1, top EthanolLevel (×1004) |
| product | metadata | categorical | *Not specified.* | n=1004, missing=0, classes=1, top spiritueux_whisky_bouteille (×1004) |
| trait_header | metadata | categorical | *Not specified.* | n=1004, missing=0, classes=1, top taux_ethanol (×1004) |
| trait_description | metadata | categorical | *Not specified.* | n=1004, missing=0, classes=1, top Niveau d'alcool du spiritueux. (×1004) |
| split | metadata | categorical | *Not specified.* | n=1004, missing=0, classes=2, top train (×504) |
| spectro | metadata | categorical | *Not specified.* | n=1004, missing=0, classes=1, top vibrational spectroscopy (×1004) |
| raw_label | metadata | categorical | *Not specified.* | n=1004, missing=0, classes=4, top 1 (×252) |
| reference_value | metadata | numeric | *Not specified.* | n=1004, missing=0, range 35–45, mean 39.49 ± 3.64 |
| class_index | metadata | categorical | *Not specified.* | n=1004, missing=0, classes=4, top 0 (×252) |
| dimensions | metadata | numeric | *Not specified.* | n=1004, missing=0, range 1–1, mean 1 ± 0 |
| feature_count_per_dimension | metadata | numeric | *Not specified.* | n=1004, missing=0, range 1751–1751, mean 1751 ± 0 |
| wavelength_note | metadata | categorical | *Not specified.* | n=1004, missing=0, classes=1, top Axe spectral applique sur 226.0-1101.0 nm avec un pas de 0.5 nm, coherent avec 1751 variables. (×1004) |
| source_zip | metadata | categorical | *Not specified.* | n=1004, missing=0, classes=1, top https://www.timeseriesclassification.com/aeon-toolkit/EthanolLevel.zip (×1004) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- **original** (documented, not applied): train: 504, test: 500

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- *Not specified.* — kind `url`, access `open`, license *Not specified.*: `https://www.timeseriesclassification.com/aeon-toolkit/EthanolLevel.zip`
- *Not specified.* — kind `url`, access `open`, license *Not specified.*: `https://www.timeseriesclassification.com/description.php?Dataset=EthanolLevel`
- standardization script (maintainer-only) — kind `script`, access `manual`, license *Not specified.*: `source_to_standard.py`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Curation identity contract: Sample identifier declared in M; Spectral declaration for X: The common source study uses a StellarNet BLACKComet-SR spectrometer with 226 to 1101.5 nm coverage. This catalog keeps the provided axis and does not reconstruct missing coordinates or alter the declared partitions. Evidence: https://www.timeseriesclassification.com/description.php?Dataset=EthanolConcentration, https://www.timeseriesclassification.com/description.php?Dataset=EthanolLevel
- **Curated views:** M: 0 fields, Y: 1 fields, passport: 21 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Research and benchmarking; private use only.
- **Access policy:** Manual download / private-use-only per source.

### Related publications

- *No related publication.*

## Distribution

- **License:** LicenseRef-not-cleared
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** Recovered from local initial-source exports; rights not cleared for redistribution.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.2.1 | **schema/protocol:** 2.0
- **Content hash:** `9da9f21a3049ea87af094651611a6eced28256b30d93cfd42460e2e00bad931e`
- **Processing hash:** `0f5049fcefe9cd68972685a3f820fbca9dd431160117a48447c58e81ef0ae774` | **metadata hash:** `c59d4cb1b598bfdf90311f0be11d7e45744272f628696ea3ce216d9049f5c3c4`
