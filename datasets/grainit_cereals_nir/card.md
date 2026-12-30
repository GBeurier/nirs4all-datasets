# Datasheet — GraiNit spectra of barley, maize and wheat

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Three member-specific reference dictionaries with percentages on an as-is basis. Zero placeholders are masked in the numeric assays.
- **Keywords:** Food & beverages, NIR
- **Contributor:** sensAIfood (IG19145)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 683 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Barley_sensAIfood_Grainit.csv | AuroraNIR | NIR | 950–1650 nm | 86 | 351 |
| X2 | Corn_sensAIfood_Grainit.csv | AuroraNIR | NIR | 950–1650 nm | 187 | 351 |
| X3 | Wheat_sensAIfood_Grainit.csv | AuroraNIR | NIR | 950–1650 nm | 410 | 351 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| ID | metadata | categorical | *Not specified.* | n=683, missing=0, classes=410, top 1 (×3) |
| Spectrometer | metadata | categorical | *Not specified.* | n=683, missing=0, classes=1, top AuroraNIR (×683) |
| Cereal | metadata | categorical | *Not specified.* | n=683, missing=0, classes=3, top wheat (×410) |
| Variety | metadata | categorical | *Not specified.* | n=683, missing=0, classes=1, top Unknown (×683) |
| Country | metadata | categorical | *Not specified.* | n=683, missing=0, classes=3, top Italy (×519) |
| Year | metadata | categorical | *Not specified.* | n=683, missing=0, classes=4, top 2016 (×383) |
| member | metadata | categorical | *Not specified.* | n=683, missing=0, classes=3, top Wheat_sensAIfood_Grainit.csv (×410) |
| preparation | metadata | categorical | *Not specified.* | n=683, missing=0, classes=1, top whole (×683) |
| reading | metadata | categorical | *Not specified.* | n=683, missing=0, classes=683, top 1:1 (×1) |
| moisture_raw | metadata | categorical | *Not specified.* | n=683, missing=0, classes=450, top 12.4 (×24) |
| moisture_unit | metadata | categorical | *Not specified.* | n=683, missing=0, classes=1, top % (×683) |
| moisture_method | metadata | categorical | *Not specified.* | n=683, missing=0, classes=2, top Infrattec (Italy), Kjeldahl for the other countries (×410) |
| moisture | target | numeric | % | n=683, missing=12, range 4.11–38.3, mean 14.51 ± 5.355 |
| protein_raw | metadata | categorical | *Not specified.* | n=683, missing=0, classes=459, top 13.7 (×9) |
| protein_unit | metadata | categorical | *Not specified.* | n=683, missing=0, classes=1, top % as is (×683) |
| protein_method | metadata | categorical | *Not specified.* | n=683, missing=0, classes=2, top Infrattec (Italy), Oven for the other countries (×410) |
| protein | target | numeric | % | n=683, missing=7, range 5.42–17.09, mean 11 ± 2.942 |
| moisture_basis | metadata | categorical | *Not specified.* | n=683, missing=0, classes=1, top % as is (×683) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Three member-specific reference dictionaries with percentages on an as-is basis. Zero placeholders are masked in the numeric assays.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- 2) sensAIfood cereal NIR data (wheat, corn, barley) and reference protein and moisture (Grainit set) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15838272/files/sensAIfood_Grainit.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Reference methods are table-level declarations. Outside Italy the analytical assignment is unresolved. Repeated spectra occur. IDs may recur in other collections.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.; Outside Italy the dictionary appears to reverse the oven and Kjeldahl assignments. Check with the depositor.
- **Curated views:** M: 10 fields, Y: 2 fields, passport: 6 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. sensAIfood (IG19145) (2025). 2) sensAIfood cereal NIR data (wheat, corn, barley) and reference protein and moisture (Grainit set). Version 1. https://doi.org/10.5281/zenodo.15838272. Data contribution by Paolo Berzaghi. © sensAIfood (IG19145)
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
- **Content hash:** `ad60af7a430c7635e435ef1556da637d7b4706687d16b30c0dba342cae6a0419`
- **Processing hash:** `49c782ee8cc3959b97715660989088956bb5cf225747f6b445d12ea858a997d4` | **metadata hash:** `8da0b9f701a282523bc77de53bbbf8ab96cb974af0891e7e6c4c99cb68a1c4da`
