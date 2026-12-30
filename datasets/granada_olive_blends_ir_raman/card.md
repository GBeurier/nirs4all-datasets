# Datasheet — Transesterified vegetable oil blends by ATR and Raman

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Classification and quantification exports of the same vegetable oil study. The blend design gives nominal olive oil mass fractions.
- **Keywords:** Food & beverages, MIR
- **Contributor:** Jiménez-Carvelo, Ana M.

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 693 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | FTIR Classification | Nicolet iS5 | MIR | 550.1–4000 cm-1 | 438 | 7157 |
| X2 | FTIR Quantification | Nicolet iS5 | MIR | 550.1–4000 cm-1 | 81 | 7157 |
| X3 | Raman Classification | IDRAMAN Reader | Raman | 200–3200 cm-1 | 144 | 3001 |
| X4 | Raman Quantification | IDRAMAN Reader | Raman | 200–3200 cm-1 | 30 | 3001 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| native_label | metadata | categorical | *Not specified.* | n=693, missing=0, classes=684, top ORESSOS001 (×3) |
| file_row | metadata | categorical | *Not specified.* | n=693, missing=0, classes=438, top 10 (×4) |
| study | metadata | categorical | *Not specified.* | n=693, missing=0, classes=2, top Classification (×582) |
| design_group | metadata | categorical | *Not specified.* | n=693, missing=582, classes=2, top calibration (×63) |
| olive_fraction | target | numeric | g/100 g | n=693, missing=585, range 0–93, mean 44.57 ± 28.29 |
| repeat_suffix | metadata | categorical | *Not specified.* | n=693, missing=612, classes=3, top 3 (×27) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Nominal mass fraction in prepared blends. Validation design index EVA1EVA (two digits in FTIR plus scan, three digits in Raman) links to Table 2b. Calibration levels OLI0, 2, 4, 6, 8 follow Table 2a.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Chemometric classification and quantification of olive oil in blends with any edible vegetable oils using FTIR-ATR and Raman spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14651816/files/Data_set_FTIR_Raman.rar?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Opaque or duplicated titles cannot identify a bottle. Blend levels are reconstructed from the design, not chemical assays. OLI9 has no assigned concentration. No cross-technique join of pure oil rows.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 5 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Jiménez-Carvelo, Ana M. (2017). Chemometric classification and quantification of olive oil in blends with any edible vegetable oils using FTIR-ATR and Raman spectroscopy. Version v1. https://doi.org/10.5281/zenodo.14651816
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.lwt.2017.07.050](https://doi.org/10.1016/j.lwt.2017.07.050)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `2d60347b230141eddae3744db49676415c238ff1069fe9d7c032acb700f29566`
- **Processing hash:** `b55dacd9258f20651db3b5e87244d7a97703f178c375916c3c2f929e33031c26` | **metadata hash:** `0bf74d4aebb6933a54dc7003e915d676db4190ccc048b2c982999fac3af0d776`
