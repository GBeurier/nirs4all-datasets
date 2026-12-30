# Datasheet — Wheat canopy reflectance in central Spain

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Agriculture
- **Description:** Canopy reflectance at five growth stages with field design, auxiliary sensors, flowering biomass and harvest assays.
- **Keywords:** Agriculture, VSWIR
- **Contributor:** Miguel Quemada; María Dolores Raya-Sereno; Jose Luis Pancorbo; Jose Luis Gabriel; María Alonso-Ayuso

## Composition

- **Alignment:** sample level; 192 sample(s), 855 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 4–5 (mean 4.453).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | canopy | HR-512i | VSWIR | 339–1074 nm | 855 | 736 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| year | metadata | numeric | *Not specified.* | n=855, missing=0, range 2020–2021, mean 2021 ± 0.4977 |
| replication | metadata | numeric | *Not specified.* | n=855, missing=0, range 1–4, mean 2.516 ± 1.114 |
| precedent | metadata | categorical | *Not specified.* | n=855, missing=0, classes=2, top Barley (×429) |
| plot | metadata | numeric | *Not specified.* | n=855, missing=0, range 7–192, mean 97.49 ± 54.51 |
| water | metadata | categorical | *Not specified.* | n=855, missing=0, classes=2, top W1 (×432) |
| genotype | metadata | categorical | *Not specified.* | n=855, missing=0, classes=2, top G1 (×429) |
| nitrogen | metadata | categorical | *Not specified.* | n=855, missing=0, classes=3, top N0 (×285) |
| grain_yield | target | numeric | kg/ha | n=855, missing=0, range 306.5–7971, mean 3455 ± 1375 |
| grain_C | target | numeric | % | n=855, missing=0, range 39.12–46.43, mean 44.24 ± 1.321 |
| grain_N | target | numeric | % | n=855, missing=0, range 1.098–2.429, mean 1.829 ± 0.2944 |
| grain_CN | metadata | numeric | *Not specified.* | n=855, missing=0, range 17.43–41.13, mean 24.88 ± 4.484 |
| N_output | metadata | numeric | *Not specified.* | n=855, missing=0, range 4.662–129.1, mean 63.93 ± 27.42 |
| stem_leaf_biomass | target | numeric | kg/ha | n=855, missing=128, range 2715–3.193e+04, mean 1.461e+04 ± 7439 |
| stem_leaf_C | target | numeric | % | n=855, missing=128, range 39.52–44.8, mean 42.07 ± 0.8321 |
| stem_leaf_N | target | numeric | % | n=855, missing=128, range 0.4728–2.665, mean 0.9478 ± 0.3322 |
| stem_leaf_CN | metadata | numeric | *Not specified.* | n=855, missing=128, range 16.07–89.57, mean 48.84 ± 14.28 |
| stem_leaf_N_uptake | metadata | numeric | *Not specified.* | n=855, missing=128, range 15.65–569.6, mean 144 ± 101.1 |
| spike_biomass | target | numeric | kg/ha | n=855, missing=132, range 671.2–6400, mean 2917 ± 1269 |
| spike_C | target | numeric | % | n=855, missing=132, range 40.28–43.97, mean 42.33 ± 0.84 |
| spike_N | target | numeric | % | n=855, missing=132, range 1.374–2.37, mean 1.744 ± 0.213 |
| spike_CN | metadata | numeric | *Not specified.* | n=855, missing=132, range 18.17–29.73, mean 24.6 ± 2.66 |
| spike_N_uptake | metadata | numeric | *Not specified.* | n=855, missing=132, range 10.18–121.1, mean 52.22 ± 25.91 |
| total_biomass | metadata | numeric | *Not specified.* | n=855, missing=128, range 3387–3.799e+04, mean 1.752e+04 ± 8634 |
| total_C | metadata | numeric | *Not specified.* | n=855, missing=128, range 39.89–44.4, mean 42.11 ± 0.7071 |
| total_N | metadata | numeric | *Not specified.* | n=855, missing=128, range 0.6531–2.541, mean 1.084 ± 0.2908 |
| total_CN | metadata | numeric | *Not specified.* | n=855, missing=128, range 16.83–64.85, mean 41.13 ± 9.135 |
| total_N_uptake | metadata | numeric | *Not specified.* | n=855, missing=128, range 25.83–657.3, mean 196.1 ± 123.2 |
| Chl | metadata | numeric | *Not specified.* | n=855, missing=384, range 16.12–57.53, mean 39.7 ± 7.078 |
| Flav | metadata | numeric | *Not specified.* | n=855, missing=384, range 1.181–2.002, mean 1.613 ± 0.1313 |
| Anth | metadata | numeric | *Not specified.* | n=855, missing=384, range 0.09017–0.262, mean 0.1484 ± 0.02937 |
| NBI | metadata | numeric | *Not specified.* | n=855, missing=384, range 8.992–38.33, mean 25.09 ± 5.572 |
| ndvi | metadata | numeric | *Not specified.* | n=855, missing=384, range 0.2067–0.8283, mean 0.5935 ± 0.1335 |
| stage | metadata | categorical | *Not specified.* | n=855, missing=0, classes=5, top GS65 (×192) |
| canopy_temperature | metadata | numeric | *Not specified.* | n=855, missing=279, range 12.75–52.59, mean 29.21 ± 8.332 |
| dry_temperature | metadata | numeric | *Not specified.* | n=855, missing=279, range 19.66–47.7, mean 38.79 ± 9.659 |
| wet_temperature | metadata | numeric | *Not specified.* | n=855, missing=375, range 28.16–33.78, mean 31.45 ± 2.359 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Canopy reflectance at five growth stages with field design, auxiliary sensors, flowering biomass and harvest assays.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Ground-level, hyperspectral and thermal remote data from wheat genotypes grow under various combinations of water and nitrogen availability — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3xrwsp5893/files/01c2245c-5431-49b0-b23b-d358141651c8/file_downloaded`
- Ground-level, hyperspectral and thermal remote data from wheat genotypes grow under various combinations of water and nitrogen availability — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3xrwsp5893/files/312eb452-8944-49c5-9982-c4a7579088f5/file_downloaded`
- Ground-level, hyperspectral and thermal remote data from wheat genotypes grow under various combinations of water and nitrogen availability — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3xrwsp5893/files/4471355c-81ed-4b07-993a-1c08f4fb51a7/file_downloaded`
- Ground-level, hyperspectral and thermal remote data from wheat genotypes grow under various combinations of water and nitrogen availability — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3xrwsp5893/files/59788226-1a34-4e30-ab8f-d3bba98f572c/file_downloaded`
- Ground-level, hyperspectral and thermal remote data from wheat genotypes grow under various combinations of water and nitrogen availability — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3xrwsp5893/files/7061d60e-5629-45c2-9a4a-dbd5226567a5/file_downloaded`
- Ground-level, hyperspectral and thermal remote data from wheat genotypes grow under various combinations of water and nitrogen availability — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3xrwsp5893/files/841436cc-435d-4b8b-9d73-2c55171f80f7/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Repeated plots within season. Ancillary stages and harvest references are plot-level. Nine empty GS32 spectra excluded.
- **Curated views:** M: 27 fields, Y: 9 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Miguel Quemada; María Dolores Raya-Sereno; Jose Luis Pancorbo; Jose Luis Gabriel; María Alonso-Ayuso (2024). Ground-level, hyperspectral and thermal remote data from wheat genotypes grow under various combinations of water and nitrogen availability. Version 4. https://doi.org/10.17632/3xrwsp5893.4
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.eja.2024.127102](https://doi.org/10.1016/j.eja.2024.127102)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `0b0e30809d26c7d668df8b08e77e7aa0e0db67d3bc08a0c1cab400a6a9e2944b`
- **Processing hash:** `e45771db5c912a3283152c54b831d9f2252366c676b1ae36643a95f6e81f7d03` | **metadata hash:** `033b64147d6072790d8b3e90a46ca5adc4d5801751206f583790924bba1f5d1b`
