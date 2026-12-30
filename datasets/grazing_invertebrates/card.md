# Datasheet — Invertebrate groups under grazing

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Zoology
- **Description:** FTIR absorbance of invertebrate groups by grazing treatment, camera location, block and year.
- **Keywords:** Zoology, MIR
- **Contributor:** Pakeman, Robin J; Fielding, Debbie A; Stockan, Jenni A

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 123 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | ftir | *Not specified.* | MIR | 368.4–3996 none | 123 | 1882 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| SampleName | metadata | categorical | *Not specified.* | n=123, missing=0, classes=123, top C_High_12_2018_Coleoptera (×1) |
| Group | target | categorical | *Not specified.* | n=123, missing=0, classes=8, top Auchenorrhyncha (×31) |
| Block | metadata | categorical | *Not specified.* | n=123, missing=0, classes=2, top CD (×65) |
| Treatment | metadata | categorical | *Not specified.* | n=123, missing=0, classes=2, top code:None (×81) |
| Camera | metadata | numeric | *Not specified.* | n=123, missing=0, range 1–18, mean 12.91 ± 4.748 |
| Year | metadata | numeric | *Not specified.* | n=123, missing=0, range 2018–2019, mean 2018 ± 0.5007 |
| grazing | target | categorical | *Not specified.* | n=123, missing=0, classes=2, top no_livestock (×81) |
| location_year | metadata | categorical | *Not specified.* | n=123, missing=0, classes=39, top EF:no_livestock:14:2018 (×8) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** FTIR absorbance of invertebrate groups by grazing treatment, camera location, block and year.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Supporting datasets for Grazing management impacts the quality of invertebrate resources for an insectivorous bird — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/16362666/files/FTIR.csv?download=1`
- Supporting datasets for Grazing management impacts the quality of invertebrate resources for an insectivorous bird — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/16362666/files/InverebrateAbundance.csv?download=1`
- Supporting datasets for Grazing management impacts the quality of invertebrate resources for an insectivorous bird — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/16362666/files/InvertebrateMass.csv?download=1`
- Supporting datasets for Grazing management impacts the quality of invertebrate resources for an insectivorous bird — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/16362666/files/NIRSoutput.csv?download=1`
- Supporting datasets for Grazing management impacts the quality of invertebrate resources for an insectivorous bird — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/16362666/files/PlantSpeciesTraits.csv?download=1`
- Supporting datasets for Grazing management impacts the quality of invertebrate resources for an insectivorous bird — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/16362666/files/VegetationCover.csv?download=1`
- Supporting datasets for Grazing management impacts the quality of invertebrate resources for an insectivorous bird — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/16362666/files/VegetationHeight.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The word None denotes the no-livestock treatment. Group spectra do not identify individual animals.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 7 fields, Y: 1 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Pakeman, Robin J; Fielding, Debbie A; Stockan, Jenni A (2025). Supporting datasets for Grazing management impacts the quality of invertebrate resources for an insectivorous bird. Version v1. https://doi.org/10.5281/zenodo.16362666 © Copyright (c). The Authors.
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
- **Content hash:** `c9a8767287b48b73cfd9968a9ea8c437976e78692b4b4133f9aa5d16a39d514f`
- **Processing hash:** `77a6b7a34e773cd7c4a5f5839822a67018436ca3f4a6b5828cf5ffa89177d664` | **metadata hash:** `27b8dd6e709a02b4ee102642465fe028248fa8637b893b48110cc37349cb69a5`
