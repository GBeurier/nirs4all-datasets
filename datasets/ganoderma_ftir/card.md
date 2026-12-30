# Datasheet — Ganoderma composite FTIR

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Wood-mycelium variants with lignin addition and glycerol treatment.
- **Keywords:** Polymers & manufactured materials, MIR
- **Contributor:** Hýsek, Štěpán; Petržela, Benjamín; Janesch, Jan; Jozífek, Miroslav; Němec, Miroslav

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 16 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | grid_1 | *Not specified.* | MIR | 600–4000 cm-1 | 16 | 3401 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| member | metadata | categorical | *Not specified.* | n=16, missing=0, classes=16, top Data/FTIR/1 no1.csv (×1) |
| variant | metadata | categorical | *Not specified.* | n=16, missing=0, classes=8, top 1 (×2) |
| replicate | metadata | categorical | *Not specified.* | n=16, missing=0, classes=2, top 1 (×8) |
| fungus | target | categorical | *Not specified.* | n=16, missing=0, classes=2, top G. lingzhi (×8) |
| lignin_pct | target | numeric | % | n=16, missing=0, range 0–0.5, mean 0.25 ± 0.2582 |
| post_treatment | target | categorical | *Not specified.* | n=16, missing=0, classes=2, top none (×8) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Wood-mycelium variants with lignin addition and glycerol treatment.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- DSC, TGA and FTIR data supporting the manuscript: Fungal Skin as a Functional Surface Layer in Wood-Mycelium Hybrid Composites: Effects of Lignin Supplementation and Glycerol Post-Treatment on Mechanical, Physical, and Chemical Properties of Ganoderma lingzhi and Ganoderma sessile — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/21275038/files/Data.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The two curves per variant have no documented independent specimen identifiers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 5 fields, Y: 1 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Hýsek, Štěpán; Petržela, Benjamín; Janesch, Jan; Jozífek, Miroslav; Němec, Miroslav (2026). DSC, TGA and FTIR data supporting the manuscript: Fungal Skin as a Functional Surface Layer in Wood-Mycelium Hybrid Composites: Effects of Lignin Supplementation and Glycerol Post-Treatment on Mechanical, Physical, and Chemical Properties of Ganoderma lingzhi and Ganoderma sessile. Version v1. https://doi.org/10.5281/zenodo.21275038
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
- **Content hash:** `924348a6902e12ab60383cd3409e7027658ad000425d9c0859946792bf1920a6`
- **Processing hash:** `8fbf3b791b2dc98aaa262c8ee7c05300a06d3ddb33aa521a49e9ff0edf1e6f56` | **metadata hash:** `67eba6bda98d7a9d6c38ca63b2a13e64e669ea0eb854b1d35f265b26f23464b5`
