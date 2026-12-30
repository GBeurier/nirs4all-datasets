# Datasheet — Low-frequency and FT-Raman pharmaceutical excipients

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Pharmaceutical & forensic
- **Description:** 75 excipient codes in ten source categories. FT-Raman OPUS matches the SPC copy. Low-frequency WinSpec counts on the original pixel grid and supplied SPC spectra share sample keys.
- **Keywords:** Pharmaceutical & forensic, Raman
- **Contributor:** Be̅rziņš, Ka̅rlis; Sales, Ruth E.; Barnsley, Jonathan E.; Walker, Greg; Fraser-Miller, Sara J.; Gordon, Keith C.

## Composition

- **Alignment:** sample level; 75 sample(s), 225 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | ft_raman | *Not specified.* | Raman | 202.5–4002 cm-1 | 75 | 1971 |
| X2 | lf_pixel | *Not specified.* | Raman | 1–1340 index | 75 | 1340 |
| X3 | lf_spc_1 | *Not specified.* | Raman | -358.1–2027 cm-1 | 51 | 1340 |
| X4 | lf_spc_2 | *Not specified.* | Raman | -356.6–2081 cm-1 | 24 | 1340 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| category | target | categorical | *Not specified.* | n=75, missing=0, classes=10, top Polymers (×20) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** 75 excipient codes in ten source categories. FT-Raman OPUS matches the SPC copy. Low-frequency WinSpec counts on the original pixel grid and supplied SPC spectra share sample keys.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Reference data to the low-wavenumber Raman spectral database of pharamceutical excipients — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/3614035/files/FT-Raman.zip?download=1`
- Reference data to the low-wavenumber Raman spectral database of pharamceutical excipients — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/3614035/files/FT-Raman_spc_file_format.zip?download=1`
- Reference data to the low-wavenumber Raman spectral database of pharamceutical excipients — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/3614035/files/LF-785.zip?download=1`
- Reference data to the low-wavenumber Raman spectral database of pharamceutical excipients — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/3614035/files/LF-785_spc_file_format.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** One export per excipient and system. The LF SPC export uses a linear calibrated grid with reversed endpoints and changed interior intensities. It is a view, not an additional specimen.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 0 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Be̅rziņš, Ka̅rlis; Sales, Ruth E.; Barnsley, Jonathan E.; Walker, Greg; Fraser-Miller, Sara J.; Gordon, Keith C. (2020). Reference data to the low-wavenumber Raman spectral database of pharamceutical excipients. Version 1.1. https://doi.org/10.5281/zenodo.3614035
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.vibspec.2020.103021](https://doi.org/10.1016/j.vibspec.2020.103021)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `5000281f239a031227e4ec0a9534caed0b48218d15e60eb3dbb3d047585001fb`
- **Processing hash:** `dc56dacfce4c1f1ca25668d09383abd88b0049b600e8def8fb55c0dcd2f4d544` | **metadata hash:** `d82cdc3b1c17b837d96bdf5434fb7a05a4bec1a4664429b7e682685ff402b829`
