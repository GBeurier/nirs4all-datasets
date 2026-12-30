# Datasheet — Beverage stain pixels

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Hyperspectral pixels with source class and time codes.
- **Keywords:** Food & beverages, hyperspectral
- **Contributor:** Jitendra Shit, Jitendra Shit

## Composition

- **Alignment:** sample level; 580 sample(s), 121460 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 2–2310 (mean 209.4).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | pixels | *Not specified.* | hyperspectral | 1–204 index | 121460 | 204 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| beverage_code | target | categorical | *Not specified.* | n=580, missing=151, classes=9, top 3.0 (×381) |
| time_code | target | numeric | *Not specified.* | n=580, missing=376, range 0–5, mean 1.397 ± 1.103 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Hyperspectral pixels with source class and time codes.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Hyperspectral Dataset for Forensic Beverage Stain Classification and Temporal Analysis — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/23615987/files/FINAL_MASTER_timewise_all_substrates%20%281%29%20%281%29.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** No wavelength calibration or specimen IDs. Conflicting labels on identical spectra are missing. Do not split by pixel.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 1 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Jitendra Shit, Jitendra Shit (2026). Hyperspectral Dataset for Forensic Beverage Stain Classification and Temporal Analysis. Version v1. https://doi.org/10.5281/zenodo.23615987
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
- **Content hash:** `d1409ef80efd66adda9b17e7272eab01d9bf1ceaf713c6d345db9af833481ecb`
- **Processing hash:** `c38084ddc8e222fb3d484eee9f657580952e1620bf25b0914d77e8fc7c2e195f` | **metadata hash:** `5c089ae0c0026873f3374831e0faa9df8e565a6773941c6a854be4b68d1fea33`
