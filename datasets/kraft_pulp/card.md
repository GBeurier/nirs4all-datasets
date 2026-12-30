# Datasheet — Bleached kraft pulps and extractives

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** NIR and Raman measurements with original, derivative, normalized, combined and outlier-filtered views.
- **Keywords:** Polymers & manufactured materials, NIR
- **Contributor:** Chrzastowska, Julia; Sokalski, Tomasz; Korotkova, Ekaterina; Bobacka, Johan; Xu, Chunlin

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 3115 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | nir_raw | Lambda 1050+ | NIR | 750–2200 nm | 432 | 146 |
| X10 | raman_filtered | inVia Qontor | Raman | 150.6–3202 cm-1 | 191 | 3170 |
| X2 | nir_derivative | Lambda 1050+ | NIR | 750–2200 nm | 432 | 146 |
| X3 | nir_snv | Lambda 1050+ | NIR | 750–2200 nm | 432 | 146 |
| X4 | nir_combined | Lambda 1050+ | NIR | 750–2200 nm | 432 | 146 |
| X5 | nir_filtered | Lambda 1050+ | NIR | 750–2200 nm | 404 | 146 |
| X6 | raman_raw | inVia Qontor | Raman | 150.6–3202 cm-1 | 198 | 3170 |
| X7 | raman_derivative | inVia Qontor | Raman | 150.6–3202 cm-1 | 198 | 3170 |
| X8 | raman_snv | inVia Qontor | Raman | 150.6–3202 cm-1 | 198 | 3170 |
| X9 | raman_combined | inVia Qontor | Raman | 150.6–3202 cm-1 | 198 | 3170 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| code | metadata | categorical | *Not specified.* | n=630, missing=0, classes=457, top BK1.1 (×2) |
| wood_type | metadata | categorical | *Not specified.* | n=630, missing=0, classes=2, top C (×331) |
| batch | metadata | categorical | *Not specified.* | n=630, missing=0, classes=10, top BI (×98) |
| carboxylic_acids | target | numeric | mg/kg | n=630, missing=80, range 0.4629–23.98, mean 8.838 ± 5.39 |
| sugars | target | numeric | mg/kg | n=630, missing=80, range 0–30.11, mean 7.112 ± 6.595 |
| alcohols | target | numeric | mg/kg | n=630, missing=0, range 0.03142–35.82, mean 6.641 ± 8.045 |
| fatty_acids | target | numeric | mg/kg | n=630, missing=0, range 8.048–177.4, mean 53.47 ± 45.6 |
| stearic_acid | target | numeric | mg/kg | n=630, missing=0, range 2.095–39, mean 13.28 ± 10.76 |
| triterpenoids_prenols | target | numeric | mg/kg | n=630, missing=0, range 0.4343–201.6, mean 45.29 ± 58.68 |
| betulinol | target | numeric | mg/kg | n=630, missing=2, range 0–106, mean 24.21 ± 30.64 |
| triglycerides | target | numeric | mg/kg | n=630, missing=0, range 0–19.93, mean 2.154 ± 4.065 |
| steryl_esters | target | numeric | mg/kg | n=630, missing=0, range 0.08863–100.6, mean 7.733 ± 15.59 |
| other_esters | target | numeric | mg/kg | n=630, missing=0, range 0.09933–42.16, mean 5.936 ± 8.131 |
| other | target | numeric | mg/kg | n=630, missing=0, range 0.1941–177.4, mean 20 ± 39.85 |
| small_molecules | target | numeric | mg/kg | n=630, missing=0, range 23.25–1037, mean 152.7 ± 179.9 |
| short_gc | target | numeric | mg/kg | n=630, missing=0, range 24.54–1085, mean 218.6 ± 253.8 |
| long_gc | target | numeric | mg/kg | n=630, missing=0, range 22.64–662.6, mean 148 ± 128.7 |
| total_gc | target | numeric | mg/kg | n=630, missing=0, range 23.92–835.5, mean 201.1 ± 179.2 |
| gravimetric | target | numeric | mg/kg | n=630, missing=0, range 0–4391, mean 991 ± 1049 |
| pulp_code | metadata | categorical | *Not specified.* | n=630, missing=0, classes=54, top BP3 (×16) |
| reference_code | metadata | categorical | *Not specified.* | n=630, missing=0, classes=432, top 6B.1 (×4) |
| reference_basis | metadata | categorical | *Not specified.* | n=630, missing=0, classes=2, top exact (×604) |
| pulp_concordance | metadata | categorical | *Not specified.* | n=630, missing=0, classes=2, top consistent (×606) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** NIR and Raman measurements with original, derivative, normalized, combined and outlier-filtered views.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Novel non-destructive machine learning-assisted spectroscopic method for quality control of bleached kraft pulps — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/21789850/files/Data%20NIR.xlsx?download=1`
- Novel non-destructive machine learning-assisted spectroscopic method for quality control of bleached kraft pulps — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/21789850/files/Data%20Raman.xlsx?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Use pulp codes for grouping. Exact assay conflicts are flagged. Sample-level links require agreement within one workbook.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 7 fields, Y: 16 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Chrzastowska, Julia; Sokalski, Tomasz; Korotkova, Ekaterina; Bobacka, Johan; Xu, Chunlin (2026). Novel non-destructive machine learning-assisted spectroscopic method for quality control of bleached kraft pulps. Version v2. https://doi.org/10.5281/zenodo.21789850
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
- **Content hash:** `b0970ade2987dcfb143a19f1fcc4eeed249d7d950e13394a82585c93ebfa3509`
- **Processing hash:** `40c93673c025d44a52fd6555cbebc8ce2f580e7c74a52de7ef674f0802d5127b` | **metadata hash:** `f2eebef496d2e3baf918cd1d26238300a29c725652296f736d96b2ba09b1fe80`
