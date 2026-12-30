# Datasheet — Amazonian wood waste charcoal

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Fuels
- **Description:** Near-infrared scans of charcoal from 12 wood origins linked to quality measurements on short logs.
- **Keywords:** Fuels, NIR
- **Contributor:** Michael Douglas Roque Lima; Fernanda Ramalho; Edgar Silveira; Lina Bufalino; Jonas Massuque; Thiago Protásio; Paulo Fernando Trugilho; Paulo Hein

## Composition

- **Alignment:** sample level; 69 sample(s), 690 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 10–10 (mean 10).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | charcoal | MPA | NIR | 3599–1.249e+04 cm-1 | 690 | 2307 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| species | target | categorical | *Not specified.* | n=690, missing=0, classes=12, top Caryocar sp. 1 (×60) |
| short_log | metadata | numeric | *Not specified.* | n=690, missing=0, range 1–6, mean 3.391 ± 1.663 |
| piece | metadata | numeric | *Not specified.* | n=690, missing=0, range 1–10, mean 5.5 ± 2.874 |
| moisture | target | numeric | % | n=690, missing=0, range 3.153–64.53, mean 5.745 ± 7.191 |
| volatiles | target | numeric | % | n=690, missing=0, range 19.08–41.18, mean 26.66 ± 4.727 |
| ash | target | numeric | % | n=690, missing=0, range 0.2497–4.476, mean 2.057 ± 1.174 |
| fixed_carbon | metadata | numeric | *Not specified.* | n=690, missing=0, range 57.68–79.92, mean 71.28 ± 4.528 |
| apparent_density | target | numeric | g/cm3 | n=690, missing=0, range 0.217–0.7523, mean 0.5258 ± 0.1684 |
| wood_density | target | numeric | g/cm3 | n=690, missing=80, range 0.3355–0.938, mean 0.6829 ± 0.1893 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Near-infrared scans of charcoal from 12 wood origins linked to quality measurements on short logs.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Spectral Modeling to Identify and Classify Charcoal Produced from Amazonian Wood Wastes — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/x6w46276z7/files/956e2c30-d6a6-4ff2-98fe-13a4c01fdc32/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Each log has ten charcoal observations. Wood density is unavailable for eight logs under strict taxon matching. Fixed carbon is derived.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 3 fields, Y: 6 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Michael Douglas Roque Lima; Fernanda Ramalho; Edgar Silveira; Lina Bufalino; Jonas Massuque; Thiago Protásio; Paulo Fernando Trugilho; Paulo Hein (2025). Spectral Modeling to Identify and Classify Charcoal Produced from Amazonian Wood Wastes. Version 2. https://doi.org/10.17632/x6w46276z7.2
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *No related publication.*

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `cd3c4db8af5b68447154a902c0fd61c7d0b3ce0dd13b565b9d795c56ff1afb20`
- **Processing hash:** `1e52208d03175e0bb110d973a5cc5cd456a6847866f5f3bfb68ad552e373af16` | **metadata hash:** `93ac2750c16ccef8ce3af951840875103bb5ebaa423c213a6cd8020ba3d1b5f9`
