# Datasheet — Spectral transfer for organic waste and plants

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Agriculture and livestock
- **Description:** NIR · Agriculture and livestock. 3 spectral block(s) in the reviewed conversion of S0395. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0395, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 127 sample(s), 315 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | X1 | NIRSystem5000 | NIR | 1100–2498 nm | 106 | 700 |
| X2 | X2 | ANTARIS II | NIR | 4000–1e+04 cm-1 | 82 | 1557 |
| X3 | X3 | NIRFlex N-500 | NIR | 4000–1e+04 cm-1 | 127 | 1501 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| LBE sample code | metadata | text | *Not specified.* | *Not specified.* |
| SELMET sample code | metadata | text | *Not specified.* | *Not specified.* |
| IJPB sampl code | metadata | text | *Not specified.* | *Not specified.* |
| Sample nature | target | categorical | *Not specified.* | n=315, missing=0, classes=45, — |
| BUCHI NIRFlex N-500 spectrum | metadata | text | *Not specified.* | *Not specified.* |
| FOSS NIR-System5000 spectrum | metadata | text | *Not specified.* | *Not specified.* |
| ThermoScientific ANTARIS II spectrum | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- Spectral transfer for organic waste and plants — kind `url`, access `open`, license *Not specified.*: `https://entrepot.recherche.data.gouv.fr/dataset.xhtml?persistentId=doi%3A10.15454%2FZ9RW2M`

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
- **Processing hash:** `d42800e42445fb440808bb82eea3c5d49165693b14ed91a672096fcf2fd73810` | **metadata hash:** `eed316b3da3859aa776b9bd1da85ab0ad64e340981dcc0cc09b29758a6091cbe`
