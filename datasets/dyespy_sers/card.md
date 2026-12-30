# Datasheet — DyeSPY measured SERS series

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Pharmaceutical & forensic
- **Description:** SERS codes for colourants, mixtures and commercial products acquired in solution or on hair.
- **Keywords:** Pharmaceutical & forensic, Raman
- **Contributor:** Aidan P. Holman; Avery Maalouf; Dmitry Kurouski

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 2595 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | sers | IsoPlane-320 | Raman | 308.5–1952 cm-1 | 2595 | 1340 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Label | metadata | categorical | *Not specified.* | n=2595, missing=0, classes=2595, top A_5uL-NRs_3mW_5s_10-90  1 (×1) |
| ID | target | categorical | *Not specified.* | n=2595, missing=0, classes=326, top HiK_D14 (×50) |
| Mix | target | categorical | *Not specified.* | n=2595, missing=0, classes=204, top HX (×70) |
| material | metadata | categorical | *Not specified.* | n=2595, missing=0, classes=7, top on_hair (×900) |
| formulation | metadata | categorical | *Not specified.* | n=2595, missing=1150, classes=60, top D10 (×25) |
| curve_group | metadata | categorical | *Not specified.* | n=2595, missing=0, classes=2595, top 58c040a71394bc039dc2ac032bbb4780df3beedf58c6f9e1fbee16729e8940a8 (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** SERS codes for colourants, mixtures and commercial products acquired in solution or on hair.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset for: DyeSPY: Establishing the First Forensic SERS Reference for Hair Dye Colorant Evidence — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18881839/files/ALL_SPEC.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Excludes synD and duplicate AuNRs aliases. Shares 200 curves with the hair brand series. Group by curve_group across releases. Formulation codes do not identify donors.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 4 fields, Y: 2 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Aidan P. Holman; Avery Maalouf; Dmitry Kurouski (2026). Dataset for: DyeSPY: Establishing the First Forensic SERS Reference for Hair Dye Colorant Evidence. Version v1. https://doi.org/10.5281/zenodo.18881839
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1021/acs.analchem.5c05023](https://doi.org/10.1021/acs.analchem.5c05023)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `4160c555ed649fe7018561e948f5a2b14576e57cec43b5951a15fdb4c68e02eb`
- **Processing hash:** `ccbf4af78efd79a9e01bfcf82d87055f395aa51f4e539928af9d55993fe1cf80` | **metadata hash:** `76b4e8d5d321307ad73089329747640544eacdef59c04db7b115df2adaad108a`
