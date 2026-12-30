# Datasheet — Silicate grain size Raman spectra

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Geology & planetary materials
- **Description:** Raman spectra linked by pkey to six mineral specimens and ten sieve fractions.
- **Keywords:** Geology & planetary materials, Raman
- **Contributor:** Breitenfeld, L. B.; Dyar, M. D.; Sklute, E. C.; Legett, C.

## Composition

- **Alignment:** sample level; 6 sample(s), 60 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 10–10 (mean 10).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | grains | *Not specified.* | Raman | 300–3200 cm-1 | 60 | 1451 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| mineral | target | categorical | *Not specified.* | n=60, missing=0, classes=6, top augite (×10) |
| size_fraction | target | categorical | *Not specified.* | n=60, missing=0, classes=10, top 63-106 (×6) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Raman spectra linked by pkey to six mineral specimens and ten sieve fractions.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Breitenfeld et al. (2024) Dataset: Effect of Particle Size on Raman Signal Strength of Silicate Minerals — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/11246682/files/metadata_raman_grainsize.csv?download=1`
- Breitenfeld et al. (2024) Dataset: Effect of Particle Size on Raman Signal Strength of Silicate Minerals — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/11246682/files/spectra_raman_grainsize.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Extra diopside values without a spectral coordinate are excluded. Group all size fractions by mineral specimen.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 1 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Breitenfeld, L. B.; Dyar, M. D.; Sklute, E. C.; Legett, C. (2024). Breitenfeld et al. (2024) Dataset: Effect of Particle Size on Raman Signal Strength of Silicate Minerals. Version v1. https://doi.org/10.5281/zenodo.11246682
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *No related publication.*

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `9cb6d77efbc0999d34df78b191ddc654c5af3603cb7ab99c8c5aea00a8d7a6d4`
- **Processing hash:** `7cc1fc6044f7a4e94b36420551654f551d5245fff37febb514797b8037841fe3` | **metadata hash:** `561acb8c1ad00bc9186f9ccfe681c46520d2af31df187664aa8fb6a40ea0a004`
