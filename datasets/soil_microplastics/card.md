# Datasheet — Spectral data of PE and PP microplastics in soil (FT-NIR & ATR-FTIR)

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers and microplastics
- **Description:** NIR + MIR · Polymers and microplastics. 4 spectral block(s) in the reviewed conversion of S0315. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0315, NIR, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 37 sample(s), 1200 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | nir_pp | *Not specified.* | NIR | 4000–1e+04 cm-1 | 300 | 1557 |
| X2 | nir_pe | *Not specified.* | NIR | 4000–1e+04 cm-1 | 300 | 1557 |
| X3 | atr_pe | *Not specified.* | MIR | 399.7–4000 cm-1 | 300 | 7469 |
| X4 | atr_pp | *Not specified.* | MIR | 399.7–4000 cm-1 | 300 | 7469 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| polymer_series | metadata | categorical | *Not specified.* | *Not specified.* |
| source_level | metadata | numeric | *Not specified.* | *Not specified.* |
| source_row | metadata | numeric | *Not specified.* | *Not specified.* |
| native_polymer_level | target | numeric | *Not specified.* | n=1200, missing=0, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Spectral data of PE and PP microplastics in soil (FT-NIR & ATR-FTIR) — kind `url`, access `open`, license *Not specified.*: `https://data.mendeley.com/datasets/kzrhpw4fg6/1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The source review covers a subset of the original material.; Additional reference data require separate access. They may be absent from the source download.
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
- **Processing hash:** `e3296bd15d2dbb4dea9bb3d291a03e1aed6c6f0eb387e7bd58b9fa0ed05531ff` | **metadata hash:** `a2f09da21d6330abfc09bdb2de652615d252f4f419a662dc9d2917a527552c65`
