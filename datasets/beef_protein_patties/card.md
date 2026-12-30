# Datasheet — Beef patties with added plant proteins

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Repeated point NIR spectra and published hyperspectral means for the same beef patties.
- **Keywords:** Food & beverages, NIR
- **Contributor:** León-Ecay, Sara; Insausti, Kizkitza; Arazuri, Silvia; López-Molina, Carlos; López-Maestresalas, Ainara

## Composition

- **Alignment:** sample level; 240 sample(s), 1440 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–5 (mean 3).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | micronir | MicroNIR 1700 OnSite-W | NIR | 908.1–1676 nm | 1200 | 125 |
| X2 | hsi | Xeva-1.7-320 | NIR | 900–1700 nm | 240 | 256 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| replicate | metadata | numeric | *Not specified.* | n=1440, missing=240, range 1–5, mean 3 ± 1.415 |
| protein_code | target | categorical | *Not specified.* | n=1440, missing=0, classes=4, top P1 (×360) |
| fraction_pct | target | numeric | wt.% | n=1440, missing=0, range 0–6, mean 2.625 ± 2.118 |
| serial | metadata | categorical | *Not specified.* | n=1440, missing=240, classes=1, top M1-0000317 (×1200) |
| temperature | metadata | numeric | *Not specified.* | n=1440, missing=240, range 23.06–29.5, mean 26.77 ± 1.676 |
| acquired | metadata | categorical | *Not specified.* | n=1440, missing=240, classes=227, top 22/01/2025 11:02 (×10) |
| integration_time | metadata | numeric | *Not specified.* | n=1440, missing=240, range 10.3–10.3, mean 10.3 ± 0 |
| mask_member | metadata | categorical | *Not specified.* | n=1440, missing=1200, classes=240, top Burger_Dataset/HSI/gtruth/10101-gtruth.png (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Repeated point NIR spectra and published hyperspectral means for the same beef patties.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset of near-infrared spectra for beef patties enriched with plant-based proteins: point-based vs hyperspectral imaging — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/21639596/files/Burger_Dataset.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Group by patty. P1 control, P2 pea, P3 soybean, P4 chickpea. Measurement date and formulation are confounded.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 5 fields, Y: 1 fields, passport: 3 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. León-Ecay, Sara; Insausti, Kizkitza; Arazuri, Silvia; López-Molina, Carlos; López-Maestresalas, Ainara (2026). Dataset of near-infrared spectra for beef patties enriched with plant-based proteins: point-based vs hyperspectral imaging. Version v1. https://doi.org/10.5281/zenodo.21639596
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.foodcont.2025.111793](https://doi.org/10.1016/j.foodcont.2025.111793)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `db85069e3c633657d65a9f2350951f4222e7d1adfb3b9965ee16e17e368a8f5c`
- **Processing hash:** `d73877118b72a516278d6c4e1544267d608e7ceab0caaa9645a9f5d080f152fc` | **metadata hash:** `96c15d09180aeb071bfcd31ed71b7f0c078d9543795a1b10bd2a4187304fc6ff`
