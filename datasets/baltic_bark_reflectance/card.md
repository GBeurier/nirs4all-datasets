# Datasheet — Stem bark reflectance by tree species

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plant ecology & vegetation
- **Description:** Ten original species means (X) and 200 individual stem spectra (X2) on the same 204 bands, 20 per taxon.
- **Keywords:** Plant ecology & vegetation, hyperspectral
- **Contributor:** Jussi Juola; Aarne Hovi; Miina Rautiainen

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 210 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Species means | Specim IQ | hyperspectral | 397.3–1004 nm | 10 | 204 |
| X2 | Individual trees | Specim IQ | hyperspectral | 397.3–1004 nm | 200 | 204 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| taxon | target | categorical | *Not specified.* | n=210, missing=0, classes=10, top Pinus_sylvestris (×21) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Botanical species recorded per individual stem image in Juola et al., Mendeley Data v2. Each v1 species mean is also labelled but must be excluded from model validation.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- A dataset of stem bark reflectance spectra for boreal and temperate tree species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/pwfxgzz5fj/files/fb0cd23a-f51a-41bf-9ed5-b8c42ab16646/file_downloaded`
- A dataset of stem bark reflectance spectra for boreal and temperate tree species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/pwfxgzz5fj/files/0171736c-d95a-4f4f-a3b5-a4ac0e970469/file_downloaded`
- A dataset of stem bark reflectance spectra for boreal and temperate tree species — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/pwfxgzz5fj/files/84d788f8-6ae6-4cef-a268-42b869bfa353/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The ten prototypes are means of the individual spectra. Never pool them or use them as a held-out set. Tree codes are row identifiers only. Keep source codes and label-related fields out of predictors.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 0 fields, Y: 1 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Jussi Juola; Aarne Hovi; Miina Rautiainen (2021). A dataset of stem bark reflectance spectra for boreal and temperate tree species. Version 1. https://doi.org/10.17632/pwfxgzz5fj.1
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1002/ece3.8718](https://doi.org/10.1002/ece3.8718)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `2c260544a7ef190976fa7b5a7ee45bb6f8de110babbddab081fe904b6e52ec0c`
- **Processing hash:** `562459284739496a489f5fe6f852dac84b6f50863f831d7d23e666d447925a6b` | **metadata hash:** `4b7d3def9bfbb2b2c05d83a9553ab0e8efdc6b57143ee83d4ab60fbf8dbe50d9`
