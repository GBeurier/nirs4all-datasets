# Datasheet — Glucose and albumin in human urine

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Medicine and biology
- **Description:** MIR · Medicine and biology. 1 spectral block(s) in the reviewed conversion of S0138. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0138, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 10 sample(s), 430 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 38–76 (mean 43).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | urine | *Not specified.* | MIR | 800–4000 cm-1 | 430 | 1601 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| bsa_ppm | target | numeric | ppm | n=430, missing=235, range —, mean *Not specified.* ± *Not specified.* |
| glucose_ppm | target | numeric | ppm | n=430, missing=235, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Glucose and albumin in human urine — kind `url`, access `open`, license *Not specified.*: `https://zenodo.org/records/11607955`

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
- **Processing hash:** `cca9093fe29b43bfec637e35b400d2097a6901f0da6ffcdbba869b0eedefc78d` | **metadata hash:** `2758b307d4c0dc66426216d18f32f95a37899aebc30f3f22d50cd1725602d513`
