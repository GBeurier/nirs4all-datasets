# Datasheet — OSU and LBNL fuel ATR library

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Fuels
- **Description:** Liquid absorption profiles of neat compounds, fuels and volume blends.
- **Keywords:** Fuels, MIR
- **Contributor:** Daly, Shane; Chen, Sharon; Comesana, Ana; Hagen, Chris; Niemeyer, Kyle; Rapp, Vi

## Composition

- **Alignment:** sample level; 236 sample(s), 248 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–6 (mean 1.046).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | grid_1 | Nicolet iS50 | MIR | 649.9–4000 cm-1 | 211 | 13898 |
| X2 | grid_2 | *Not specified.* | MIR | 399.9–4000 cm-1 | 37 | 14936 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| member | metadata | categorical | *Not specified.* | n=248, missing=0, classes=248, top 1,2,3,4-tetrahydronaphthalene.CSV (×1) |
| formulation | target | categorical | *Not specified.* | n=248, missing=0, classes=236, top ethanol (×7) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Liquid absorption profiles of neat compounds, fuels and volume blends.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Liquid FTIR-ATR absorption spectra of aviation and automotive fuels, neat hydrocarbons and alcohols, and their blends — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/21245871/files/FTIR-ATR-spectra-OSU-LBNL.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Reference formulation codes are nominal. Do not equate distinct codes with independent batches.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Daly, Shane; Chen, Sharon; Comesana, Ana; Hagen, Chris; Niemeyer, Kyle; Rapp, Vi (2026). Liquid FTIR-ATR absorption spectra of aviation and automotive fuels, neat hydrocarbons and alcohols, and their blends. Version v1. https://doi.org/10.5281/zenodo.21245871
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.fuel.2025.137588](https://doi.org/10.1016/j.fuel.2025.137588)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `e04128396f5055a1dfc07267ff64874873b1e4fb8eca4b58cce848a73ad41778`
- **Processing hash:** `ff5b807eac6df9b32aa620a50b143886f7bb8337aab767c8ecf655993aec203d` | **metadata hash:** `646ac3f8c01a561094063ad98509d2b3cbcacc79a2bbb475db036104ea2167d1`
