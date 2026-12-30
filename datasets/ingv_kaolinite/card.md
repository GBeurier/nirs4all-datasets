# Datasheet — INGV kaolinite laboratory spectra

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Geology & planetary materials
- **Description:** Laboratory reflectance of eight Sasso di Furbara kaolinite samples.
- **Keywords:** Geology & planetary materials, VSWIR
- **Contributor:** Marco, Solinas; musacchio, massimo; Silvestri, Malvina; Buongiorno, Maria Fabrizia; La Regina, Angelo; Falcone, Sergio

## Composition

- **Alignment:** sample level; 8 sample(s), 8 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | grid_1 | FieldSpec 4 Standard-Res | VSWIR | 350–2500 nm | 8 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| member | metadata | categorical | *Not specified.* | n=8, missing=0, classes=8, top SAMPLE_1/spc_kaolinite_1.mn.txt (×1) |
| acquisition_date | metadata | categorical | *Not specified.* | n=8, missing=0, classes=1, top 2024-01-31 (×8) |
| mode | metadata | categorical | *Not specified.* | n=8, missing=0, classes=1, top contact probe (×8) |
| site | metadata | categorical | *Not specified.* | n=8, missing=0, classes=1, top Sasso di Furbara (RM) Italy (×8) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Laboratory reflectance of eight Sasso di Furbara kaolinite samples.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- INGV Spectral Library — Kaolinite reference spectra from Sasso di Furbara (sample subset) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/21868998/files/images.zip?download=1`
- INGV Spectral Library — Kaolinite reference spectra from Sasso di Furbara (sample subset) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/21868998/files/metadata.csv?download=1`
- INGV Spectral Library — Kaolinite reference spectra from Sasso di Furbara (sample subset) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/21868998/files/spectra.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Coordinates describe the quarry. The eight spectra are not treatment groups.
- **Curated views:** M: 1 fields, Y: 0 fields, passport: 4 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Marco, Solinas; musacchio, massimo; Silvestri, Malvina; Buongiorno, Maria Fabrizia; La Regina, Angelo; Falcone, Sergio (2026). INGV Spectral Library — Kaolinite reference spectra from Sasso di Furbara (sample subset). Version v1. https://doi.org/10.5281/zenodo.21868998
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
- **Content hash:** `4f39ff44dd787a3bd9032a6b5ade5b48be51628c46ea72fd8ec805050d372425`
- **Processing hash:** `4d1eafa6842e545ca9b372daaa47411b3b08e274fb3bdf195bd31e0976a47924` | **metadata hash:** `91c286f2acb0cf87d0757fe0c316ef8525bf0478331f08453cfcba9495165a8a`
