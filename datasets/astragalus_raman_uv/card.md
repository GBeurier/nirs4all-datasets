# Datasheet — Raman and UV spectra of Astragalus roots

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Pharmaceutical & forensic
- **Description:** Raman and UV absorption series of powdered root extracts with declared Chinese provenance codes.
- **Keywords:** Pharmaceutical & forensic, Raman
- **Contributor:** Yinsheng Zhang

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 80 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | raman | ProttezRaman-D3 | Raman | 100–4278 cm-1 | 40 | 2090 |
| X2 | uv | T6 New Century | UV-Vis | 200–800 nm | 40 | 601 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| code | metadata | numeric | *Not specified.* | n=80, missing=0, range 0–3, mean 1.5 ± 1.125 |
| origin | target | categorical | *Not specified.* | n=80, missing=0, classes=4, top Inner Mongolia (×20) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Raman and UV absorption series of powdered root extracts with declared Chinese provenance codes.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Raman and UV spectra of radix astragali — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/c2gdkcwvnj/files/2617d39c-1507-462a-a72b-99515e01fe4c/file_downloaded`
- Raman and UV spectra of radix astragali — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/c2gdkcwvnj/files/8e56cd8d-e9f7-425a-af57-578514540efb/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Only 40 rows per instrument are supplied despite the reported 160 samples. No individual cross-instrument identifier.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 1 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Yinsheng Zhang (2021). Raman and UV spectra of radix astragali. Version 2. https://doi.org/10.17632/c2gdkcwvnj.2
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *No related publication.*

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `f8cea77273127afc19f93de42216d53bf74b35f4996599cd0494a07923bf56e7`
- **Processing hash:** `815c3547cf6d93c249f66c55dfea8861532d93149c0b138d5e22708c4853f797` | **metadata hash:** `6223f1e7d794c2041568a473375c3613c5c34854b39f09f026ae6e6d05caa105`
