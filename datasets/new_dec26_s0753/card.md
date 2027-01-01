# Datasheet — GitHub - ZJUT-ERCISS-home/RamanDB · GitHub

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry and biochemistry
- **Description:** Raman · Chemistry and biochemistry. 2 spectral block(s) in the reviewed conversion of S0753. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0753, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 20 sample(s), 20 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | X1 | *Not specified.* | Raman | 145.7–3320 none | 10 | 2048 |
| X2 | X2 | *Not specified.* | Raman | 145.7–3320 none | 10 | 2048 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| AcquireNum | metadata | text | *Not specified.* | *Not specified.* |
| CCDCalcuTemp | metadata | text | *Not specified.* | *Not specified.* |
| CCDOriginalTemp | metadata | text | *Not specified.* | *Not specified.* |
| LightSourceCalcuTemp | metadata | text | *Not specified.* | *Not specified.* |
| LightSourceOriginalTemp | metadata | text | *Not specified.* | *Not specified.* |
| ExpTime | metadata | text | *Not specified.* | *Not specified.* |
| substance | target | categorical | *Not specified.* | n=20, missing=0, classes=2, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- GitHub - ZJUT-ERCISS-home/RamanDB · GitHub — kind `url`, access `manual`, license *Not specified.*: `https://github.com/ZJUT-ERCISS-home/RamanDB`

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
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** No redistribution grant for the assembled material.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `*Not specified.*`
- **Processing hash:** `083055add67570e5e5cf1f28c7170511831c0358eef773473877bb536402bc9a` | **metadata hash:** `a153a210d11853d5baf06a681ee398f9342b473b65d526a567e1a4b0a264e426`
