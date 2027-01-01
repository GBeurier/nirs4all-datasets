# Datasheet — Spectral and elemental data (MIR, NIR, XRF) from soil and charred material in fire-managed Cerrado areas (Brazil)

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** NIR + MIR · Soil science. 6 spectral block(s) in the reviewed conversion of S0224. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0224, NIR, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 504 sample(s), 1008 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Solo_MIR_MIF.xlsx | *Not specified.* | MIR | 603–3998 cm-1 | 144 | 680 |
| X2 | Solo_MIR_SMIF.xlsx | *Not specified.* | MIR | 603–3998 cm-1 | 216 | 680 |
| X3 | Solo_VISNIR_MIF.xlsx | *Not specified.* | NIR | 350–2500 nm | 144 | 2151 |
| X4 | Solo_VISNIR_SMIF.xlsx | *Not specified.* | NIR | 350–2500 nm | 216 | 2151 |
| X5 | CINZAS MIR | *Not specified.* | MIR | 603–3998 cm-1 | 144 | 680 |
| X6 | CINZAS NIR | *Not specified.* | NIR | 350–2500 nm | 144 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| ID_unico | metadata | numeric | *Not specified.* | n=1008, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| fracao | metadata | text | *Not specified.* | *Not specified.* |
| amostra | metadata | text | *Not specified.* | *Not specified.* |
| coleta | metadata | text | *Not specified.* | *Not specified.* |
| amostra.1 | metadata | text | *Not specified.* | *Not specified.* |
| C_g_kg | target | numeric | g/kg | n=1008, missing=288, range 0.1329–236.7, mean 34.75 ± 39.23 |
| CP_g_kg | target | numeric | g/kg | n=1008, missing=288, range -1.385–231.9, mean 10.43 ± 25.54 |
| condition | metadata | text | *Not specified.* | *Not specified.* |
| group_id | metadata | text | *Not specified.* | *Not specified.* |
| cinzas_C% | metadata | numeric | *Not specified.* | n=1008, missing=720, range —, mean *Not specified.* ± *Not specified.* |
| cinzas_C_gkg | target | numeric | g/kg | n=1008, missing=720, range 0.3847–712.1, mean 250 ± 164.5 |
| cinzas_CP_pura% | metadata | numeric | *Not specified.* | n=1008, missing=720, range —, mean *Not specified.* ± *Not specified.* |
| cinzas_CP_pura_gkg | target | numeric | g/kg | n=1008, missing=720, range 0.3116–607.2, mean 86.47 ± 118.3 |
| cinzas_CP_diluida% | metadata | numeric | *Not specified.* | n=1008, missing=720, range —, mean *Not specified.* ± *Not specified.* |
| cinzas_CP_diluido100_gkg | metadata | numeric | *Not specified.* | n=1008, missing=720, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- Spectral and elemental data (MIR, NIR, XRF) from soil and charred material in fire-managed Cerrado areas (Brazil) — kind `url`, access `manual`, license *Not specified.*: `https://data.mendeley.com/datasets/nfv6wytbgk/1`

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
- **Processing hash:** `c94417dbdbfa2706a72ea241bcffd5f63d82decbc952af61d7e9faaea20ef1a3` | **metadata hash:** `d334ee4d4d47abba0f347a9635f93ce3927782974025a443338a6c20973199fc`
