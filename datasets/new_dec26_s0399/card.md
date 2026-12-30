# Datasheet — USGS southern Alaska

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Geology and minerals
- **Description:** NIR · Geology and minerals. 1 spectral block(s) in the reviewed conversion of S0399. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0399, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; 273 sample(s), 273 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Alaska | ASD FieldSpec 4 Hi-Res NG | NIR | 350–2500 nm | 273 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| SampleID | metadata | text | *Not specified.* | *Not specified.* |
| Location_description | metadata | text | *Not specified.* | *Not specified.* |
| LatWGS84 | metadata | numeric | *Not specified.* | n=273, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| LonWGS84 | metadata | numeric | *Not specified.* | n=273, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| Collection_Date | metadata | text | *Not specified.* | *Not specified.* |
| Sample_type | target | categorical | *Not specified.* | n=273, missing=0, classes=3, — |
| Measurement_type | metadata | text | *Not specified.* | *Not specified.* |
| Measurement_location | metadata | text | *Not specified.* | *Not specified.* |
| Hand_sample | metadata | text | *Not specified.* | *Not specified.* |
| Rock_surface_type | metadata | text | *Not specified.* | *Not specified.* |
| Unnamed: 10 | metadata | text | *Not specified.* | *Not specified.* |
| group_id | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- USGS southern Alaska — kind `url`, access `manual`, license *Not specified.*: `https://doi.org/10.5066/p96vbu9u`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** *Not specified.*
- **Curated views:** *Not specified.*. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** *Not specified.*
- **Access policy:** Consult the original provider for its terms. The local conversion is restricted.

### Related publications

- *No related publication.*

## Distribution

- **License:** LicenseRef-LocalOnly
- **Tier:** private — Private material is not openly redistributable. Check access conditions with the original provider.
- **Redistribution rights:** No redistribution grant for the assembled material.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `*Not specified.*`
- **Processing hash:** `652ae6e236a3664cd899e232b92149158dd3fbf613e0bc1b4f5c0c606fd16183` | **metadata hash:** `ba421f874338c9fb993b712fc2d4e878ca62e7711a09059c6b96ca3a45f2e0f4`
