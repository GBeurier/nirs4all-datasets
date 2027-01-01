# Datasheet — SOMSpec solid proteins and films

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry and biochemistry
- **Description:** MIR · Chemistry and biochemistry. 2 spectral block(s) in the reviewed conversion of S0505. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0505, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 80 sample(s), 80 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | X1 | *Not specified.* | MIR | 1600–1800 cm-1 | 50 | 201 |
| X2 | X2 | *Not specified.* | MIR | 1601–1799 cm-1 | 30 | 207 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| helix | target | numeric | fraction | n=80, missing=30, range 0–0.74, mean 0.2752 ± 0.2203 |
| sheet | target | numeric | fraction | n=80, missing=30, range 0–0.62, mean 0.223 ± 0.178 |
| turn | target | numeric | fraction | n=80, missing=30, range 0.04–0.27, mean 0.1258 ± 0.04209 |
| helix310 | target | numeric | fraction | n=80, missing=30, range 0–0.13, mean 0.0378 ± 0.03259 |
| random | target | numeric | fraction | n=80, missing=30, range 0.13–0.73, mean 0.3384 ± 0.1156 |
| protein | metadata | text | *Not specified.* | *Not specified.* |
| helix_pct | target | numeric | % | n=80, missing=50, range 0–78.8, mean 32.39 ± 22.66 |
| sheet_pct | target | numeric | % | n=80, missing=50, range 0–46, mean 19.23 ± 14.9 |
| other_pct | target | numeric | % | n=80, missing=50, range 21.2–94.6, mean 48.38 ± 13.92 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- SOMSpec solid proteins and films — kind `url`, access `open`, license *Not specified.*: `https://doi.org/10.25949/16641538.v1`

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
- **Processing hash:** `8487fc8cbf35b0ecd1e5b173ce773d493eebd28be81145f4ee251f9439eccb5c` | **metadata hash:** `b37b7449232bec86546f54d312564b1f09814be360f40f9164f124925079700f`
