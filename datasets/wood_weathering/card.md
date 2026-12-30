# Datasheet — Xenon-weathered wood coatings

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Alkyd and acrylic ATR-FTIR series at two irradiances. Identical initial observations are represented once.
- **Keywords:** Polymers & manufactured materials, MIR
- **Contributor:** TERAMOTO, Yoshikuni

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 300 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | pc_60w | *Not specified.* | MIR | 400–4000 cm-1 | 100 | 3595 |
| X2 | pc_120w | *Not specified.* | MIR | 400–4000 cm-1 | 50 | 3595 |
| X3 | sfc_60w | *Not specified.* | MIR | 400–4000 cm-1 | 100 | 3597 |
| X4 | sfc_120w | *Not specified.* | MIR | 400–4000 cm-1 | 50 | 3597 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| wavenumber | metadata | categorical | *Not specified.* | n=300, missing=0, classes=60, top absorbance_10 (×20) |
| time | target | numeric | *Not specified.* | n=300, missing=0, range 0–1500, mean 500 ± 426.9 |
| coating | target | categorical | *Not specified.* | n=300, missing=0, classes=2, top PC (×150) |
| irradiance | target | numeric | W/m² | n=300, missing=20, range 60–120, mean 81.43 ± 28.8 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Alkyd and acrylic ATR-FTIR series at two irradiances. Identical initial observations are represented once.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Data and code for GAWNSPLS analysis of accelerated weathering spectra of wood coatings — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/22971354/files/PDST_GAWNSPLS_data_and_codes.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** No verified specimen mapping across all exposure times. Baseline rows are shared across irradiances.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 3 fields, Y: 1 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. TERAMOTO, Yoshikuni (2026). Data and code for GAWNSPLS analysis of accelerated weathering spectra of wood coatings. Version v1. https://doi.org/10.5281/zenodo.22971354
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
- **Content hash:** `1ef0789e43e856ef1349bac2da68acfc0ef99621bb68c22a7b2a2b22fd3cf239`
- **Processing hash:** `9149fcf68e44ed604485c4bd78aa13a2bb5a9740505476249d0ec299e763e42c` | **metadata hash:** `c9859bbcc2ee0ed9202358f8fc633e301498c5adadb2f3704a66b63990301723`
