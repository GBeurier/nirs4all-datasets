# Datasheet — Household fuel emission FTIR means

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Fuels
- **Description:** Mean FTIR profiles of combustion emissions by fuel and combustion phase.
- **Keywords:** Fuels, MIR
- **Contributor:** Li, Emily Y.; Yazdani, Amir; Dillner, Ann M.; Shen, Guofeng; Champion, Wyatt M.; Jetter, James J.; Preston, William T.; Russell, Lynn M.; Hays, Michael D.; Takahama, Satoshi

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 9 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | means | Vertex 80 | MIR | 419.8–3999 cm-1 | 9 | 11138 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| fuel | target | categorical | *Not specified.* | n=9, missing=0, classes=3, top Charcoal (×3) |
| phase | target | categorical | *Not specified.* | n=9, missing=0, classes=3, top CS (×3) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Mean FTIR profiles of combustion emissions by fuel and combustion phase.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Data for Quantifying functional group compositions of household fuel-burning emissions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/10970006/files/Emission.csv?download=1`
- Data for Quantifying functional group compositions of household fuel-burning emissions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/10970006/files/FTIR_Functional_Group_Abundances.csv?download=1`
- Data for Quantifying functional group compositions of household fuel-burning emissions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/10970006/files/FTIR_OMOC.csv?download=1`
- Data for Quantifying functional group compositions of household fuel-burning emissions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/10970006/files/Mean_Spectra.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Nine mean profiles, not individual filters. Functional-group abundances are spectral products, not independent assays.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 1 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Li, Emily Y.; Yazdani, Amir; Dillner, Ann M.; Shen, Guofeng; Champion, Wyatt M.; Jetter, James J.; Preston, William T.; Russell, Lynn M.; Hays, Michael D.; Takahama, Satoshi (2024). Data for Quantifying functional group compositions of household fuel-burning emissions. Version v1. https://doi.org/10.5281/zenodo.10970006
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
- **Content hash:** `5ddecf870088af3dfb2dc5e0d19211c9de7af8d3e13874d76b6964e4dda7ce53`
- **Processing hash:** `b718e311a90dcb73adc7d4e319fd068c0d6e51bb12788ac2e597b057a2bb7478` | **metadata hash:** `5d5909de6154b1308060e998fe946e300202ee1d98603c8172b770a46d3eac7e`
