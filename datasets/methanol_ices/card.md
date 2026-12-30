# Datasheet — Methanol isotope ice transmission

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Methanol isotope ice transmission. Measured source exports on separate native grids.
- **Keywords:** Chemistry, MIR
- **Contributor:** Vyjidak, Adam

## Composition

- **Alignment:** sample level; 51 sample(s), 102 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 2–2 (mean 2).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | ratio | Vertex 70v | MIR | 29.9–5999 cm-1 | 102 | 12381 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| temperature_k | target | numeric | K | n=102, missing=5, range 10–120, mean 62.16 ± 55.21 |
| series | metadata | categorical | *Not specified.* | n=102, missing=0, classes=5, top CO-Methanol-dMethanol_ternary (×30) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Methanol isotope ice transmission. Measured source exports on separate native grids.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Raw FTIR transmission spectra of methanol isotopologues in pure and mixed ice analogues — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18646890/files/FTIR_Methanol_Isotopologue_Ices.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Retain acquisition groups and the original signal convention. Experimental settings are not independent reference assays.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Vyjidak, Adam (2026). Raw FTIR transmission spectra of methanol isotopologues in pure and mixed ice analogues. Version v2. https://doi.org/10.5281/zenodo.18646890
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
- **Content hash:** `188a80d5577af5897581df879e1cd3a8462a13261c3a5fcb4dc4cc497a8213a7`
- **Processing hash:** `587c7ec25b101e71ca7c520a3141e97f72219267930735045ae2f1152ddfbdad` | **metadata hash:** `6bc13d3e0c5481a34b73b5afc45a601101e630f9fb9ef74a9140aaddf012715f`
