# Datasheet — Type 2 diabetes in saliva

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Medicine and biology
- **Description:** MIR · Medicine and biology. 2 spectral block(s) in the reviewed conversion of S0434. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0434, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; *Not specified.* sample(s), 1040 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | X1 | *Not specified.* | MIR | 399.2–4001 cm-1 | 500 | 3736 |
| X2 | X2 | *Not specified.* | MIR | 399.2–4001 cm-1 | 540 | 3736 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| series | metadata | numeric | *Not specified.* | *Not specified.* |
| HEMOGLOBIN | target | numeric | % | n=1040, missing=540, range —, mean *Not specified.* ± *Not specified.* |
| GLUCOSE | target | numeric | mg/dL | n=1040, missing=500, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- Type 2 diabetes in saliva — kind `url`, access `manual`, license *Not specified.*: `https://doi.org/10.6084/m9.figshare.19450916.v1`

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
- **Processing hash:** `4fbb9c12e3767da424e256e3812a3f1da154d349317e68f8097f6514f3b9ad56` | **metadata hash:** `830a618fa9c7e82802863106e0a04e4b6d35c7cc2d26a72b3363d92d51bb215a`
