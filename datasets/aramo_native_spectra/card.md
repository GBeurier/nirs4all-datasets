# Datasheet — XRD and VNIR-SWIR dataset - RAW

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Geology and minerals
- **Description:** NIR · Geology and minerals. 1 spectral block(s) in the reviewed conversion of S0206. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0206, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 904 sample(s), 904 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | vnir_swir | FieldSpec 4 Hi-Res | VSWIR | 350–2500 nm | 904 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| member | metadata | categorical | *Not specified.* | n=904, missing=0, classes=904, — |
| acquisition_time | metadata | categorical | *Not specified.* | n=904, missing=0, classes=904, — |
| instrument_number | metadata | numeric | *Not specified.* | n=904, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| scans | metadata | numeric | *Not specified.* | n=904, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| source_comment | metadata | categorical | *Not specified.* | n=904, missing=0, classes=2, — |
| origin | target | categorical | *Not specified.* | n=904, missing=0, classes=2, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- XRD and VNIR-SWIR dataset - RAW — kind `url`, access `open`, license *Not specified.*: `https://zenodo.org/records/13843318`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The source review covers a subset of the original material.
- **Curated views:** *Not specified.*. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** *Not specified.*
- **Access policy:** Consult the original provider for its terms. The local conversion is restricted.

### Related publications

- *No related publication.*

## Distribution

- **License:** LicenseRef-LocalOnly
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** No redistribution grant for the assembled material.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `*Not specified.*`
- **Processing hash:** `5f75ce16e93d420253dc0698d6dd37a007786eff15ed2874de0315521bf0bdbd` | **metadata hash:** `81f69865e3ba28e35d4083499f5e2134c79f0f2d23acbe558991b4ac1d563407`
