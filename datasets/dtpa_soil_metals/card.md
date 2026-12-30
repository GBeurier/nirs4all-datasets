# Datasheet — DTPA-extractable soil metals in China

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** Four element-specific FT-NIR series on sieved topsoil with atomic absorption references.
- **Keywords:** Soil science, NIR
- **Contributor:** Shuang Wang

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 731 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | cu | Antaris II | NIR | 4000–1e+04 cm-1 | 180 | 1557 |
| X2 | fe | Antaris II | NIR | 4000–1e+04 cm-1 | 180 | 1557 |
| X3 | mg | Antaris II | NIR | 4000–1e+04 cm-1 | 180 | 1557 |
| X4 | zn | Antaris II | NIR | 4000–1e+04 cm-1 | 191 | 1557 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| element | metadata | categorical | *Not specified.* | n=731, missing=0, classes=4, top Zn (×191) |
| curve_group | metadata | categorical | *Not specified.* | n=731, missing=0, classes=243, top 53023802458787ecffe23d5d96da6ec2462431569c3131045dd8e3113e9ee73e (×4) |
| Cu_mg_kg | target | numeric | mg/kg | n=731, missing=551, range 0.7186–4.765, mean 1.701 ± 0.8056 |
| Fe_mg_kg | target | numeric | mg/kg | n=731, missing=551, range 6.221–105.9, mean 47.63 ± 31.51 |
| Mg_mg_kg | target | numeric | mg/kg | n=731, missing=551, range 1.814–43.56, mean 19.23 ± 13.69 |
| Zn_mg_kg | target | numeric | mg/kg | n=731, missing=540, range 0.233–27.28, mean 2.972 ± 4.749 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Four element-specific FT-NIR series on sieved topsoil with atomic absorption references.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset of Fourier-transform near-infrared (FT-NIR) spectral data for prediction of DTPA-extractable copper, iron, magnesium, and zinc in agricultural soil — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/334v664s9g/files/1ecdac04-d8f7-4d37-8529-908e00fe8861/file_downloaded`
- Dataset of Fourier-transform near-infrared (FT-NIR) spectral data for prediction of DTPA-extractable copper, iron, magnesium, and zinc in agricultural soil — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/334v664s9g/files/2aa0644d-14f2-480f-ad4f-17b76784c0ac/file_downloaded`
- Dataset of Fourier-transform near-infrared (FT-NIR) spectral data for prediction of DTPA-extractable copper, iron, magnesium, and zinc in agricultural soil — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/334v664s9g/files/62fb9a73-9e03-4fba-9ad8-6e5143a35b37/file_downloaded`
- Dataset of Fourier-transform near-infrared (FT-NIR) spectral data for prediction of DTPA-extractable copper, iron, magnesium, and zinc in agricultural soil — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/334v664s9g/files/8fd76550-ff9d-4bf1-872e-7be43a61b9a8/file_downloaded`
- Dataset of Fourier-transform near-infrared (FT-NIR) spectral data for prediction of DTPA-extractable copper, iron, magnesium, and zinc in agricultural soil — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/334v664s9g/files/90806903-2e39-4d39-8eb7-e77e0e512fea/file_downloaded`
- Dataset of Fourier-transform near-infrared (FT-NIR) spectral data for prediction of DTPA-extractable copper, iron, magnesium, and zinc in agricultural soil — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/334v664s9g/files/989a47cb-e254-4429-94f4-9c7a67830b2b/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** 731 assays share 243 distinct curves. Group by curve_group. No paired panel or unique soil count established.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 4 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Shuang Wang (2026). Dataset of Fourier-transform near-infrared (FT-NIR) spectral data for prediction of DTPA-extractable copper, iron, magnesium, and zinc in agricultural soil. Version 1. https://doi.org/10.17632/334v664s9g.1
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
- **Content hash:** `b9ea432c333af498f36d7202dd5dc842ee52152f136e3ab3621b7300c8157350`
- **Processing hash:** `46070c7cb187028267d8ef8ba07b708f7ecd64686913dba4c83eba9fd44b5a50` | **metadata hash:** `1fb06b150a64fdabd3aaafb703f62f630c29f6d563233a66670a35f7045727ab`
