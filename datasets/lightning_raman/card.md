# Datasheet — Raman spectra of lightning-induced mineral glass

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Geology & planetary materials
- **Description:** Raw Raman intensities from five mineral precursors at two peak discharge currents. Repeated collection points share a particle identifier.
- **Keywords:** Geology & planetary materials, Raman
- **Contributor:** Taylor Woods; Kim Genareau; Chanyeop Park

## Composition

- **Alignment:** sample level; 43 sample(s), 84 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–4 (mean 1.909).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | grid_1 | LabRAM HR800 | Raman | 100.1–1500 cm-1 | 21 | 2960 |
| X2 | grid_2 | LabRAM HR800 | Raman | 100.2–1500 cm-1 | 8 | 2966 |
| X3 | grid_3 | LabRAM HR800 | Raman | 100.2–1500 cm-1 | 13 | 2966 |
| X4 | grid_4 | LabRAM HR800 | Raman | 100–1500 cm-1 | 38 | 2951 |
| X5 | grid_5 | LabRAM HR800 | Raman | 100.2–1496 cm-1 | 4 | 2966 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| mineral | target | categorical | *Not specified.* | n=84, missing=0, classes=5, top Hornblende (×27) |
| current_ka | target | numeric | kA | n=84, missing=0, range 25–40, mean 31.61 ± 7.491 |
| particle | metadata | categorical | *Not specified.* | n=84, missing=0, classes=5, top 1 (×21) |
| spot | metadata | categorical | *Not specified.* | n=84, missing=0, classes=5, top 1 (×28) |
| mineral_code | metadata | categorical | *Not specified.* | n=84, missing=0, classes=5, top Hbl (×27) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Raw Raman intensities from five mineral precursors at two peak discharge currents. Repeated collection points share a particle identifier.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- A Raman Spectroscopic Study of Lightning-Induced Glass Produced from Five Mineral Phases Dataset — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8048524/files/Woods%20et%20al_Raman%20Dataset.xlsx?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The recorded axes vary with mineral and current. Particles may share a preparation batch. The workbook contains fewer particle keys than the nominal design.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 4 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Taylor Woods; Kim Genareau; Chanyeop Park (2023). A Raman Spectroscopic Study of Lightning-Induced Glass Produced from Five Mineral Phases Dataset. Version v1. https://doi.org/10.5281/zenodo.8048524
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
- **Content hash:** `42870ef9a159ee90a8c9eaea4a3a9530d1c8a4ebc5ce610691552cd0294e9b53`
- **Processing hash:** `1e8fee0507d27251e7c20436846988aa9e8fa52875974f9babf1e7b8f5f71c44` | **metadata hash:** `835b59e7a80cde2379905fbd8a813b0e7a8c751028f2eee17b02be9ae8165966`
