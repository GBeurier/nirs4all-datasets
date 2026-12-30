# Datasheet — Shallots under water stress

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Agriculture
- **Description:** Visible and near-infrared absorbance with sample-level biochemical values, cultivar and watering labels.
- **Keywords:** Agriculture, VSWIR
- **Contributor:** Yuda Hadiwijaya; Grace Pratiwi Manurung; Kusumiyati Kusumiyati; Ine Elisa Putri

## Composition

- **Alignment:** sample level; 144 sample(s), 144 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | bulbs | *Not specified.* | VSWIR | 381–1065 nm | 144 | 229 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| treatment | metadata | categorical | *Not specified.* | n=144, missing=0, classes=12, top C1.T1 (×12) |
| number | metadata | numeric | *Not specified.* | n=144, missing=0, range 1–144, mean 72.5 ± 41.71 |
| flavonoids | target | numeric | mg/100 g | n=144, missing=0, range 48.03–587.8, mean 232.6 ± 141.1 |
| phenolics | target | numeric | mg/100 g | n=144, missing=0, range 276.9–1613, mean 815.3 ± 317.8 |
| quercetin | target | numeric | mg/g | n=144, missing=0, range 0.1288–6.409, mean 1.831 ± 1.313 |
| kaempferol | target | numeric | mg/g | n=144, missing=0, range 0.02184–0.4195, mean 0.1057 ± 0.06343 |
| IC50 | target | numeric | mg/L | n=144, missing=0, range 248.1–3564, mean 851.3 ± 621.6 |
| AEAC | target | numeric | mg/100 g | n=144, missing=0, range 90.63–1302, mean 557.4 ± 286.4 |
| cultivar | target | categorical | *Not specified.* | n=144, missing=0, classes=3, top Bima (×48) |
| watering | target | categorical | *Not specified.* | n=144, missing=0, classes=4, top Twice daily (×36) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Visible and near-infrared absorbance with sample-level biochemical values, cultivar and watering labels.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset of spectra and biochemical profiles of shallots under water deficit stress — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/smcr58spsx/files/ce7a20fc-2697-40d3-9976-90498d086f0c/file_downloaded`
- Dataset of spectra and biochemical profiles of shallots under water deficit stress — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/smcr58spsx/files/f374305f-6849-4ef4-bcfe-0e59c18492cc/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Use the workbook as source. Assay protocols and biological independence beyond the labelled samples are undocumented.
- **Curated views:** M: 3 fields, Y: 7 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Yuda Hadiwijaya; Grace Pratiwi Manurung; Kusumiyati Kusumiyati; Ine Elisa Putri (2025). Dataset of spectra and biochemical profiles of shallots under water deficit stress. Version 2. https://doi.org/10.17632/smcr58spsx.2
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
- **Content hash:** `2e5a11c0a58f090ed226228f74ed0fc3329540d573dca01dafbb791020661faf`
- **Processing hash:** `bf5e577c5022f6f48f812fec8881a5a03d4f171bf9f37012cf6e98a51c6d4572` | **metadata hash:** `e50dccd12ca3ff00af8eb92f1f651b44b31385693e46078a146629ff5f782125`
