# Datasheet — Tilden garden regional foliage means

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plant ecology & vegetation
- **Description:** Corrected and continuum-removed leaf spectra of California plants in a common garden.
- **Keywords:** Plant ecology & vegetation, VSWIR
- **Contributor:** Griffith, Daniel M

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 1262 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | continuum | FieldSpec 4 / FieldSpec Pro | VSWIR | 380–2450 nm | 631 | 2071 |
| X2 | corrected | FieldSpec 4 / FieldSpec Pro | VSWIR | 350–2500 nm | 631 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| CFP_Region | target | categorical | *Not specified.* | n=631, missing=0, classes=12, top Sierran (×88) |
| OTU | metadata | categorical | *Not specified.* | n=631, missing=0, classes=244, top Arctostaphylos (×83) |
| Species | target | categorical | *Not specified.* | n=631, missing=0, classes=518, top Arctostaphylos uva-ursi (×7) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Corrected and continuum-removed leaf spectra of California plants in a common garden.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset: Variation in leaf reflectance spectra across the California flora partitioned by evolutionary history, geographic origin, and deep time — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/7537164/files/Griffith-etal-2022-Tilden-ASD-spectra-corrected-means-continuum-removal.csv?download=1`
- Dataset: Variation in leaf reflectance spectra across the California flora partitioned by evolutionary history, geographic origin, and deep time — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/7537164/files/Griffith-etal-2022-Tilden-ASD-spectra-corrected-means.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Floristic regions describe taxon provenance, not measurement sites. Means are aggregated at region by taxon level.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 2 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Griffith, Daniel M (2023). Dataset: Variation in leaf reflectance spectra across the California flora partitioned by evolutionary history, geographic origin, and deep time. Version 1. https://doi.org/10.5281/zenodo.7537164
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *No related publication.*

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `02469e78e850e48e3d8b4d9447ca5dbcf7989ea81f7d6a09db11e2f905f5551a`
- **Processing hash:** `3661ed38261eae5968024c249bccbf4ae3ea136e1f52692a8040d5d7681f9f25` | **metadata hash:** `f1e7d3b1eb5c67b7e1a9f9b07d3c79d5f110df1985781fa499290888c2d7d2f1`
