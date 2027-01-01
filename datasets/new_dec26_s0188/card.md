# Datasheet — RWTH DMAPs citric acid and citrates

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry and biochemistry
- **Description:** Raman · Chemistry and biochemistry. 1 spectral block(s) in the reviewed conversion of S0188. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0188, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 45 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | X | *Not specified.* | Raman | 99.9–3425 cm-1 | 45 | 11084 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Citric acid (CA) [mol/mol] | target | numeric | mol/mol | n=45, missing=0, range 0–0.02114, mean 0.005059 ± 0.006912 |
| Citrate 1 (CA-) [mol/mol] | target | numeric | mol/mol | n=45, missing=0, range 0–0.01107, mean 0.00543 ± 0.003916 |
| Citrate 2 (CA2-) [mol/mol] | target | numeric | mol/mol | n=45, missing=0, range 0–0.008331, mean 0.003016 ± 0.003151 |
| Citrate 3 (CA3-) [mol/mol] | target | numeric | mol/mol | n=45, missing=0, range 0–0.01011, mean 0.000693 ± 0.00191 |
| water [mol/mol] | target | numeric | mol/mol | n=45, missing=0, range 0.9785–1, mean 0.9858 ± 0.003977 |
| alignment | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- RWTH DMAPs citric acid and citrates — kind `url`, access `manual`, license *Not specified.*: `https://gitlab.git.nrw/rwth-avt-svt/public/manifold-learning-dmaps-and-target-determination-with-y-ae`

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
- **Processing hash:** `94c3e2405f9036ae89cee39a935d6f13d7f6a5dc649447af69f6acf759fb6ebf` | **metadata hash:** `c8ba65dfe0a28813f8223c67cd901312a4eeb33cac9a8c4cb1e76c089c355123`
