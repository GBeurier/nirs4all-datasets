# Datasheet — Bath iron oxide Raman series

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Raman intensities for four iron oxide synthesis conditions.
- **Keywords:** Chemistry, Raman
- **Contributor:** Oliver Hammond; Karen Edler; Salvador Eslava

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 4 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | grid_1 | *Not specified.* | Raman | 63.7–1829 cm-1 | 1 | 1010 |
| X2 | grid_2 | *Not specified.* | Raman | 63.7–1829 cm-1 | 3 | 1010 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| member | metadata | categorical | *Not specified.* | n=4, missing=0, classes=4, top Data/Raman/0w-150C.txt (×1) |
| preparation | target | categorical | *Not specified.* | n=4, missing=0, classes=4, top 0w-150C (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Raman intensities for four iron oxide synthesis conditions.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Data supporting: "Microwave-assisted deep eutectic-solvothermal preparation of iron oxide nanoparticles for photoelectrochemical solar water splitting" — kind `url`, access `open`, license CC-BY-4.0: `https://researchdata.bath.ac.uk/376/1/Data.zip`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Preparation labels cannot establish an independent phase assignment.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Oliver Hammond; Karen Edler; Salvador Eslava (2017). Data supporting: "Microwave-assisted deep eutectic-solvothermal preparation of iron oxide nanoparticles for photoelectrochemical solar water splitting". Version 1. https://doi.org/10.15125/BATH-00376
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1039/C7TA02078C](https://doi.org/10.1039/C7TA02078C)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `24a1bde8c2e6f859ddbe3076c1883b125d3887c535a581c2129d198d395c37f9`
- **Processing hash:** `66780bf0af7ec9f9063c379e5621ca69c4ca0c905b70e175ce7cf09eca1e5278` | **metadata hash:** `1d0f85521723df74a77d909998debb0747770d431c97f797882cd7a47496e281`
