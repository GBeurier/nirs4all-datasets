# Datasheet — Finnish broadleaf optical views

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plant ecology & vegetation
- **Description:** Adaxial and abaxial reflectance and transmittance from four deciduous species in southern Finland.
- **Keywords:** Plant ecology & vegetation, VSWIR
- **Contributor:** Nea Kuusinen; Emma Lakaniemi; Aarne Hovi; Miina Rautiainen

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 768 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** Not applicable.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | transmittance_abaxial | FieldSpec 4 Standard-Res | VSWIR | 350–2500 nm | 192 | 2151 |
| X2 | transmittance_adaxial | FieldSpec 4 Standard-Res | VSWIR | 350–2500 nm | 192 | 2151 |
| X3 | reflectance_abaxial | FieldSpec 4 Standard-Res | VSWIR | 350–2500 nm | 192 | 2151 |
| X4 | reflectance_adaxial | FieldSpec 4 Standard-Res | VSWIR | 350–2500 nm | 192 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| *No variables (X-only dataset).* | | | | |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Adaxial and abaxial reflectance and transmittance from four deciduous species in southern Finland.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Leaf spectra of four broadleaved deciduous tree species in Finland — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3hswxj5nff/files/009951a5-33e8-4c13-87dc-dbe63026810f/file_downloaded`
- Leaf spectra of four broadleaved deciduous tree species in Finland — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3hswxj5nff/files/078d0e92-0af3-4311-ad44-bef90125933b/file_downloaded`
- Leaf spectra of four broadleaved deciduous tree species in Finland — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3hswxj5nff/files/09491092-04a9-4358-9374-5c47f3351631/file_downloaded`
- Leaf spectra of four broadleaved deciduous tree species in Finland — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3hswxj5nff/files/571aafeb-0997-4637-8bf4-fae60ad4760d/file_downloaded`
- Leaf spectra of four broadleaved deciduous tree species in Finland — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/3hswxj5nff/files/cda0212e-9739-49ce-8539-6cadc99312b5/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Unkeyed spectra. No cross-view row alignment or species assignment is asserted. The inventory describes 192 leaves, not 768 specimens.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 0 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Nea Kuusinen; Emma Lakaniemi; Aarne Hovi; Miina Rautiainen (2022). Leaf spectra of four broadleaved deciduous tree species in Finland. Version 1. https://doi.org/10.17632/3hswxj5nff.1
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
- **Content hash:** `544d341aa20fd1b7ea24932603c738a9d0a81afe8e855b02c041606daf29fa9b`
- **Processing hash:** `7ceaa98d62595604f641896e57b25317727ba6c07f0efadb238ad049b804d7c8` | **metadata hash:** `4074713b6ae4d0e08e271ed7d1839f7e788167af74ad37b953d6c1d0f55f5a2b`
