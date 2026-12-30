# Datasheet — Plant-based drinks from Austria and Croatia

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Triplicate MIR and NIR absorbance of supermarket plant drinks with product types from the sample workbook.
- **Keywords:** Food & beverages, MIR
- **Contributor:** Schlierenzauer, Lukas; Babić, Marija Magdalena; Freitag, Stephan

## Composition

- **Alignment:** sample level; 153 sample(s), 804 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 3–3 (mean 3).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | MIR | Invenio X | MIR | 401.2–3996 cm-1 | 459 | 1865 |
| X2 | NIR | MPA | NIR | 3599–1.25e+04 cm-1 | 345 | 4615 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| native_label | metadata | categorical | *Not specified.* | n=804, missing=0, classes=268, top A_031T (×3) |
| product_type | target | categorical | *Not specified.* | n=804, missing=0, classes=5, top Oat (×261) |
| country | metadata | categorical | *Not specified.* | n=804, missing=0, classes=2, top Austria (×690) |
| product | metadata | categorical | *Not specified.* | n=804, missing=0, classes=153, top Alpro Barista Mandel (×6) |
| expiry_date | metadata | categorical | *Not specified.* | n=804, missing=0, classes=136, top 2026-03-10 00:00:00 (×18) |
| batch_number | metadata | categorical | *Not specified.* | n=804, missing=3, classes=151, top 250677 (×12) |
| energy | metadata | numeric | kcal/100 mL | n=804, missing=0, range 13–206, mean 54.08 ± 41.02 |
| campaign_year | metadata | categorical | *Not specified.* | n=804, missing=0, classes=2, top 2025 (×690) |
| replicate_order | metadata | categorical | *Not specified.* | n=804, missing=0, classes=3, top 1 (×268) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Plant-based drink type from Meta.xlsx, worksheet thawed, Typ grouped by Sample_ID. Classification categories follow the article. Energy is label information only.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Mid- and Near-Infrared Spectra of Plant-Based Milk Alternatives Collected in Austria and Croatia — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/19551365/files/MIR_spectra.csv?download=1`
- Mid- and Near-Infrared Spectra of Plant-Based Milk Alternatives Collected in Austria and Croatia — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/19551365/files/Meta.xlsx?download=1`
- Mid- and Near-Infrared Spectra of Plant-Based Milk Alternatives Collected in Austria and Croatia — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/19551365/files/NIR_spectra.csv?download=1`
- Mid- and Near-Infrared Spectra of Plant-Based Milk Alternatives Collected in Austria and Croatia — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/19551365/files/R%20scripts.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Collection country and campaign year are confounded. NIR covers Austria only. The mixed sample AO_000 has no exported spectrum. Replicate order is specific to each modality.
- **Curated views:** M: 7 fields, Y: 1 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Schlierenzauer, Lukas; Babić, Marija Magdalena; Freitag, Stephan (2026). Mid- and Near-Infrared Spectra of Plant-Based Milk Alternatives Collected in Austria and Croatia. Version v1. https://doi.org/10.5281/zenodo.19551365
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1007/s00216-026-06737-2](https://doi.org/10.1007/s00216-026-06737-2)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `3194500e4785ef2107ac5b54e909b1faf057a55c5eff467058ca710482d68659`
- **Processing hash:** `4df356019edbca5a1b2f16fd6d5e9dc003c07b3373451dc7e1988b6ddab919ee` | **metadata hash:** `6598d0b1c9556c1a32d3e11546073d5d9fd758b0a06918a9c4c845f8234d24a0`
