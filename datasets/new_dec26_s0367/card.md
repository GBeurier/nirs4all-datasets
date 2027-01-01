# Datasheet — Rincent et al. phenomic selection

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Agriculture and livestock
- **Description:** NIR · Agriculture and livestock. 6 spectral block(s) in the reviewed conversion of S0367. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0367, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 785 sample(s), 2016 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | NIRS_NormDer_Grain_DRY_Wheat.txt | NIRS XDS | NIR | 400–2498 nm | 223 | 1050 |
| X2 | NIRS_NormDer_Grain_IRR_Wheat.txt | NIRS XDS | NIR | 400–2498 nm | 223 | 1050 |
| X3 | NIRS_NormDer_Leaf_DRY_Wheat.txt | NIRS 6500 | NIR | 400–2498 nm | 223 | 1050 |
| X4 | NIRS_NormDer_Leaf_IRR_Wheat.txt | NIRS 6500 | NIR | 400–2498 nm | 223 | 1050 |
| X5 | NIRS_NormDer_Wood_Poplar_SAV.txt | Spectrum 400 | NIR | 4000–8000 cm-1 | 562 | 2001 |
| X6 | NIRS_NormDer_Wood_Poplar_ORL.txt | Spectrum 400 | NIR | 4000–8000 cm-1 | 562 | 2001 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| grain_yield_IRR | target | numeric | *Not specified.* | n=2016, missing=1124, range 55.91–110.5, mean 86.94 ± 10.49 |
| grain_yield_DRY | target | numeric | *Not specified.* | n=2016, missing=1124, range 37.91–97.11, mean 76.34 ± 8.935 |
| grain_yield_Cle13N+ | target | numeric | *Not specified.* | n=2016, missing=1372, range 60.68–105, mean 91.81 ± 6.942 |
| grain_yield_Cle13N- | target | numeric | *Not specified.* | n=2016, missing=1372, range 58.37–104.1, mean 88.8 ± 7.047 |
| grain_yield_Mon12N+ | target | numeric | *Not specified.* | n=2016, missing=1380, range 54.54–88.17, mean 73.97 ± 6.758 |
| grain_yield_Mon12N- | target | numeric | *Not specified.* | n=2016, missing=1380, range 46.65–82.82, mean 66.1 ± 6.348 |
| grain_yield_Mon13N+ | target | numeric | *Not specified.* | n=2016, missing=1372, range 52.86–96.45, mean 84.16 ± 6.654 |
| grain_yield_Mon13N- | target | numeric | *Not specified.* | n=2016, missing=1372, range 47.57–79.59, mean 67.67 ± 5.29 |
| heading_date_IRR | target | numeric | *Not specified.* | n=2016, missing=1128, range 126.5–150.9, mean 140.7 ± 5.593 |
| heading_date_DRY | target | numeric | *Not specified.* | n=2016, missing=1132, range 122.3–146.9, mean 134.2 ± 5.017 |
| heading_date_Cle13N+ | target | numeric | *Not specified.* | n=2016, missing=1372, range 140.7–163.3, mean 149.8 ± 5.424 |
| heading_date_Cle13N- | target | numeric | *Not specified.* | n=2016, missing=1372, range 141.1–160.8, mean 149.8 ± 5.144 |
| heading_date_Mon12N+ | target | numeric | *Not specified.* | n=2016, missing=1380, range 142–155.5, mean 147.4 ± 2.558 |
| heading_date_Mon12N- | target | numeric | *Not specified.* | n=2016, missing=1380, range 143–155.5, mean 147.8 ± 2.482 |
| heading_date_Mon13N+ | target | numeric | *Not specified.* | n=2016, missing=1372, range 147.6–165.8, mean 157.2 ± 3.271 |
| heading_date_Mon13N- | target | numeric | *Not specified.* | n=2016, missing=1372, range 148.7–166.4, mean 159 ± 3.367 |
| population | metadata | text | *Not specified.* | *Not specified.* |
| HT-ORL | target | numeric | *Not specified.* | n=2016, missing=892, range 84.21–455.2, mean 282.6 ± 55.75 |
| CIRC-ORL | target | numeric | *Not specified.* | n=2016, missing=894, range 3.718–10.49, mean 7.19 ± 1.091 |
| CIRC-SAV | target | numeric | *Not specified.* | n=2016, missing=892, range 7.716–17.03, mean 12.68 ± 1.558 |
| BF-ORL | target | numeric | 1 | n=2016, missing=892, range 2.313e-18–5, mean 3.042 ± 1.001 |
| BS-ORL | target | numeric | 1 | n=2016, missing=892, range -1.667e-09–2.917, mean 1.452 ± 0.5356 |
| BF-SAV | target | numeric | 1 | n=2016, missing=910, range -0.0473–5, mean 1.928 ± 1.108 |
| BS-SAV | target | numeric | 1 | n=2016, missing=908, range 0.1667–3.027, mean 1.847 ± 0.6739 |
| RUST-ORL | target | numeric | 1 | n=2016, missing=892, range 2.333–6.167, mean 4.433 ± 0.5909 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- Rincent et al. phenomic selection — kind `url`, access `open`, license *Not specified.*: `https://entrepot.recherche.data.gouv.fr/dataset.xhtml?persistentId=doi%3A10.15454%2FMB4G3T`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The source review covers a subset of the original material.
- **Curated views:** *Not specified.*. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** *Not specified.*
- **Access policy:** Consult the original provider for its terms. The local conversion is restricted.

### Related publications

- *No related publication.*

## Distribution

- **License:** LicenseRef-LocalOnly
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** No redistribution grant for the assembled material.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `*Not specified.*`
- **Processing hash:** `b9b8fa32c5d60659d40733b4ee754764e26c30b63ce5b2dcbd759f95e7fcdec7` | **metadata hash:** `92724011d7e690729a542bcf74cefa6bc50df00b9015fb60934c1af402ea7ffd`
