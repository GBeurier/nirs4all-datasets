# Datasheet — Water addition to coconut milk in Subang by FTIR

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Native wavelength table for market and instant coconut milk, with three declared water addition levels.
- **Keywords:** Food & beverages, MIR
- **Contributor:** Agustami Sitorus; Ramayanty Bulan

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 42 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Coconut milk FTIR | Alpha II | MIR | 2501–4000 nm | 42 | 729 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| milk_type | metadata | categorical | *Not specified.* | n=42, missing=0, classes=2, top Coconut milk from traditional market (×21) |
| added_water | target | numeric | % | n=42, missing=0, range 0–20, mean 10 ± 8.264 |
| worksheet_row | metadata | numeric | *Not specified.* | n=42, missing=0, range 2–43, mean 22.5 ± 12.27 |
| reading | metadata | categorical | *Not specified.* | n=42, missing=0, classes=42, top milk:10 (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Nominal water addition from Add water (%) in the source workbook. The source does not specify mass or volume basis.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- FTIR Spectroscopy (2500-4000 nm) dataset for adulteration coconut milk — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/byww6nrp2z/files/0f9baad2-06c9-4237-8249-d9ea2c9124cd/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** No individual lot identifier, percentage basis or explicit signal representation. Repeated rows at the same treatment need not be independent.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Agustami Sitorus; Ramayanty Bulan (2021). FTIR Spectroscopy (2500-4000 nm) dataset for adulteration coconut milk. Version 1. https://doi.org/10.17632/byww6nrp2z.1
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
- **Content hash:** `dd4dc97c3c3f94df6688f2774c1daf3e9de58121b0809254fa176d5536a751e0`
- **Processing hash:** `cb54242754b36107fe9b13a5aef9b97356bcd3a39843424f599752b500c96aa9` | **metadata hash:** `d8f62e45fc3cc2e3d8491046e5d1080eb15ad46953ac7f6052b74d1c09c62e8d`
