# Datasheet — Raman spectra and nominal ion concentrations of aqueous preparations

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Water
- **Description:** Raman measurements of 70 laboratory preparations with nitrate, nitrite and sulphate nominal in mg/L. Concentration triplets identify a prepared solution per the depositor and replicate numbers identify measurements. The instrument uses a 532 nm laser and five-second integration with ten accumulations.
- **Keywords:** Water, Raman
- **Contributor:** Lorenzo Luciani; Antonio Nocera; Michela Raimondi; Agnese Sbrollini; Micaela Morettini; Rossana Galassi

## Composition

- **Alignment:** sample level; 70 sample(s), 694 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 9–10 (mean 9.914).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Raman spectra of aqueous ion mixtures | iHR320 | Raman | 401–3899 cm-1 | 694 | 1019 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Spectra ID | metadata | categorical | *Not specified.* | n=694, missing=0, classes=694, top 0 (×1) |
| nitrate | target | numeric | mg/L | n=694, missing=0, range 0–3.067e+04, mean 3314 ± 5487 |
| nitrite | target | numeric | mg/L | n=694, missing=0, range 0–1.533e+04, mean 2208 ± 3930 |
| sulphate | target | numeric | mg/L | n=694, missing=0, range 0–1.691e+04, mean 1879 ± 3927 |
| Counterions | metadata | categorical | *Not specified.* | n=694, missing=0, classes=6, top K+,3Na+ (×190) |
| Mixture type | metadata | categorical | *Not specified.* | n=694, missing=0, classes=3, top single (×289) |
| Concentration ratio | metadata | categorical | *Not specified.* | n=694, missing=0, classes=8, top 1 (×289) |
| Replicate number | metadata | categorical | *Not specified.* | n=694, missing=0, classes=10, top 1 (×70) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Nominal composition of prepared solutions from dilution of stock salts in Milli-Q water. Zero denotes the absence of that analyte.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- A Dataset of Raman Spectra with Quantitative Labels of Nitrate, Nitrite and Sulphate for Application of Artificial Intelligence to Water Quality Sensing — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/cxf3zxsc3k/files/258909bf-8d63-405e-9631-b672b2a0a6b7/file_downloaded`
- A Dataset of Raman Spectra with Quantitative Labels of Nitrate, Nitrite and Sulphate for Application of Artificial Intelligence to Water Quality Sensing — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/cxf3zxsc3k/files/bb009b8d-0487-4cd7-9531-6f5da4025410/file_downloaded`
- A Dataset of Raman Spectra with Quantitative Labels of Nitrate, Nitrite and Sulphate for Application of Artificial Intelligence to Water Quality Sensing — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/cxf3zxsc3k/files/c9ab7163-89c2-4d53-b658-ba4d2d65de6a/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Two pairs have identical spectral values, one across incompatible concentration labels. All published observations and labels are retained. The concentrations are nominal, and zero means analyte absent.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 5 fields, Y: 3 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Lorenzo Luciani; Antonio Nocera; Michela Raimondi; Agnese Sbrollini; Micaela Morettini; Rossana Galassi (2026). A Dataset of Raman Spectra with Quantitative Labels of Nitrate, Nitrite and Sulphate for Application of Artificial Intelligence to Water Quality Sensing. Version 3. https://doi.org/10.17632/cxf3zxsc3k.3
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
- **Content hash:** `fb8eaef40d0925720e4c2ab46064b04c92c9544a4312cf26ab1debc9dc373dcc`
- **Processing hash:** `d771dffa8d0ea24485f8e0d10b4b9ade318aed201e17ae7ba59d5be90f37718b` | **metadata hash:** `03651983bd4c8bfa241570b431be00c24f9e28b9796dbbc9949d64eeeeb966c1`
