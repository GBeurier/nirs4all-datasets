# Datasheet — Dyed cotton after water immersion

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Pharmaceutical & forensic
- **Description:** Cotton Raman scans with source week, medium and dye labels. Shared unexposed controls are represented once.
- **Keywords:** Pharmaceutical & forensic, Raman
- **Contributor:** Claire Sasaki; Shannon Bober; Aidan P. Holman; Dmitry Kurouski

## Composition

- **Alignment:** sample level; 7 sample(s), 688 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 2–175 (mean 86).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | blue_lake | Resolve | Raman | 350–2000 cm-1 | 141 | 1651 |
| X2 | blue_ocean | Resolve | Raman | 350–2000 cm-1 | 174 | 1651 |
| X3 | mag_lake | Resolve | Raman | 350–2000 cm-1 | 198 | 1651 |
| X4 | mag_ocean | Resolve | Raman | 350–2000 cm-1 | 175 | 1651 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| dye | target | categorical | *Not specified.* | n=688, missing=4, classes=2, top magenta (×371) |
| medium | target | categorical | *Not specified.* | n=688, missing=0, classes=3, top ocean (×349) |
| week | target | numeric | week | n=688, missing=0, range 0–14, mean 7.808 ± 4.359 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Cotton Raman scans with source week, medium and dye labels. Shared unexposed controls are represented once.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset for: Identification of dyes on fabric exposed to lake and ocean water using near-infrared excitation Raman spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18881278/files/BlueLakeFabric_Raw.csv?download=1`
- Dataset for: Identification of dyes on fabric exposed to lake and ocean water using near-infrared excitation Raman spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18881278/files/BlueOceanFabric_Raw.csv?download=1`
- Dataset for: Identification of dyes on fabric exposed to lake and ocean water using near-infrared excitation Raman spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18881278/files/MagentaLakeFabric_Raw.csv?download=1`
- Dataset for: Identification of dyes on fabric exposed to lake and ocean water using near-infrared excitation Raman spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18881278/files/MagentaOceanFabric_Raw.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Two control identifiers recur under both dyes with nearly identical spectra. The four ambiguous dye labels are masked.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 2 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Claire Sasaki; Shannon Bober; Aidan P. Holman; Dmitry Kurouski (2026). Dataset for: Identification of dyes on fabric exposed to lake and ocean water using near-infrared excitation Raman spectroscopy. Version v1. https://doi.org/10.5281/zenodo.18881278
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1039/D5AY01973G](https://doi.org/10.1039/D5AY01973G)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `9acb506ecbb64d61c6d23ee6ff5e4b9e5c0111c0d3a45cd6a76302191918f352`
- **Processing hash:** `2bcc976b742ed8d9d1393b607d62a180d0e6779c7538f2005a63060c26f137fb` | **metadata hash:** `d5b0cc587976e69e5a0acfc3455b3e4aa43d67d12be51840be4d1aa75ad6fd8d`
