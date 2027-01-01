# Datasheet — Multimodal postharvest dataset of red-fleshed dragon fruit: RGB images, NIR spectra and electronic-nose measurements

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food and beverages
- **Description:** NIR · Food and beverages. 2 spectral block(s) in the reviewed conversion of S0680. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0680, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 140 sample(s), 540 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–5 (mean 2.455).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | mean | *Not specified.* | NIR | 902–1701 nm | 140 | 228 |
| X2 | points | *Not specified.* | NIR | 901.5–1701 nm | 400 | 228 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| storage_day | metadata | numeric | *Not specified.* | n=540, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| temperature_code | metadata | categorical | *Not specified.* | n=540, missing=0, classes=3, — |
| source_split | metadata | categorical | *Not specified.* | n=540, missing=0, classes=2, — |
| ss | target | numeric | *Not specified.* | n=540, missing=0, range 8.45–14.7, mean 10.94 ± 1.223 |
| pH | target | numeric | *Not specified.* | n=540, missing=0, range 3.621–5.596, mean 5.059 ± 0.3673 |
| TTA | target | numeric | *Not specified.* | n=540, missing=0, range 0.0871–0.469, mean 0.1555 ± 0.06031 |
| PHE | target | numeric | *Not specified.* | n=540, missing=0, range 0.4873–4.168, mean 0.725 ± 0.1738 |
| ss_tta_ratio | metadata | numeric | *Not specified.* | n=540, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| replicate | metadata | numeric | *Not specified.* | n=540, missing=140, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Multimodal postharvest dataset of red-fleshed dragon fruit: RGB images, NIR spectra and electronic-nose measurements — kind `url`, access `manual`, license *Not specified.*: `https://zenodo.org/records/23977402`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The source review covers a subset of the original material.
- **Curated views:** *Not specified.*. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** *Not specified.*
- **Access policy:** Consult the original provider for its terms. The local conversion is restricted.

### Related publications

- *No related publication.*

## Distribution

- **License:** LicenseRef-LocalOnly
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** No redistribution grant for the assembled material.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `*Not specified.*`
- **Processing hash:** `13cd3271ef0c7210098ed9b24a430876d8a3a213e00c677824be4842ed3363e2` | **metadata hash:** `6e78cecf8855877c034e5fa65ecf6ed08b5d5df630e4b17eb2c74f518040a295`
