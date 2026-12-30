# Datasheet — Commercial hair colour SERS

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Pharmaceutical & forensic
- **Description:** Spectral observations of commercial hair dyes with brand, permanence and colour labels.
- **Keywords:** Pharmaceutical & forensic, Raman
- **Contributor:** Samantha Higgins; Dmitry Kurouski

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 1713 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | sers | *Not specified.* | Raman | 308.5–1952 cm-1 | 1713 | 1340 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Label | metadata | categorical | *Not specified.* | n=1713, missing=0, classes=1713, top Clairol_Perm_Auburn_35s_1.8mW 2022 April 07  1 (×1) |
| Brand | target | categorical | *Not specified.* | n=1713, missing=0, classes=4, top Ion (×754) |
| Type | target | categorical | *Not specified.* | n=1713, missing=0, classes=3, top Perm (×801) |
| Color | target | categorical | *Not specified.* | n=1713, missing=0, classes=7, top Brown (×305) |
| curve_group | metadata | categorical | *Not specified.* | n=1713, missing=0, classes=1713, top dc64ba86efb93a5cc4540f32d95307ea46e588f33b69c184570ec198c83bf7e8 (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Spectral observations of commercial hair dyes with brand, permanence and colour labels.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset for: Surface-enhanced Raman spectroscopy enables highly accurate identification of different brands, types and colors of hair dyes — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18881751/files/All_Spectra_Raw.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Two hundred Ion curves also occur in DyeSPY. Group by curve_group across releases. No donor or physical specimen count inferred.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 3 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Samantha Higgins; Dmitry Kurouski (2026). Dataset for: Surface-enhanced Raman spectroscopy enables highly accurate identification of different brands, types and colors of hair dyes. Version v1. https://doi.org/10.5281/zenodo.18881751
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.talanta.2022.123762](https://doi.org/10.1016/j.talanta.2022.123762)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `dc66db7951531ac1351bfa228d75b18922fc87ca9016839c4b77294982c6423c`
- **Processing hash:** `f2da94f8908acf7e6bc70698b5e27a219f661f9de586ee3cbaf8f93839b26bcd` | **metadata hash:** `1672d2eefe5d1cc583901b8d78d477b923b8eef822a1f1cb58baf5588a9b1ece`
