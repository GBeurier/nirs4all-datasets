# Datasheet — Acetylated pine decay

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Scots pine exposed to brown rot with ATR-FTIR measurements, masses and assayed acetyl content.
- **Keywords:** Polymers & manufactured materials, MIR
- **Contributor:** Belt, Tiina; Awais, Muhammad

## Composition

- **Alignment:** sample level; 90 sample(s), 538 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 2–3 (mean 2.989).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | processed | IRPrestige-21 | MIR | 800.5–1800 cm-1 | 269 | 519 |
| X2 | raw | IRPrestige-21 | MIR | 399.3–4000 cm-1 | 269 | 1868 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| preparation | target | categorical | *Not specified.* | n=538, missing=0, classes=3, top 18% WPG (×180) |
| fungus | target | categorical | *Not specified.* | n=538, missing=0, classes=2, top C. puteana (×270) |
| tube | metadata | numeric | *Not specified.* | n=538, missing=0, range 1–7, mean 3.316 ± 1.951 |
| position | metadata | numeric | *Not specified.* | n=538, missing=0, range 1–6, mean 4.327 ± 1.499 |
| initial_mass | target | numeric | g | n=538, missing=0, range 0.3443–0.4542, mean 0.3993 ± 0.02922 |
| modified_mass | target | numeric | g | n=538, missing=178, range 0.39–0.5358, mean 0.4525 ± 0.03315 |
| wet_mass | target | numeric | g | n=538, missing=0, range 0.2678–0.5963, mean 0.4724 ± 0.07415 |
| decayed_mass | target | numeric | g | n=538, missing=0, range 0.16–0.5033, mean 0.3522 ± 0.08447 |
| acetyl | target | numeric | % | n=538, missing=0, range 0.03807–22.74, mean 10.92 ± 7.848 |
| occurrence | metadata | numeric | *Not specified.* | n=538, missing=0, range 1–3, mean 1.996 ± 0.8165 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Scots pine exposed to brown rot with ATR-FTIR measurements, masses and assayed acetyl content.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Progressive degradation of acetylated wood by the brown rot fungi Coniophora puteana and Rhodonia placenta — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/12570844/files/Mass%20data%20and%20acetyl%20content.csv?download=1`
- Progressive degradation of acetylated wood by the brown rot fungi Coniophora puteana and Rhodonia placenta — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/12570844/files/Preprocessed%20FTIR%20spectra_18%25.csv?download=1`
- Progressive degradation of acetylated wood by the brown rot fungi Coniophora puteana and Rhodonia placenta — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/12570844/files/Preprocessed%20FTIR%20spectra_9%25.csv?download=1`
- Progressive degradation of acetylated wood by the brown rot fungi Coniophora puteana and Rhodonia placenta — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/12570844/files/Preprocessed%20FTIR%20spectra_reference.csv?download=1`
- Progressive degradation of acetylated wood by the brown rot fungi Coniophora puteana and Rhodonia placenta — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/12570844/files/Unprocessed%20FTIR%20spectra_18%25.csv?download=1`
- Progressive degradation of acetylated wood by the brown rot fungi Coniophora puteana and Rhodonia placenta — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/12570844/files/Unprocessed%20FTIR%20spectra_9%25.csv?download=1`
- Progressive degradation of acetylated wood by the brown rot fungi Coniophora puteana and Rhodonia placenta — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/12570844/files/Unprocessed%20FTIR%20spectra_reference.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Views share specimens. One reference specimen has two readings, not three. Missing modified masses of controls remain missing.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 5 fields, Y: 5 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Belt, Tiina; Awais, Muhammad (2024). Progressive degradation of acetylated wood by the brown rot fungi Coniophora puteana and Rhodonia placenta. Version v1. https://doi.org/10.5281/zenodo.12570844
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1007/s00226-024-01620-8](https://doi.org/10.1007/s00226-024-01620-8)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `8daa1a7b1646633d18a19263f15a89b56fbd8f10ccd925423fb9305a48570494`
- **Processing hash:** `9626200f510e35d19e62848b3db60630e6caffd2279084812092572c13ddad11` | **metadata hash:** `c722acf13e62d8ba371fa906f58249cb0e5abee6204ab8ab9ec171917fcb9537`
