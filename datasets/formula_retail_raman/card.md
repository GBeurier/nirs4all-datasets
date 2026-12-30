# Datasheet — Infant formula retail samples by Raman spectroscopy

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** The 373 Raman profiles are labelled by online or offline sales channel through the 24-entry source dictionary. Anonymized brand and age stage identify 12 product groups; the original numeric code and full label also remain available.
- **Keywords:** Food & beverages, Raman
- **Contributor:** Yinsheng Zhang

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 373 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Formula | *Not specified.* | Raman | 50.15–3400 cm-1 | 373 | 1738 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Label | metadata | categorical | *Not specified.* | n=373, missing=0, classes=24, top 10 (×24) |
| product_code | metadata | categorical | *Not specified.* | n=373, missing=0, classes=24, top B-3-OFF LINE (×24) |
| brand_code | metadata | categorical | *Not specified.* | n=373, missing=0, classes=4, top B (×107) |
| formula_stage | metadata | categorical | *Not specified.* | n=373, missing=0, classes=3, top 2 (×130) |
| sales_channel | target | categorical | *Not specified.* | n=373, missing=0, classes=2, top offline (×188) |
| product | metadata | categorical | *Not specified.* | n=373, missing=0, classes=12, top B-3 (×42) |
| reading | metadata | categorical | *Not specified.* | n=373, missing=0, classes=373, top row:10 (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** First column Label in Raman spectra.csv joined to all 24 entries of Raman spectra labels.txt. The published code supplies the online or offline purchase channel.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Raman spectra of infant formula products from online and offline channels — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/4j8bj5vv52/files/6fa009c1-641b-4923-8823-2403e7f792f6/file_downloaded`
- Raman spectra of infant formula products from online and offline channels — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/4j8bj5vv52/files/fc1bf154-d8cb-46ba-8d2f-be7b1b344042/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The native Label and full product_code encode the sales-channel target. The dictionary provides no individual package, lot identity or replicate structure. Product groups are defined by brand and stage; individual commercial products are not identifiable.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 4 fields, Y: 1 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Yinsheng Zhang (2020). Raman spectra of infant formula products from online and offline channels. Version 2. https://doi.org/10.17632/4j8bj5vv52.2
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
- **Content hash:** `15ce81fc18e953ee2e9e2c6f5b3da818441e6c8663fc7a87e2c2b215d7c82c8e`
- **Processing hash:** `b30ec2c0f8feb8d43fce0232f61b1599e2d86942f5f9248f427186c1d27c31c7` | **metadata hash:** `9e5dc875fc5ed5810925c725fc92b9f0d96f5e650e571e56fc4b07557cc9e0ba`
