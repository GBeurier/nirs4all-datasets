# Datasheet — Multiband fruit sensor recordings

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Portable fruit sensor, exported rows measured across 18 channels.
- **Keywords:** Food & beverages, VSWIR
- **Contributor:** Zhu, Zhicheng

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 4572 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Fruit sensor | *Not specified.* | VSWIR | 1–18 index | 4572 | 18 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| recording | metadata | categorical | *Not specified.* | n=4572, missing=0, classes=320, top file_19700101_000034_2_8 (×25) |
| code_a | metadata | categorical | *Not specified.* | n=4572, missing=0, classes=3, top 1 (×1538) |
| code_b | metadata | categorical | *Not specified.* | n=4572, missing=0, classes=12, top 0 (×387) |
| file_row | metadata | categorical | *Not specified.* | n=4572, missing=0, classes=25, top 1 (×320) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** No reference link established. Products, pesticide treatments and illumination are described for the collection only.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Spectral Dataset of Four Fruit Types for Pesticide Residue Detection — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18877376/files/data.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** No wavelength centers, lamp assignment or validated species and treatment dictionary. Filename codes are opaque. The 1970 stamp is retained literally.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 4 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Zhu, Zhicheng (2026). Spectral Dataset of Four Fruit Types for Pesticide Residue Detection. Version v1. https://doi.org/10.5281/zenodo.18877376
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
- **Content hash:** `fdc83c50f1f8d1f96e0499d45faa6bf61faf428dce639d48f01e0b3aa61f2b1e`
- **Processing hash:** `d700951a3bc90d3a272534809949fc1ccbeaa6c54828bddc4bf9bfe4d4e360ea` | **metadata hash:** `b25fc71842ed7ec6b34b924c19d41b9850306f6f176c0fd6db026e3da619bc2e`
