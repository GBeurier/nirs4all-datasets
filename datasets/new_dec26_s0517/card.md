# Datasheet — ATR-FTIR spectra, physicochemical properties, and machine-learning code for sustainable aviation fuel blends

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Fuels
- **Description:** MIR · Fuels. 1 spectral block(s) in the reviewed conversion of S0517. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0517, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; 50 sample(s), 50 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | X | *Not specified.* | MIR | 598.8–3997 cm-1 | 50 | 2385 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Sample_ID | metadata | text | *Not specified.* | *Not specified.* |
| Viscosity -20 | target | numeric | *Not specified.* | n=50, missing=0, range 3.984–5.306, mean 4.583 ± 0.3163 |
| Viscosity -40 | target | numeric | *Not specified.* | n=50, missing=0, range 7.864–11.81, mean 9.573 ± 0.9082 |
| T10 | target | numeric | *Not specified.* | n=50, missing=0, range 166.9–175.4, mean 170.8 ± 1.442 |
| T90 | target | numeric | *Not specified.* | n=50, missing=0, range 237.3–263.4, mean 255.4 ± 6.098 |
| LHV | target | numeric | *Not specified.* | n=50, missing=0, range 43.3–44.14, mean 43.63 ± 0.1875 |
| Flash_point | target | numeric | *Not specified.* | n=50, missing=0, range 46–54.1, mean 46.65 ± 1.564 |
| Freezing_Point | target | numeric | *Not specified.* | n=50, missing=17, range -75.9–-52, mean -60.86 ± 6.946 |
| Density | target | numeric | *Not specified.* | n=50, missing=0, range 0.7541–0.797, mean 0.778 ± 0.008656 |
| Blend_Category | metadata | text | *Not specified.* | *Not specified.* |
| SAF_vol_pct | metadata | numeric | *Not specified.* | n=50, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| Jet3_vol_pct | metadata | numeric | *Not specified.* | n=50, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| Ar100_vol_pct | metadata | numeric | *Not specified.* | n=50, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| Ar150_vol_pct | metadata | numeric | *Not specified.* | n=50, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| Ar200_vol_pct | metadata | numeric | *Not specified.* | n=50, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| Total_Aromatics_vol_pct | metadata | numeric | *Not specified.* | n=50, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| Total_Volume_pct | metadata | numeric | *Not specified.* | n=50, missing=0, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- ATR-FTIR spectra, physicochemical properties, and machine-learning code for sustainable aviation fuel blends — kind `url`, access `manual`, license *Not specified.*: `https://data.mendeley.com/datasets/p8p6b6tjr5/1`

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
- **Processing hash:** `e45f2102600a51ace1523dfb32eaf8ae7890e152e8145cde53c747faa6a678eb` | **metadata hash:** `ab1f5398df2117c0d5f9f402111c855c6ec1e7fc300a0dfc02081eb2438ec47c`
