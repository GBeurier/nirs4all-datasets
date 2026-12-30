# Datasheet — Agricultural residue biochars

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Fuels
- **Description:** Biochar absorbance, pH, electrical conductivity and feedstock on the same worksheet.
- **Keywords:** Fuels, NIR
- **Contributor:** Agus Munawar; Darusman Darusman; Zulfahrizal Zulfahrizal

## Composition

- **Alignment:** sample level; 3 sample(s), 27 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 9–9 (mean 9).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | biochar | *Not specified.* | NIR | 999.9–2500 nm | 27 | 1557 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| number | metadata | numeric | *Not specified.* | n=27, missing=0, range 1–27, mean 14 ± 7.937 |
| ph | target | numeric | 1 | n=27, missing=0, range 9.09–10.62, mean 9.839 ± 0.4283 |
| conductivity | target | numeric | mS/cm | n=27, missing=0, range 0.4–5.9, mean 2.215 ± 1.804 |
| volatile_reported | metadata | numeric | *Not specified.* | n=27, missing=0, range 41.24–95.93, mean 78.05 ± 17.41 |
| ash_reported | metadata | numeric | *Not specified.* | n=27, missing=0, range 13.33–590, mean 134.8 ± 133.7 |
| fixed_carbon_reported | metadata | numeric | *Not specified.* | n=27, missing=0, range 50–70.6, mean 61.48 ± 4.947 |
| feedstock | target | categorical | *Not specified.* | n=27, missing=0, classes=3, top Chatter bamboo (×9) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Biochar absorbance, pH, electrical conductivity and feedstock on the same worksheet.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Datasets of NIRS spectra and Biochar properties actual data — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/svsb3rhhsp/files/ba19cefe-a238-4f34-b3b7-72a13dc7892a/file_downloaded`
- Datasets of NIRS spectra and Biochar properties actual data — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/svsb3rhhsp/files/cf9819c0-1617-460e-a718-804488398ddd/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Feedstock groups are conservative. Proximate fractions fail closure and are metadata only. The plotting sheet uses different values.
- **Curated views:** M: 4 fields, Y: 3 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Agus Munawar; Darusman Darusman; Zulfahrizal Zulfahrizal (2020). Datasets of NIRS spectra and Biochar properties actual data. Version 1. https://doi.org/10.17632/svsb3rhhsp.1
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
- **Content hash:** `b841919809ce1479827c8e8a6285862360969208ddf5bd3c06914ce859e65356`
- **Processing hash:** `cc86256b4cf51108b2e8bf9fad1508a60f106bb383fe2d2cd3f11d48c9bbfbc5` | **metadata hash:** `dbafb9533aa8fe3a9d945ef05806eb80761c286935e1e86f4d60c6651847e441`
