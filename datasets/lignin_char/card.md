# Datasheet — FTIR of lignin chars

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Fuels
- **Description:** FTIR traces of lignin chars prepared at four target pyrolysis temperatures.
- **Keywords:** Fuels, MIR
- **Contributor:** 宝鑫 郝; He Yang

## Composition

- **Alignment:** sample level; 4 sample(s), 4 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | ftir | *Not specified.* | MIR | 399.7–4000 cm-1 | 4 | 7469 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| temperature | target | numeric | °C | n=4, missing=0, range 300–600, mean 450 ± 129.1 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** FTIR traces of lignin chars prepared at four target pyrolysis temperatures.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- # Spectroscopic and pyrolysis data for quantitative carbon skeleton analysis of lignin chars — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/5gh9v28d5k/files/5157ddc4-7c36-4dcb-b518-a98b688477b0/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** One trace per temperature. The nominal temperature is a preparation condition.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 1 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. 宝鑫 郝; He Yang (2026). # Spectroscopic and pyrolysis data for quantitative carbon skeleton analysis of lignin chars. Version 1. https://doi.org/10.17632/5gh9v28d5k.1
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
- **Content hash:** `fa00a349789085414ef21af03066e7559468f92c820db26352eb75d72953b2f0`
- **Processing hash:** `220c1f0afa1172d00e58e15a44b0fc83e550043ab9182ca0270aab532ebb9cb1` | **metadata hash:** `25812787913020dbac23d11e922b605124c15d664360dc75aa155b5a4622a23e`
