# Datasheet — Repeated reflectance of one Danziger Kantapfel apple tree

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plant ecology & vegetation
- **Description:** Repeated reflectance of one Danziger Kantapfel apple tree. Native measured series, with the original sampling retained.
- **Keywords:** Plant ecology & vegetation, VSWIR
- **Contributor:** Braun, Andreas; Häußler, Joshua; Ziegler, Hannes; Zeidler, Alma; Schober, Tamara; Hochschild, Volker

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 1110 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Leaf reflectance | Spectral Evolution SR-3500 | VSWIR | 350–2500 nm | 1110 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| session_date | metadata | categorical | *Not specified.* | n=1110, missing=0, classes=37, top 20240507 (×30) |
| export_equal | metadata | categorical | *Not specified.* | n=1110, missing=0, classes=2, top no (×630) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- A Multi-Temporal Field Spectroscopy Dataset of Apple Leaf Reflectance for Tree Vitality Monitoring — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/22143346/files/SR-3500-preprocessed.zip?download=1`
- A Multi-Temporal Field Spectroscopy Dataset of Apple Leaf Reflectance for Tree Vitality Monitoring — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/22143346/files/SR-3500-raw.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** One tree. Filenames identify sessions and acquisitions, not leaves or independent trees.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Braun, Andreas; Häußler, Joshua; Ziegler, Hannes; Zeidler, Alma; Schober, Tamara; Hochschild, Volker (2026). A Multi-Temporal Field Spectroscopy Dataset of Apple Leaf Reflectance for Tree Vitality Monitoring. Version 1.0.0. https://doi.org/10.5281/zenodo.22143346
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
- **Content hash:** `9e64ac657a551774634a11c2e5d7477485b2d1f51e1574feab3c6b214224760c`
- **Processing hash:** `cde188eb35fe233e118c0d23be929601f69b3b6110e9333e951af5b16cd4511a` | **metadata hash:** `287cfdc5bde818f21e1c57f401941ea50a0beba31de0dce6674903df7af8f24c`
