# Datasheet — Easylift fibre Raman controls

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Raw confocal Raman traces of adhesive, fibre and glass preparations.
- **Keywords:** Polymers & manufactured materials, Raman
- **Contributor:** Andrew Jackson; Amy Osborne; Claire Gwinnett

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 4 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | grid_1 | inVia | Raman | 190.1–2529 cm-1 | 1 | 842 |
| X2 | grid_2 | inVia | Raman | 164.7–2529 cm-1 | 1 | 850 |
| X3 | grid_3 | inVia | Raman | 161.5–2529 cm-1 | 1 | 851 |
| X4 | grid_4 | inVia | Raman | 515.1–1806 cm-1 | 1 | 1015 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| member | metadata | categorical | *Not specified.* | n=4, missing=0, classes=4, top 3. Raman/data/Easylift Tape Control.csv (×1) |
| preparation | target | categorical | *Not specified.* | n=4, missing=0, classes=4, top Easylift Tape Control (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Raw confocal Raman traces of adhesive, fibre and glass preparations.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Microplastic pollution isolation - a forensic science approach — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/jzppg7h8j4/files/889507f6-c3e7-48a3-8d11-fc95f81893d5/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Recovery percentages belong to a separate experiment and cannot label individual spectra.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Andrew Jackson; Amy Osborne; Claire Gwinnett (2021). Microplastic pollution isolation - a forensic science approach. Version 1. https://doi.org/10.17632/jzppg7h8j4.1
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.envadv.2021.100066](https://doi.org/10.1016/j.envadv.2021.100066)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `195b4b1c0aa3f7a277ace404e2fde22a1bd478e41320293333ecfca71d39d972`
- **Processing hash:** `1695b127f149fbab7ddb2be6253808eee90b64bf1461bffe48904a5eda846714` | **metadata hash:** `e87a6bf032f788016e698cfc9a562c4a9e9a00232a29f5bf424d95576573db1c`
