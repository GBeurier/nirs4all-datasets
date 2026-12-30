# Datasheet — Diesel fuel system cleaner ATR reference

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Fuels
- **Description:** A single measured liquid cleaner reference, decoded with the source JCAMP factors and no clipping.
- **Keywords:** Fuels, MIR
- **Contributor:** mohd rashidi abdull manap; Noor Hanaliza Nandzori

## Composition

- **Alignment:** sample level; 1 sample(s), 1 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Cleaner ATR | IRTracer-100 | MIR | 399.3–4000 cm-1 | 1 | 1868 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| material_code | metadata | categorical | *Not specified.* | n=1, missing=0, classes=1, top MZ100722EX (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Analysis of Diesel Fuel System Cleaner by ATR-FTIR — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/nvrsdzxwx9/files/822edee9-90e1-4e5c-83c0-b229ae544eb1/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Isolated spectrum without a target. Percent scale inferred from the JCAMP extrema. Not a concentration series.
- **Curated views:** M: 0 fields, Y: 0 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. mohd rashidi abdull manap; Noor Hanaliza Nandzori (2018). Analysis of Diesel Fuel System Cleaner by ATR-FTIR. Version 1. https://doi.org/10.17632/nvrsdzxwx9.1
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
- **Content hash:** `b13770d3988d72e47bf5e77a2a8997e84beb14f1ed590f46e7ddfdd39be516fe`
- **Processing hash:** `9aafbc494b563999c25f368a3dabdf926bbf62f353af720985ef3d7f65004ece` | **metadata hash:** `18d119c186364873f479ad08acd9b0c1d67c1e7f5b78a08e13f419d8708c757d`
