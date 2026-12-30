# Datasheet — Tomato taste compounds and soluble solids

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Reference columns B to G from each varietal sheet, in their original units. The general model sheets are redundant.
- **Keywords:** Food & beverages, NIR
- **Contributor:** Ibañez, Ginés; Cebolla-Cornejo, Jaime; Martí, Raul; Roselló, Salvador; Valcárcel, Mercedes

## Composition

- **Alignment:** sample level; 648 sample(s), 650 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–2 (mean 1.003).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Tomato | *Not specified.* | NIR | 903–2095 nm | 650 | 174 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| native_number | metadata | categorical | *Not specified.* | n=650, missing=0, classes=135, top 1 (×10) |
| ssc | target | numeric | °Brix | n=650, missing=0, range 2.95–9.15, mean 4.785 ± 0.8035 |
| malic | target | numeric | g/kg | n=650, missing=0, range 0.3245–4.015, mean 1.283 ± 0.5111 |
| citric | target | numeric | g/kg | n=650, missing=0, range 2.026–24.7, mean 5.061 ± 2.195 |
| glutamic | target | numeric | g/kg | n=650, missing=0, range 0.2773–4.352, mean 1.531 ± 0.6596 |
| fructose | target | numeric | g/kg | n=650, missing=0, range 5.092–38.3, mean 15.39 ± 4.531 |
| glucose | target | numeric | g/kg | n=650, missing=0, range 6.104–38.63, mean 14.13 ± 4.21 |
| source_sheet | metadata | categorical | *Not specified.* | n=650, missing=0, classes=10, top Processing tomato E_CAL (×135) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Reference columns B to G from each varietal sheet, in their original units. The general model sheets are redundant.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Non-destructive determination of taste-related compounds in tomato using NIR spectra — kind `url`, access `open`, license CC-BY-SA-4.0: `https://zenodo.org/records/10633732/files/Data%20Journal%20of%20Food%20Engineering%202019_Non-destructive%20determination%20of%20taste-related%20compounds%20in%20tomato%20using%20NIR.xlsx?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Two duplicated profiles bridge varietal groups, including a CAL to VAL repeat. Native subsets are descriptive only. Retain the CC BY-SA 4.0 conditions on adaptations.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 2 fields, Y: 6 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Ibañez, Ginés; Cebolla-Cornejo, Jaime; Martí, Raul; Roselló, Salvador; Valcárcel, Mercedes (2019). Non-destructive determination of taste-related compounds in tomato using NIR spectra. Version v1. https://doi.org/10.5281/zenodo.10633732
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.jfoodeng.2019.07.004](https://doi.org/10.1016/j.jfoodeng.2019.07.004)

## Distribution

- **License:** CC-BY-SA-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-SA-4.0. https://creativecommons.org/licenses/by-sa/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `bc08411fe8f81db5dc78e1e8ac5da22252568062635cadf5609001823b087612`
- **Processing hash:** `022781d684ddf64a6677b793e18cc9ccd83cfbb3b14b18734d026dadaeabb2c2` | **metadata hash:** `3389adf83f1ff296c3f75f65692f395d3191d613c9d7308f4c424ca968bc36f7`
