# Datasheet — Fresh and dry boreal lichens

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plant ecology & vegetation
- **Description:** Paired biconical reflectance measurements on 83 specimens from southern Finland.
- **Keywords:** Plant ecology & vegetation, VSWIR
- **Contributor:** Nea Kuusinen; Jussi Juola; Bijay Karki; Soili Stenroos; Miina Rautiainen

## Composition

- **Alignment:** sample level; 83 sample(s), 166 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 2–2 (mean 2).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | reflectance | FieldSpec 4 | VSWIR | 350–2500 nm | 166 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| taxon | target | categorical | *Not specified.* | n=166, missing=0, classes=12, top Cetraria_islandica (×20) |
| condition | target | categorical | *Not specified.* | n=166, missing=0, classes=2, top dry (×83) |
| number | metadata | categorical | *Not specified.* | n=166, missing=0, classes=10, top 1 (×24) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Paired biconical reflectance measurements on 83 specimens from southern Finland.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Reflectance spectra of common boreal ground lichen species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/k482pn3gp4/files/d3e2747e-bc6e-4406-b3d5-1b6ac7450f9d/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Group both states by specimen. One pair has identical values.
- **Curated views:** M: 2 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Nea Kuusinen; Jussi Juola; Bijay Karki; Soili Stenroos; Miina Rautiainen (2022). Reflectance spectra of common boreal ground lichen species. Version 1. https://doi.org/10.17632/k482pn3gp4.1
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.rse.2020.111955](https://doi.org/10.1016/j.rse.2020.111955)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `573f96f81435971d5c9400331f694106bb5ea8b59b300405540526b112fed0bc`
- **Processing hash:** `6f584d60f336994cb3e1249c59cdda6fcb9019d027b186580972012ca6f85047` | **metadata hash:** `61227459c4f4303b63dd8a24f6004650760f91781261d0a306de150b491a433f`
