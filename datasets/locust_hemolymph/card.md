# Datasheet — Desert locust haemolymph

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Medicine and biology
- **Description:** Raman · Medicine and biology. 4 spectral block(s) in the reviewed conversion of S0553. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0553, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 377 sample(s), 18850 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | phase_raw | IsoPlane-320 | Raman | 927.9–2269 cm-1 | 5000 | 855 |
| X2 | phase_processed | IsoPlane-320 | Raman | 927.9–1630 cm-1 | 5000 | 428 |
| X3 | transition_raw | IsoPlane-320 | Raman | 927.9–2266 cm-1 | 4425 | 853 |
| X4 | transition_processed | IsoPlane-320 | Raman | 927.9–1630 cm-1 | 4425 | 428 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Sex | target | categorical | *Not specified.* | n=377, missing=177, classes=2, — |
| Env | target | categorical | *Not specified.* | n=377, missing=0, classes=2, — |
| Age | metadata | categorical | *Not specified.* | *Not specified.* |
| Cond | target | categorical | *Not specified.* | n=377, missing=200, classes=2, — |
| ED | target | categorical | *Not specified.* | n=377, missing=200, classes=9, — |
| ED1 | metadata | categorical | *Not specified.* | *Not specified.* |
| ED2 | metadata | categorical | *Not specified.* | *Not specified.* |
| Rep | metadata | categorical | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Desert locust haemolymph — kind `url`, access `open`, license *Not specified.*: `https://zenodo.org/records/19653302`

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
- **Processing hash:** `bd9a92cf2eaf7043ac6704813b67d7b83b6f65a2ae44d37b269a32768033319c` | **metadata hash:** `e41496101c25b9e281125974ade31d454f7c12b63ddbec8aefb6142d8bc9fd41`
