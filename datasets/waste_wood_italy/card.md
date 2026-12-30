# Datasheet — Industrial waste wood in northern Italy

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Fuels
- **Description:** Field and laboratory absorbance, moisture and net calorific values of industrial waste wood.
- **Keywords:** Fuels, NIR
- **Contributor:** Manuela Mancini; Åsmund Rinnan

## Composition

- **Alignment:** sample level; 384 sample(s), 5122 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 10–20 (mean 11.43).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | field | MicroNIR OnSite | NIR | 908.1–1676 nm | 3842 | 125 |
| X2 | lab | MicroNIR OnSite | NIR | 908.1–1676 nm | 1280 | 125 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| lot | metadata | numeric | *Not specified.* | n=5122, missing=0, range 1–16, mean 8.499 ± 4.61 |
| rep | metadata | numeric | *Not specified.* | n=5122, missing=0, range 1–384, mean 152.5 ± 118.7 |
| day | metadata | numeric | *Not specified.* | n=5122, missing=0, range 1–2, mean 1.437 ± 0.4961 |
| moisture | target | numeric | % | n=5122, missing=3202, range 14.43–47.41, mean 29.23 ± 8.535 |
| pcn_reported | metadata | numeric | *Not specified.* | n=5122, missing=3202, range 8596–1.533e+04, mean 1.204e+04 ± 1766 |
| scan | metadata | numeric | *Not specified.* | n=5122, missing=0, range 1–13, mean 5.51 ± 2.877 |
| net_calorific | target | numeric | J/g | n=5122, missing=3262, range 8596–1.533e+04, mean 1.204e+04 ± 1793 |
| rep2 | metadata | numeric | *Not specified.* | n=5122, missing=3842, range 1–128, mean 64.5 ± 36.96 |
| aliquot | metadata | categorical | *Not specified.* | n=5122, missing=3842, classes=2, top labA (×640) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Field and laboratory absorbance, moisture and net calorific values of industrial waste wood.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Sampling study and collection phase (mNIR data) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/4896523/files/DT-Lab_210602_v01.csv?download=1`
- Sampling study and collection phase (mNIR data) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/4896523/files/DT-Sam_Red_210302_v01.csv?download=1`
- Sampling study and collection phase (mNIR data) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/4896523/files/DT-Sam_Tot_210602_v01.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The reduced field file is a strict subset and adds annotations only. S8-7 and S8-14 have conflicting calorific values and are masked.
- **Curated views:** M: 7 fields, Y: 2 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Manuela Mancini; Åsmund Rinnan (2021). Sampling study and collection phase (mNIR data). Version v1. https://doi.org/10.5281/zenodo.4896523
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.renene.2021.05.137](https://doi.org/10.1016/j.renene.2021.05.137)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `56ee313526427a32f890305d9d430efd57897040c940fcb4d2c25c9bbb5494f7`
- **Processing hash:** `045e45ece89098c56e8f1424fb40bbbdabb4b8706f7e56bf1af555da5e68905d` | **metadata hash:** `f17fa9f87944078fe8756f4d1175074d5228f3cb70b2ff71939d3464d6235825`
