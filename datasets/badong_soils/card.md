# Datasheet — Upper Badong topsoil

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** Catchment soil analyses paired with descending mid-infrared profiles.
- **Keywords:** Soil science, MIR
- **Contributor:** Wadoux, Alexandre M.J-C.; Stumpf, Felix; Scholten, Thomas

## Composition

- **Alignment:** sample level; 139 sample(s), 139 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | mir | Vertex 70 | MIR | 599.8–5398 cm-1 | 139 | 2489 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| ID_Lab | metadata | numeric | *Not specified.* | n=139, missing=0, range 1.176e+04–1.597e+04, mean 1.396e+04 ± 1935 |
| ID_Field | metadata | categorical | *Not specified.* | n=139, missing=0, classes=139, top 1 M (×1) |
| x | metadata | numeric | *Not specified.* | n=139, missing=0, range 4.362e+05–4.38e+05, mean 4.371e+05 ± 464.6 |
| y | metadata | numeric | *Not specified.* | n=139, missing=0, range 3.43e+06–3.434e+06, mean 3.432e+06 ± 796.3 |
| CaCO3 | target | numeric | % | n=139, missing=0, range 0–23.6, mean 1.496 ± 3.375 |
| Total_carbon | target | numeric | % | n=139, missing=0, range 0.7–7.4, mean 2.171 ± 1.282 |
| Ph | target | numeric | *Not specified.* | n=139, missing=0, range 0–8.3, mean 6.522 ± 1.238 |
| Organic_carbon | target | numeric | % | n=139, missing=0, range 0.7–7.4, mean 2.028 ± 1.213 |
| Coarse_sand | target | numeric | % | n=139, missing=0, range 0.15–21.79, mean 3.26 ± 4.875 |
| Medium_sand | target | numeric | % | n=139, missing=0, range 0.05–9.21, mean 2.423 ± 2.171 |
| Fine_sand | target | numeric | % | n=139, missing=0, range 0.16–11.11, mean 0.7119 ± 1.02 |
| Very_fine_sand | target | numeric | % | n=139, missing=0, range 0.19–20.14, mean 1.262 ± 1.915 |
| Total_sand | target | numeric | % | n=139, missing=0, range 0.68–43.88, mean 7.655 ± 8.651 |
| Coarse_silt | target | numeric | % | n=139, missing=0, range 5.9–26.55, mean 15.72 ± 3.904 |
| Medium_silt | target | numeric | % | n=139, missing=0, range 13.7–38.45, mean 28.06 ± 5.097 |
| Fine_silt | target | numeric | % | n=139, missing=0, range -3.06–32.96, mean 16.95 ± 3.428 |
| Total_silt | target | numeric | % | n=139, missing=0, range 35.2–76.28, mean 61.06 ± 8.506 |
| Total_clay | target | numeric | % | n=139, missing=0, range 16.79–51, mean 31.27 ± 7.861 |
| spectrum_row | metadata | numeric | *Not specified.* | n=139, missing=0, range 1–139, mean 70 ± 40.27 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Catchment soil analyses paired with descending mid-infrared profiles.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- A catchment-scale dataset of soil properties and their mid-infrared spectra — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14557348/files/MID_IR_spectra.txt?download=1`
- A catchment-scale dataset of soil properties and their mid-infrared spectra — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14557348/files/soil_data.txt?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** No campaign identifier per row. Preserve carbonate and total and organic carbon separately.
- **Curated views:** M: 5 fields, Y: 14 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Wadoux, Alexandre M.J-C.; Stumpf, Felix; Scholten, Thomas (2024). A catchment-scale dataset of soil properties and their mid-infrared spectra. Version v1. https://doi.org/10.5281/zenodo.14557348
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.catena.2017.01.033](https://doi.org/10.1016/j.catena.2017.01.033)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `7bf3491bab4a680220836e4a438ba1724d571e58a5cb186d89ed67aee7db2df6`
- **Processing hash:** `5bcc0bbf42c8bb139e0004a76f8b15faa37d7eae48c47722bedf04b13d132497` | **metadata hash:** `2ccd7f27f03853fcd8043a11aa7a7ac66612e00b79b64d18622dc91ce7d10f58`
