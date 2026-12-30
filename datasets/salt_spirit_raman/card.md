# Datasheet — Table salts and aged Chinese spirits by Raman spectroscopy

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Two separate tables from one release. For spirits, codes 0 and 1 mean 5 and 26 years. The salt dictionary describes C1 as Chinese well salt and C2 as Australian sea salt. Its mapping to the numeric export codes 0 and 1 is unresolved.
- **Keywords:** Food & beverages, Raman
- **Contributor:** Yinsheng Zhang

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 241 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Salt | Thermo Fisher DXR2xi | Raman | 49.9–3400 cm-1 | 120 | 1738 |
| X2 | Spirit | *Not specified.* | Raman | 251–2339 cm-1 | 121 | 2089 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Label | metadata | categorical | *Not specified.* | n=241, missing=0, classes=2, top 0 (×124) |
| material | metadata | categorical | *Not specified.* | n=241, missing=0, classes=2, top Spirit (×121) |
| reading | metadata | categorical | *Not specified.* | n=241, missing=0, classes=241, top Salt:10 (×1) |
| salt_class | target | categorical | *Not specified.* | n=241, missing=121, classes=2, top Salt 0 (×62) |
| spirit_vintage | target | categorical | *Not specified.* | n=241, missing=120, classes=2, top 5-year (×62) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Native binary salt label. No country or salt type is assigned to 0 or 1. Vintage label decoded according to vintage_7344_Y5Y26 desc.txt, 0 for 5-year and 1 for 26-year liquor.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Raman spectra datasets and source code for classifiablity analysis research — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-api/zip/bcypsfmcw8/download/1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Labels are specific to their table. The salt description gives a DXR2xi and 532 nm laser. The spirit export contains 2,089 channels to 2339 instead of the described 2,088 to 2338. Salt export limits also differ from the protocol. Keep source codes and label-related fields out of predictors.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 2 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Yinsheng Zhang (2023). Raman spectra datasets and source code for classifiablity analysis research. Version 1. https://doi.org/10.17632/bcypsfmcw8.1
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.focha.2023.100342](https://doi.org/10.1016/j.focha.2023.100342)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `31df4c51f1f50ff14f575a8eda8d72b634c9623300537db17dc921417f735863`
- **Processing hash:** `0a1d531e171ad42a542125daecbbbe0e70b8be7427b31fdcb021f5020ae7e1dd` | **metadata hash:** `19a09976d0d25de14c283d1e91b18b7da578f347340fba655059dea51a8c53b4`
