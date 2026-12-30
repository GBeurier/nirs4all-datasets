# Datasheet — Pure and Sudan IV adulterated red chilli powders

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Two native ATR-FTIR wavenumber grids. The source sheets declare pure and intentionally adulterated powders. Preserve all 56 pure and 84 adulterated readings by sheet and workbook column.
- **Keywords:** Food & beverages, MIR
- **Contributor:** Dilpreet Singh Brar; Birmohan Singh; Vikas Nanda

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 140 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | RcP_Adulterted_with_SudanIV | *Not specified.* | MIR | 650.4–3999 cm-1 | 84 | 1798 |
| X2 | Pure_RcP | *Not specified.* | MIR | 700.7–3699 cm-1 | 56 | 1610 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| native_label | metadata | identifier | *Not specified.* | *Not specified.* |
| workbook_column | metadata | categorical | *Not specified.* | n=140, missing=0, classes=84, top 10 (×2) |
| reading | metadata | categorical | *Not specified.* | n=140, missing=0, classes=140, top Pure_RcP:10 (×1) |
| sudan_status | target | categorical | *Not specified.* | n=140, missing=0, classes=2, top adulterated (×84) |
| variety_code | metadata | categorical | *Not specified.* | n=140, missing=0, classes=7, top UT (×38) |
| dose_code | metadata | categorical | *Not specified.* | n=140, missing=56, classes=5, top 0.2 (×18) |
| source_suffix | metadata | categorical | *Not specified.* | n=140, missing=1, classes=13, top a (×27) |
| variety_number | metadata | categorical | *Not specified.* | n=140, missing=84, classes=7, top 2 (×8) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Preparation status from the two named worksheets. The source reports deliberate addition of Sudan IV to selected powders.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- ATR-FTIR Spectral Data of Pure Red Chilli Powder and Sudan(IV) adulterated Red Chilli Powder — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/gwgn2th6mg/files/79531594-5639-4a5a-beb0-dbea428ee0d0/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The sheet and grid reveal the treatment class. Repeated labels and exact spectral duplicates occur. The dose strings conflict with a reported 100 ppm minimum and are not quantitative references. Only the pure sheet explicitly labels percent.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 6 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Dilpreet Singh Brar; Birmohan Singh; Vikas Nanda (2026). ATR-FTIR Spectral Data of Pure Red Chilli Powder and Sudan(IV) adulterated Red Chilli Powder. Version 1. https://doi.org/10.17632/gwgn2th6mg.1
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
- **Content hash:** `1bbaeddf0a52fb8d1042953bbeb758a87079a4103a9ff1ff52cfa57eb4759f4b`
- **Processing hash:** `621eefc76ca570196758575b4b9bf64e7de91a7283f79fe81b43081e5b3975b7` | **metadata hash:** `6e43b32901a0d89256f3a114bed6223acbe85540adbfa4e74809fa2cbac2be2b`
