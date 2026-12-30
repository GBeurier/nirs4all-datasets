# Datasheet — Aqueous hydrochloric acid by FTIR and Raman

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Individual concentration series reconciled with tab-delimited matrices, excluding all-missing Raman endpoints.
- **Keywords:** Chemistry, MIR
- **Contributor:** Oh, Kwang-Im; Kwac, Kijeong; Kwak, Kyoungwon; Cho, Minhaeng

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 36 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | HCl IR | Spectrum3 | MIR | 1000–4000 cm-1 | 23 | 3001 |
| X2 | HCl Raman | LabRAM HR Evolution | Raman | 201–3999 cm-1 | 13 | 3799 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| reading | metadata | categorical | *Not specified.* | n=36, missing=0, classes=36, top IR_0.075M (×1) |
| molarity | target | numeric | mol/L | n=36, missing=0, range 0–2, mean 0.6549 ± 0.5146 |
| technique | metadata | categorical | *Not specified.* | n=36, missing=0, classes=2, top IR (×23) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Use the HCl solution preparation molarity in the CSV filename, validated against the declared levels and the identical signal column in the corresponding combined matrix.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- IR and Raman spectroscopic data and analysis code for "Concentration-Dependent Restructuring of the Eigen-Zundel Ensemble Revealed by a Solvation-State Map of the Hydrated Proton" — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20749175/files/Oh_et_al_2026_data_and_code.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Solution concentrations are preparation conditions. No transfer of calculated state populations or assumption of paired aliquots. Keep source codes and label-related fields out of predictors.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Oh, Kwang-Im; Kwac, Kijeong; Kwak, Kyoungwon; Cho, Minhaeng (2026). IR and Raman spectroscopic data and analysis code for "Concentration-Dependent Restructuring of the Eigen-Zundel Ensemble Revealed by a Solvation-State Map of the Hydrated Proton". Version v1. https://doi.org/10.5281/zenodo.20749175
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
- **Content hash:** `0c6d50239000f2ace10c902cb9d95285f9d95f6e852fc44edc160f71f70b64eb`
- **Processing hash:** `63d0fb8a6219ec2572e03d0ee773a928f6cf5671c67fc8422b5f974ceb17c76b` | **metadata hash:** `a52b9fbfdc185bb95d5bb76e47f8fbd01a4f22bb01c1c6948ab8cfd8de55f3b6`
