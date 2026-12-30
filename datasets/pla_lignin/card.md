# Datasheet — PLA and lignin composite formulations

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Infrared absorbance curves with declared lignin loading in two formulation series.
- **Keywords:** Polymers & manufactured materials, MIR
- **Contributor:** AUTH, Zoi Terzopoulou

## Composition

- **Alignment:** sample level; 7 sample(s), 7 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | ftir | *Not specified.* | MIR | 650–4000 cm-1 | 7 | 3351 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| fraction_pct | target | numeric | % | n=7, missing=0, range 0–2.5, mean 1.143 ± 0.988 |
| series | metadata | categorical | *Not specified.* | n=7, missing=0, classes=3, top OBSBM8 (×3) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Infrared absorbance curves with declared lignin loading in two formulation series.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- FTIR Spectra of PLA Lignin Composites — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15863755/files/FTIR%20Spectra%20of%20PLA%20Lignin%20Composites.xlsx?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The two sheets share an identical PLA control. Loading is nominal. Intensities appear scaled.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. AUTH, Zoi Terzopoulou (2025). FTIR Spectra of PLA Lignin Composites. Version v1. https://doi.org/10.5281/zenodo.15863755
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
- **Content hash:** `9ed00187638f412b50e9afae54d109088e52b3c7020ab13dc5fc1e9046b1bb6e`
- **Processing hash:** `212c985d9020647abd2400278c7a649f95aab6fbad5ce1d440a37072b8207b39` | **metadata hash:** `15eb5ed9e97fd8adb57b2e70e10c91da8b11c88697f7a5be468ce8fb6d1a22b3`
