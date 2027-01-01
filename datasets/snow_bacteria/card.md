# Datasheet — Antarctic green snow bacteria

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Microbiology and bioprocessing
- **Description:** MIR · Microbiology and bioprocessing. 1 spectral block(s) in the reviewed conversion of S0069. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0069, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 45 sample(s), 795 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 13–23 (mean 17.67).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | ftir | Vertex 70 | MIR | 499.5–3990 cm-1 | 795 | 1811 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| code | metadata | categorical | *Not specified.* | n=795, missing=0, classes=779, — |
| genus | target | categorical | *Not specified.* | n=795, missing=0, classes=9, — |
| species | metadata | categorical | *Not specified.* | n=795, missing=0, classes=15, — |
| isolate | metadata | categorical | *Not specified.* | n=795, missing=0, classes=45, — |
| medium | metadata | categorical | *Not specified.* | n=795, missing=0, classes=1, — |
| temperature | metadata | categorical | *Not specified.* | n=795, missing=0, classes=1, — |
| conditions | metadata | categorical | *Not specified.* | n=795, missing=0, classes=2, — |
| br | metadata | categorical | *Not specified.* | n=795, missing=0, classes=3, — |
| tr | metadata | categorical | *Not specified.* | n=795, missing=0, classes=4, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Antarctic green snow bacteria — kind `url`, access `open`, license *Not specified.*: `https://zenodo.org/records/4297950`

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
- **Processing hash:** `1f36732a28160fffcef75fc3e2189b3dc70dacf9174a55c791958ed1caad09b9` | **metadata hash:** `98a7dd858a5f196eb89fbaffb00ffd570b2add241bbd91c59cc8da4a3a1f859a`
