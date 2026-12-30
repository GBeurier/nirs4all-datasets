# Datasheet — Pelagic Sargassum biomass, extracts and ATR standards

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plant ecology & vegetation
- **Description:** Triplicate infrared spectra of freeze-dried biomass and aqueous extracts, with a separate measured-standard block.
- **Keywords:** Plant ecology & vegetation, MIR
- **Contributor:** Peniche Pavía, Héctor Arturo; Collí Dulá, Reyna Cristina

## Composition

- **Alignment:** sample level; 37 sample(s), 105 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–3 (mean 2.838).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Crude extract | Nicolet iS5 | MIR | 500–4000 cm-1 | 24 | 7261 |
| X2 | Biomass Ma23 | Nicolet iS5 | MIR | 500–4000 cm-1 | 72 | 7261 |
| X3 | Biomass Ma24 | Nicolet iS5 | MIR | 500–4000 cm-1 | 6 | 7261 |
| X4 | Measured standards | Nicolet iS5 | MIR | 500–4000 cm-1 | 3 | 7261 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| reading | metadata | categorical | *Not specified.* | n=105, missing=0, classes=105, top Calcium lactate (×1) |
| campaign_code | metadata | categorical | *Not specified.* | n=105, missing=3, classes=2, top Ma23 (×93) |
| material_code | metadata | categorical | *Not specified.* | n=105, missing=3, classes=2, top SB (×78) |
| stage_code | metadata | categorical | *Not specified.* | n=105, missing=3, classes=7, top 07d (×18) |
| sample_number | metadata | categorical | *Not specified.* | n=105, missing=3, classes=5, top 1 (×42) |
| repeat_code | metadata | categorical | *Not specified.* | n=105, missing=3, classes=5, top c (×34) |
| decomposition_days | target | numeric | d | n=105, missing=12, range 0–56, mean 20.42 ± 19.84 |
| sargassum_fraction | target | categorical | *Not specified.* | n=105, missing=3, classes=2, top Solid biomass (×78) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Decode the six documented Ma23 decomposition stages from the CSV keys. No duration is assigned to the natural Ma24 sample or chemical standards. Decode CE and SB in the spectrum keys as aqueous crude extract and solid biomass according to the authors’ version 2 README.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- ATR-FTIR Spectra of Crude Extracts and Solid Biomass of Pelagic Sargassum in Different Decomposition Stages — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/19446323/files/ATR-FTIR%20Spectra%20of%20Standards.zip?download=1`
- ATR-FTIR Spectra of Crude Extracts and Solid Biomass of Pelagic Sargassum in Different Decomposition Stages — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/19446323/files/ATR-FTIR%20spectra%20of%20CE%20and%20SB%20from%20Sargassum.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Two duplicated profile pairs were retained as recorded. The externally sourced NIST reference set is excluded. Keep source codes and label-related fields out of predictors.
- **Curated views:** M: 4 fields, Y: 1 fields, passport: 4 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Peniche Pavía, Héctor Arturo; Collí Dulá, Reyna Cristina (2026). ATR-FTIR Spectra of Crude Extracts and Solid Biomass of Pelagic Sargassum in Different Decomposition Stages. Version v1. https://doi.org/10.5281/zenodo.19446323
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1007/s10811-023-03167-w](https://doi.org/10.1007/s10811-023-03167-w)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `406d365d1270d083971cae1dd73d6a42522b0ea514cc51e2fc17c35ab0e9562d`
- **Processing hash:** `da8e4a3b41e0a3126fd0404db1622fd6ca8c3cedfc5bf1141506997b31c999e6` | **metadata hash:** `0e2859c997de021198b53451df41cdb77d4a044ea73d9772275de6c583a13485`
