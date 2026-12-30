# Datasheet — Hair dyes during burial in soil

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Pharmaceutical & forensic
- **Description:** Raw hair SERS readings with dye code, exposure week and soil code.
- **Keywords:** Pharmaceutical & forensic, Raman
- **Contributor:** Aidan P. Holman; Mackenzi Peterson; Emily Linhart; Dmitry Kurouski

## Composition

- **Alignment:** sample level; 24 sample(s), 6501 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 29–700 (mean 270.9).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | burial | IsoPlane-320 | Raman | 308.5–1952 cm-1 | 6501 | 1340 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Week | target | categorical | *Not specified.* | n=6501, missing=0, classes=8, top Week2 (×930) |
| Color | target | categorical | *Not specified.* | n=6501, missing=0, classes=6, top PBA (×2100) |
| Soil | target | categorical | *Not specified.* | n=6501, missing=0, classes=4, top STC (×2170) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Raw hair SERS readings with dye code, exposure week and soil code.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset for: Using surface-enhanced Raman spectroscopy to probe artificial dye degradation on hair buried in multiple soils for up to eight weeks — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18881633/files/All_Spectra_Raw.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Color and soil groups are conservative series keys. Biological donors are unidentified. Two confirmed file copies are omitted.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 2 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Aidan P. Holman; Mackenzi Peterson; Emily Linhart; Dmitry Kurouski (2026). Dataset for: Using surface-enhanced Raman spectroscopy to probe artificial dye degradation on hair buried in multiple soils for up to eight weeks. Version v1. https://doi.org/10.5281/zenodo.18881633
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1038/s41598-024-57147-2](https://doi.org/10.1038/s41598-024-57147-2)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `e68cab380859dad86b305bb3ef2129244f28ff1ef0ff228a902a895e8803ffc9`
- **Processing hash:** `4f9c0f4125185c60675c7b2571ee340c7e5e447978cf184a96d4c28b70e63b53` | **metadata hash:** `7ccbea074597fcd5ffc2f77ed7e4f8f05b9b13cdc54aa1ce50ecc2598620e3f3`
