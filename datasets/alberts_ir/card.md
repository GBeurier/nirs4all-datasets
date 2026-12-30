# Datasheet — Alberts molecular IR profiles

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Experimental infrared transmittance with original reference names, formulae and SMILES.
- **Keywords:** Chemistry, MIR
- **Contributor:** Alberts, Marvin; Hartrampf, Nina; Laino, Teodoro

## Composition

- **Alignment:** sample level; 16 sample(s), 16 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | grid_1 | *Not specified.* | MIR | 400–4000 cm-1 | 16 | 3601 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| member | metadata | categorical | *Not specified.* | n=16, missing=0, classes=16, top Experimental Data/MAA-01/MAA-01 IR.csv (×1) |
| compound | target | categorical | *Not specified.* | n=16, missing=0, classes=16, top 2,6-Lutidine (×1) |
| smiles | metadata | categorical | *Not specified.* | n=16, missing=0, classes=16, top CC1=CC=CC(C)=N1 (×1) |
| formula | metadata | categorical | *Not specified.* | n=16, missing=0, classes=16, top C7H9N (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Experimental infrared transmittance with original reference names, formulae and SMILES.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Data for: Automated Structure Elucidation at Human-Level Accuracy via Multitask Multimodal Language Model — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15496312/files/Experimental%20Data.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** One profile per reference compound. Source chemical annotations are reproduced as provided.
- **Curated views:** M: 3 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Alberts, Marvin; Hartrampf, Nina; Laino, Teodoro (2025). Data for: Automated Structure Elucidation at Human-Level Accuracy via Multitask Multimodal Language Model. Version v1. https://doi.org/10.5281/zenodo.15496312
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
- **Content hash:** `ac8a61f375ac00222c775635fe8775d2f2c32ad38aea5895af8a9f11d30713a4`
- **Processing hash:** `bc08fb36270ba05f074658067a5cbb2666655e31bf93b0093dfcedfb463089df` | **metadata hash:** `9de91d3225849769f0dba91a2240af270fa784a256004fdb32485864e12c7d02`
