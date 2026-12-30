# Datasheet — Vasa leather salt deposits, first series

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Vasa leather salt deposits, first series. Measured source exports on separate native grids.
- **Keywords:** Polymers & manufactured materials, Raman
- **Contributor:** Sandström, Johanna; Öhrström, Lars; Mystere Amombo Noa, Francoise; Hacke, Marei; Berg, Helena

## Composition

- **Alignment:** sample level; 12 sample(s), 42 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–4 (mean 1.615).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** Not applicable.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | raw | BTC665N-785S-SYS | Raman | -7.26–3404 cm-1 | 20 | 2048 |
| X2 | dark_subtracted | BTC665N-785S-SYS | Raman | -7.26–3404 cm-1 | 20 | 2048 |
| X3 | raw_grid | BTC665N-785S-SYS | Raman | 50–3396 cm-1 | 1 | 3347 |
| X4 | dark_subtracted_grid | BTC665N-785S-SYS | Raman | 50–3396 cm-1 | 1 | 3347 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| *No variables (X-only dataset).* | | | | |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Vasa leather salt deposits, first series. Measured source exports on separate native grids.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Data of the project "Salt efflorescence on leather objects from the Vasa ship - Part I" (project number RAÄ-2019-2239) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/10572840/files/Raman%20data.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Retain acquisition groups and the original signal convention. Experimental settings are not independent reference assays.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 0 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Sandström, Johanna; Öhrström, Lars; Mystere Amombo Noa, Francoise; Hacke, Marei; Berg, Helena (2024). Data of the project "Salt efflorescence on leather objects from the Vasa ship - Part I" (project number RAÄ-2019-2239). Version v1. https://doi.org/10.5281/zenodo.10572840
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
- **Content hash:** `497fcc6d9347b1e172a80ce365aae3991293f9b4d408a31803651ff0ab7803c8`
- **Processing hash:** `08cdb74fc111439f6448b2cd7b8c9b86bfe5212ef593a5ac59c21ffae70cc09d` | **metadata hash:** `9314da4694c5c13cd982f86786e1f80d6fb40652abb24dcdaa533cfe60825ebc`
