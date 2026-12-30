# Datasheet — Multi-angle coal and host rock reflectance

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Geology & planetary materials
- **Description:** Near-infrared reflectance from 24 materials at multiple illumination angles, detector geometries and grain sizes. Sample documentation links the spectra to coal analyses and XRF percentages.
- **Keywords:** Geology & planetary materials, NIR
- **Contributor:** Yuanbo Lv; Shibo Wang; En Yang; Shirong Ge

## Composition

- **Alignment:** sample level; 24 sample(s), 10496 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 342–682 (mean 437.3).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | reflectance | AvaSpec-NIR512-2.5-HSC-EVO | NIR | 1000–2499 nm | 10496 | 1500 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| light_deg | metadata | numeric | *Not specified.* | n=10496, missing=0, range 10–80, mean 44.93 ± 10.33 |
| light_dm | metadata | numeric | *Not specified.* | n=10496, missing=0, range 5–5, mean 5 ± 0 |
| detector_deg | metadata | numeric | *Not specified.* | n=10496, missing=0, range 0–85, mean 37.35 ± 25.22 |
| detector_dm | metadata | numeric | *Not specified.* | n=10496, missing=0, range 5–5, mean 5 ± 0 |
| azimuth_deg | metadata | numeric | *Not specified.* | n=10496, missing=0, range 0–40, mean 16.18 ± 15.08 |
| granularity | metadata | categorical | *Not specified.* | n=10496, missing=0, classes=11, top 0.1mm (×968) |
| material_type | metadata | categorical | *Not specified.* | n=10496, missing=0, classes=24, top Siltstone 1 (×682) |
| base_type | target | categorical | *Not specified.* | n=10496, missing=0, classes=8, top Bituminous coal (×3344) |
| producer | metadata | categorical | *Not specified.* | n=10496, missing=0, classes=11, top Malan Coal Mine in China's Shanxi Province (×2443) |
| spectrograph | metadata | categorical | *Not specified.* | n=10496, missing=0, classes=1, top Avantes AvaSpec-NIR512-2.5-HSC-EVO (×10496) |
| Fcad | target | numeric | % | n=10496, missing=5480, range 30.56–89.86, mean 63.35 ± 17.45 |
| Vad | target | numeric | % | n=10496, missing=5480, range 2.74–41.02, mean 23.8 ± 12.65 |
| Aad | target | numeric | % | n=10496, missing=5480, range 6.05–26.81, mean 11.12 ± 6.546 |
| Mad | target | numeric | % | n=10496, missing=5480, range 1.02–3.54, mean 1.725 ± 0.7134 |
| SiO2 | target | numeric | % | n=10496, missing=1419, range 2.05–82.06, mean 30.73 ± 28.94 |
| Al2O3 | target | numeric | % | n=10496, missing=1419, range 0.84–30.21, mean 8.25 ± 10.06 |
| Fe2O3 | target | numeric | % | n=10496, missing=1419, range 0.44–4.5, mean 1.966 ± 1.356 |
| K2O | target | numeric | % | n=10496, missing=6435, range 0.64–13.26, mean 3.273 ± 4.128 |
| MgO | target | numeric | % | n=10496, missing=6435, range 0.22–2.48, mean 1.201 ± 0.6252 |
| Na2O | target | numeric | % | n=10496, missing=6875, range 0.08–1.63, mean 0.872 ± 0.6333 |
| CaO | target | numeric | % | n=10496, missing=6435, range 0.3–7.82, mean 3.154 ± 2.337 |
| Substrate | target | numeric | % | n=10496, missing=6435, range 4.87–24.8, mean 10.52 ± 5.718 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Near-infrared reflectance from 24 materials at multiple illumination angles, detector geometries and grain sizes. Sample documentation links the spectra to coal analyses and XRF percentages.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- A near infrared spectroscopy dataset of coal and coal-measure rock under diverse conditions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/11075661/files/Spectroscopy%20dataset.tgz?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Chemistry is shared across all readings of a material. Three conflicting XRF profiles and an unconfirmed sodium oxide zero are withheld. Geometry coverage varies by material. Keep each sample together.
- **Curated views:** M: 6 fields, Y: 13 fields, passport: 4 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Yuanbo Lv; Shibo Wang; En Yang; Shirong Ge (2024). A near infrared spectroscopy dataset of coal and coal-measure rock under diverse conditions. Version v3. https://doi.org/10.5281/zenodo.11075661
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
- **Content hash:** `a7543241b0ef404270cd7c93f708b988d7ac21bd539d703cfcc1553a9a854d7e`
- **Processing hash:** `efbbcc04ef8e0e0651b35f976001fdaaef2e80b27a09bc159dd5e7dd96f5fcd6` | **metadata hash:** `e212e42a8d83c39e0ec206530bd39a1243618c416aeb5a87018b80505f3d72aa`
