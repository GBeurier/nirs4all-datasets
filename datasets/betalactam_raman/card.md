# Datasheet — Beta-lactams and nanoparticle colloids

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Pharmaceutical & forensic
- **Description:** Powder Raman exports, individual SERS acquisitions and UV-visible colloid scans from Fotonanobio.
- **Keywords:** Pharmaceutical & forensic, Raman
- **Contributor:** Vinicius Anjos; Rafael de Goes

## Composition

- **Alignment:** sample level; 17 sample(s), 17710 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–13573 (mean 805).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | powder_01 | *Not specified.* | Raman | 100–2300 cm-1 | 12 | 1101 |
| X2 | powder_02 | *Not specified.* | Raman | -130.8–3790 cm-1 | 4 | 1024 |
| X3 | powder_03 | *Not specified.* | Raman | -59.82–2755 cm-1 | 4 | 1024 |
| X4 | powder_04 | *Not specified.* | Raman | -130.8–3790 cm-1 | 2 | 1024 |
| X5 | sers_01 | *Not specified.* | Raman | -228–3729 cm-1 | 4 | 1024 |
| X6 | sers_02 | *Not specified.* | Raman | -13.8–2755 cm-1 | 17678 | 1024 |
| X7 | uv_01 | *Not specified.* | UV-Vis | 187.5–1036 nm | 6 | 2048 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| drug | target | categorical | *Not specified.* | n=17710, missing=6, classes=3, top Ampicilina (×17687) |
| laser_nm | metadata | numeric | *Not specified.* | n=17710, missing=17688, range 532–1064, mean 764.5 ± 210.9 |
| colloid | target | categorical | *Not specified.* | n=17710, missing=23, classes=7, top V (×13574) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Powder Raman exports, individual SERS acquisitions and UV-visible colloid scans from Fotonanobio.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Betalactamics Raman/SERS — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/7r3b7svjny/files/34ac8bfe-027f-4a78-af3c-957d8be2b96f/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Map positions and parallel intensity exports are dependent. No dose is inferred from filenames. One powder grid has missing coordinates.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 2 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Vinicius Anjos; Rafael de Goes (2024). Betalactamics Raman/SERS. Version 1. https://doi.org/10.17632/7r3b7svjny.1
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
- **Content hash:** `80cb39e0da73b5d19c2527098e988d8677a4f7bc8db59d9d9bcc1550a3fb66e5`
- **Processing hash:** `91c4d922a5649271fce81642c78e9339b5ce7276499222fba279827445f735e9` | **metadata hash:** `57b57aafaf5d6fac1b1a015bb27ba4ac8b987ef24cf73c21fe2a0665ec430b5c`
