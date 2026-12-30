# Datasheet — Glehniae Radix and three substitutes

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Pharmaceutical & forensic
- **Description:** Near-infrared traces of Glehniae Radix and botanical substitutes on their original descending axis.
- **Keywords:** Pharmaceutical & forensic, NIR
- **Contributor:** huiping jiao

## Composition

- **Alignment:** sample level; 148 sample(s), 148 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | nir | *Not specified.* | NIR | 4000–1e+04 cm-1 | 148 | 1501 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| taxon | target | categorical | *Not specified.* | n=148, missing=0, classes=4, top Glehniae Radix (×90) |
| original_set | metadata | categorical | *Not specified.* | n=148, missing=0, classes=3, top Raw spectra of calidation set (×62) |
| specimen_number | metadata | numeric | *Not specified.* | n=148, missing=90, range 1–20, mean 10.17 ± 5.632 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Near-infrared traces of Glehniae Radix and botanical substitutes on their original descending axis.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- NIR of Glehniae Radix and Its Adulterants — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/vf3njn9tdd/files/97402b70-4d5d-4a98-a11f-62e1703042a5/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Worksheet rows are observation keys. Geographic origin and physical batch identifiers are unavailable.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 2 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. huiping jiao (2026). NIR of Glehniae Radix and Its Adulterants. Version 1. https://doi.org/10.17632/vf3njn9tdd.1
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
- **Content hash:** `47f12b559b0401efd1f1c8d165c393392ccda8e573d2e88b060309d024c57586`
- **Processing hash:** `671356c94a6144a48ed56e5e6bd0921f84b96d123663db93828b79f3818dea0d` | **metadata hash:** `f32389f3dea287777bc078a6e7305d839484771ccfe9c1d5adb57b5083cb011f`
