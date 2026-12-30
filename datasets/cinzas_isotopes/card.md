# Datasheet — Ilha das Cinzas soil isotopes

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** Paired visible and mid-infrared soil spectra and isotopic signatures.
- **Keywords:** Soil science, VSWIR
- **Contributor:** Gizachew Tiruneh

## Composition

- **Alignment:** sample level; 144 sample(s), 288 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | nir | *Not specified.* | VSWIR | 350–2500 nm | 144 | 2149 |
| X2 | mir | *Not specified.* | MIR | 700–4000 cm-1 | 144 | 3301 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| ID | metadata | categorical | *Not specified.* | n=144, missing=0, classes=144, top 1 (×1) |
| Iso_N | target | numeric | *Not specified.* | n=144, missing=0, range 1.36–8.18, mean 4.369 ± 1.268 |
| Iso_C | target | numeric | *Not specified.* | n=144, missing=0, range -30.78–-24.61, mean -27.94 ± 0.9428 |
| lulc | metadata | categorical | *Not specified.* | n=144, missing=0, classes=5, top acai_agroforestry (×41) |
| soil_layer | metadata | categorical | *Not specified.* | n=144, missing=0, classes=2, top topsoil (×76) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Paired visible and mid-infrared soil spectra and isotopic signatures.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Mid-infrared spectroscopy outperforms visible–near infrared spectroscopy for predicting soil stable carbon isotopes — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/bskdgjk2nt/files/46f57b26-197e-4bf7-9c1d-94aa6f2857c1/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Isotope values are not elemental concentrations. Site identifiers and exact depths are absent.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 3 fields, Y: 2 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Gizachew Tiruneh (2026). Mid-infrared spectroscopy outperforms visible–near infrared spectroscopy for predicting soil stable carbon isotopes. Version 1. https://doi.org/10.17632/bskdgjk2nt.1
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
- **Content hash:** `7cc391e8aed26928207c83d646655c5a97631844b77b30f9f10e6b2b425d4a26`
- **Processing hash:** `f7a4e82d8f5f4aada98afbcc75bef896a37b0d3600559cb674a4fb1d00ea5283` | **metadata hash:** `c1e1efdefe649c7a56c8e047d363d92d87d5a39567a6dbdc766d68c1d34c3d66`
