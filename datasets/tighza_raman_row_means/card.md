# Datasheet — Raw Raman Spectra of a Heterogeneous Mineral Sample for High-Throughput Noise2Noise Denoising

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Geology and minerals
- **Description:** Raman · Geology and minerals. 1 spectral block(s) in the reviewed conversion of S0628. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0628, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 1 sample(s), 1000 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1000–1000 (mean 1000).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | raman_row_means | *Not specified.* | Raman | 59.88–1792 cm-1 | 1000 | 800 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| source_row_zero_based | metadata | numeric | *Not specified.* | n=1000, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| averaged_pixels | metadata | numeric | *Not specified.* | n=1000, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| integration_ms | target | numeric | ms | n=1000, missing=0, range 5–100, mean 38 ± 34.74 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Raw Raman Spectra of a Heterogeneous Mineral Sample for High-Throughput Noise2Noise Denoising — kind `url`, access `open`, license *Not specified.*: `https://zenodo.org/records/18244161`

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
- **Processing hash:** `7284adb5604af01488ab5d1afcd09534271359622c23d565ef380cf43d1ae6b6` | **metadata hash:** `bf571ad6d834d561305e5b36fce8b1c59db99cbd5579e5281fc628fc042c96e0`
