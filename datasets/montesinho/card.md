# Datasheet — Montesinho vegetation reflectance

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plant ecology & vegetation
- **Description:** Montesinho vegetation reflectance. Measured source exports on separate native grids.
- **Keywords:** Plant ecology & vegetation, VSWIR
- **Contributor:** Rodrigues de Almeida, Cátia; Pôças, Isabel; Alírio, João; Arenas-Castro, Salvador; C. Campos, João; Garcia, Nuno; Sillero, Neftalí; Teodoro, Ana Cláudia

## Composition

- **Alignment:** sample level; 313 sample(s), 538 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–2 (mean 1.719).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | reflectance | *Not specified.* | VSWIR | 350–2500 nm | 538 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| taxon_code | target | categorical | *Not specified.* | n=313, missing=0, classes=15, top CastSat (×30) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Montesinho vegetation reflectance. Measured source exports on separate native grids.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Spectral library of plant species from Montesinho Natural Park in Portugal — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/10798148/files/Spectrum.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Retain acquisition groups and the original signal convention. Experimental settings are not independent reference assays.
- **Curated views:** M: 0 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Rodrigues de Almeida, Cátia; Pôças, Isabel; Alírio, João; Arenas-Castro, Salvador; C. Campos, João; Garcia, Nuno; Sillero, Neftalí; Teodoro, Ana Cláudia (2024). Spectral library of plant species from Montesinho Natural Park in Portugal. Version v2. https://doi.org/10.5281/zenodo.10798148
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
- **Content hash:** `88e831198e6fabafeac8e0811bd3f834c15dfd86e7de1c7797632c553f3b12f0`
- **Processing hash:** `d8e571af68dc988282a6f4ad9f11e3bcf5b77c8d2a92ec663c58e3a6853588e4` | **metadata hash:** `a80926b1d36f936766e595d77378712bf366cbdf0c87af853f4bb54369fcd111`
