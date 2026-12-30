# Datasheet — Infrared spectra of PVDF phases

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Four spectra at 160 °C. Filenames distinguish amorphous, alpha, beta and gamma forms.
- **Keywords:** Polymers & manufactured materials, MIR
- **Contributor:** Shubham Mireja; Devang Khakhar

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 4 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Infrared | Bruker Vertex 80 | MIR | 399.2–3996 cm-1 | 4 | 1866 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| specimen_file | metadata | categorical | *Not specified.* | n=4, missing=0, classes=4, top 1micron_alpha-PVDF_FTIR_at_160C.xlsx (×1) |
| pvdf_phase | target | categorical | *Not specified.* | n=4, missing=0, classes=4, top alpha (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Pure PVDF phase specified by the provider in each workbook name. One reference trace per phase.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- FTIR spectra of 1 μm thick pure amorphous, α, β and γ polyvinyledene fluoride (PVDF) phases at 160 ◦C — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/sfbpt6sjb3/files/5bc4ff4f-605c-440e-b492-33e11267d0a6/file_downloaded`
- FTIR spectra of 1 μm thick pure amorphous, α, β and γ polyvinyledene fluoride (PVDF) phases at 160 ◦C — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/sfbpt6sjb3/files/6fa75120-7ad4-4efb-b313-7190b76228d7/file_downloaded`
- FTIR spectra of 1 μm thick pure amorphous, α, β and γ polyvinyledene fluoride (PVDF) phases at 160 ◦C — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/sfbpt6sjb3/files/97a28d7f-c38b-4546-9b91-4430e375b111/file_downloaded`
- FTIR spectra of 1 μm thick pure amorphous, α, β and γ polyvinyledene fluoride (PVDF) phases at 160 ◦C — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/sfbpt6sjb3/files/9a1559f6-cb6c-4cce-a453-ba5079b9c3b4/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Absorbances are provided normalized to a film thickness of 1 µm. No further normalization. Keep source codes and label-related fields out of predictors.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 0 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Shubham Mireja; Devang Khakhar (2023). FTIR spectra of 1 μm thick pure amorphous, α, β and γ polyvinyledene fluoride (PVDF) phases at 160 ◦C. Version 1. https://doi.org/10.17632/sfbpt6sjb3.1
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
- **Content hash:** `9905a7eae753d5c6d4cdcd137dfb52fe52f67476e8fa44c4a36d5845d066dfdf`
- **Processing hash:** `a3edacebf0d2afc15634ad93427263373f73da4a5a4774361dc0acf7d1cbc24f` | **metadata hash:** `f43cea3a079ce3a0c1f5e40c6d90d6bf78b7e7b58cb218721cc16a11f5a62b40`
