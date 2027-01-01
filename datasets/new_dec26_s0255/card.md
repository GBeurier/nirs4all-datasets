# Datasheet — FT-ICR MS and IR spectra of crude oils for multiblock analysis

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Fuels
- **Description:** NIR + MIR · Fuels. 3 spectral block(s) in the reviewed conversion of S0255. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0255, NIR, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; *Not specified.* sample(s), 126 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | E_Gjelsvik_2023_density_oil_FTIR_data.csv | *Not specified.* | MIR | 800–4000 cm-1 | 42 | 3201 |
| X2 | E_Gjelsvik_2023_density_oil_NIR_data.csv | *Not specified.* | NIR | 4000–9550 cm-1 | 42 | 11101 |
| X3 | APPI-FTICR MS | *Not specified.* | other | 0–2.38e+04 index | 42 | 23800 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| y_target | target | numeric | *Not specified.* | n=126, missing=0, range 0.759–0.96, mean 0.8656 ± 0.04727 |
| export_index | metadata | numeric | *Not specified.* | *Not specified.* |
| split_group | metadata | numeric | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- FT-ICR MS and IR spectra of crude oils for multiblock analysis — kind `url`, access `manual`, license *Not specified.*: `https://zenodo.org/records/7673496`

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
- **Processing hash:** `10dd80744a2ea94a535d0697bc75e20cd217207faad11cc0e86d8630c8c53d1c` | **metadata hash:** `af796bf8a4339a00fb453780f937f5871de32c6c310e09064bc728bd3624bbfb`
