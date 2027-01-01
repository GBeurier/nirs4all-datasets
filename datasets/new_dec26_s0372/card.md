# Datasheet — Spectral Library of Impervious Urban Materials

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Materials and textiles
- **Description:** NIR + MIR · Materials and textiles. 2 spectral block(s) in the reviewed conversion of S0372. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0372, NIR, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 74 sample(s), 148 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | LUMA_SLUM_IR.csv | *Not specified.* | TIR | 8.002–14 none | 74 | 556 |
| X2 | LUMA_SLUM_SW.csv | *Not specified.* | VSWIR | 348.1–2506 nm | 74 | 988 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| signal_role | metadata | text | *Not specified.* | *Not specified.* |
| surface | target | categorical | *Not specified.* | n=148, missing=0, classes=10, — |
| library_page | metadata | numeric | *Not specified.* | n=148, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| native_axis_unit | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- Spectral Library of Impervious Urban Materials — kind `url`, access `manual`, license *Not specified.*: `https://zenodo.org/records/4263842`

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
- **Processing hash:** `46edf89bb17479cd0000d24f9c5f741cab889948f87106745c3fe678b9ef2289` | **metadata hash:** `01987c2606592ac2ae7120e14404cdd867163412466ebc0f583be880621c301a`
