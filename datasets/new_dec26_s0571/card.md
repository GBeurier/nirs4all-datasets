# Datasheet — HTW-KI-Werkstatt/FuelRamanSpectraHandheld · Datasets at Hugging Face

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Fuels
- **Description:** Raman · Fuels. 1 spectral block(s) in the reviewed conversion of S0571. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0571, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 179 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Raman spectra | Ocean Optics IDRaman mini 2.0 | Raman | 400–2300 none | 179 | 1901 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Research Octane Number | target | numeric | 1 | n=179, missing=0, range 89.4–104.8, mean 97.76 ± 2.475 |
| Motor Octane Number | target | numeric | 1 | n=179, missing=157, range 85–90.3, mean 87.25 ± 2.098 |
| Ethanol Content (%) | target | numeric | % | n=179, missing=15, range 0–10, mean 4.106 ± 3.206 |
| Ethyl Tert-Butyl Ether (ETBE) | target | numeric | % v/v | n=179, missing=15, range 0–13.3, mean 3.834 ± 4.986 |
| Methyl Tert-Butyl Ether (MTBE) | target | numeric | % v/v | n=179, missing=15, range 0–13.6, mean 1.393 ± 2.883 |
| Density at 15°C | target | numeric | *Not specified.* | n=179, missing=15, range 724.6–756.6, mean 747.4 ± 5.28 |
| Water Content | target | numeric | *Not specified.* | n=179, missing=15, range 40–1700, mean 302.2 ± 230.3 |
| Oxygenates Content | target | numeric | % v/v | n=179, missing=15, range 0–13.5, mean 2.341 ± 3.83 |
| Oxygen Content | target | numeric | *Not specified.* | n=179, missing=15, range 0.13–3.7, mean 2.53 ± 0.5578 |
| Olefins Content | target | numeric | % v/v | n=179, missing=15, range 1.4–16.4, mean 9.802 ± 3.386 |
| Aromatics Content | target | numeric | % v/v | n=179, missing=15, range 18.8–35, mean 30.25 ± 3.532 |
| Benzene Content | target | numeric | % v/v | n=179, missing=15, range 0.11–0.99, mean 0.5627 ± 0.2569 |
| partition | metadata | text | *Not specified.* | *Not specified.* |
| source_row | metadata | numeric | *Not specified.* | *Not specified.* |
| first_observation_id | metadata | text | *Not specified.* | *Not specified.* |
| first_sample_id | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- HTW-KI-Werkstatt/FuelRamanSpectraHandheld · Datasets at Hugging Face — kind `url`, access `open`, license *Not specified.*: `https://huggingface.co/datasets/HTW-KI-Werkstatt/FuelRamanSpectraHandheld`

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
- **Processing hash:** `c227ef2c93e1ca07765c01b696aaf94ba11f7da4620ec57fe78a78837404e2b3` | **metadata hash:** `880f335b544a1e92cb297b04e3413d94061fe4f36399339a568fbc85b7367d7c`
