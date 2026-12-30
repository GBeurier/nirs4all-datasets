# Datasheet — Green and roasted coffee defects by ATR-FTIR

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Raw worksheet from release 5 with process, defect, stage, within-category and coffee lot codes. Spectral headers in reciprocal centimetres.
- **Keywords:** Food & beverages, MIR
- **Contributor:** Gentil Andres Collazos-Escobar; Karen Tatiana Salas-Calderón; Yeison Barrios Rodriguez; Andrés F. Bahamón-Monje; Nelson Gutierrez Guzman

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 100 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Raw | *Not specified.* | MIR | 648.6–3999 cm-1 | 100 | 900 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| V1 | metadata | categorical | *Not specified.* | n=100, missing=0, classes=2, top 0 (×50) |
| Process | metadata | categorical | *Not specified.* | n=100, missing=0, classes=2, top 0 (×50) |
| Defect status | metadata | categorical | *Not specified.* | n=100, missing=0, classes=2, top Defect-free (×50) |
| Processing stage | metadata | categorical | *Not specified.* | n=100, missing=0, classes=2, top Green (×50) |
| Defect category | metadata | categorical | *Not specified.* | n=100, missing=0, classes=6, top Defect-free (×50) |
| Within category ID | metadata | categorical | *Not specified.* | n=100, missing=0, classes=25, top 1 (×12) |
| Coffee Lot ID | metadata | categorical | *Not specified.* | n=100, missing=0, classes=50, top 1 (×2) |
| reading | metadata | categorical | *Not specified.* | n=100, missing=0, classes=100, top LOT_001_Green (×1) |
| defect_category | target | categorical | *Not specified.* | n=100, missing=0, classes=6, top Defect-free (×50) |
| defect_status | target | categorical | *Not specified.* | n=100, missing=0, classes=2, top Defect-free (×50) |
| processing_stage | target | categorical | *Not specified.* | n=100, missing=0, classes=2, top Green (×50) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Raw sheet Defect category, covering five defect types and defect-free controls. Binary Defect status from Raw, checked against Defect category. Green or roasted processing stage explicitly recorded on each row of Raw.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Mid-infrared spectral dataset and machine learning tools for defect detection in green and roasted coffee — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/dtd2fggpyp/files/25624bd0-4dd0-4d7f-9876-dd0bfb40de79/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Fifty lots measured green and roasted. Each reading is already an average of three acquisitions. Derived files and aggregate characterization are excluded. Keep source codes and label-related fields out of predictors.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 5 fields, Y: 2 fields, passport: 4 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Gentil Andres Collazos-Escobar; Karen Tatiana Salas-Calderón; Yeison Barrios Rodriguez; Andrés F. Bahamón-Monje; Nelson Gutierrez Guzman (2026). Mid-infrared spectral dataset and machine learning tools for defect detection in green and roasted coffee. Version 5. https://doi.org/10.17632/dtd2fggpyp.5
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
- **Content hash:** `39061898e25bdc1416b304b8e70ea3a5524159ddcddbf265c16297323a3e2fc2`
- **Processing hash:** `1a52996231c2e0597a505ebfdea599a4b12cfb4860b7fb62bde0ce057d241806` | **metadata hash:** `a59dd22d0e6e83e6f177a3a7e8358abd27cb30e198eeb0600cd55dcc02e8211e`
