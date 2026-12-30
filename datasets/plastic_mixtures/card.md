# Datasheet — Plastic and substrate spectral mixtures

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** ASD primary channels and four processed library representations grouped by substrate, resin and nominal mass fraction.
- **Keywords:** Polymers & manufactured materials, VSWIR
- **Contributor:** Holt, Zachary

## Composition

- **Alignment:** sample level; 229 sample(s), 9152 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–60 (mean 8.021).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | asd | FSP 350-2500P | VSWIR | 350–2500 nm | 8240 | 2151 |
| X2 | absorption | FSP 350-2500P | NIR | 850–2400 nm | 228 | 1551 |
| X3 | derivative1 | FSP 350-2500P | NIR | 850–2400 nm | 228 | 1551 |
| X4 | derivative2 | FSP 350-2500P | NIR | 850–2400 nm | 228 | 1551 |
| X5 | reflectance | FSP 350-2500P | NIR | 850–2400 nm | 228 | 1551 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| substrate | metadata | categorical | *Not specified.* | n=9152, missing=184, classes=6, top V (×1931) |
| polymer | target | categorical | *Not specified.* | n=9152, missing=224, classes=6, top PLA (×1761) |
| mass_fraction | target | numeric | % w/w | n=9152, missing=30, range 0–100, mean 13.88 ± 21.5 |
| representation | metadata | categorical | *Not specified.* | n=9152, missing=0, classes=5, top asd (×8240) |
| repeat | metadata | categorical | *Not specified.* | n=9152, missing=912, classes=62, top 00001 (×227) |
| local_time | metadata | categorical | *Not specified.* | n=9152, missing=912, classes=8239, top 2008-06-09T18:44:16 (×2) |
| instrument_number | metadata | numeric | *Not specified.* | n=9152, missing=912, range 6405–6405, mean 6405 ± 0 |
| integration_ms | metadata | numeric | *Not specified.* | n=9152, missing=912, range 17–17, mean 17 ± 0 |
| scans | metadata | numeric | *Not specified.* | n=9152, missing=912, range 10–10, mean 10 ± 0 |
| white_scans | metadata | numeric | *Not specified.* | n=9152, missing=912, range 10–10, mean 10 ± 0 |
| dark_scans | metadata | numeric | *Not specified.* | n=9152, missing=912, range 25–25, mean 25 ± 0 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** ASD primary channels and four processed library representations grouped by substrate, resin and nominal mass fraction.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- NIR/SWIR Spectral Library of Plastic-Substrate Mixtures — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14419753/files/NIR_spectra_plastic_mixtures_ASD.zip?download=1`
- NIR/SWIR Spectral Library of Plastic-Substrate Mixtures — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14419753/files/__Mean_Spectra_Absorption.csv?download=1`
- NIR/SWIR Spectral Library of Plastic-Substrate Mixtures — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14419753/files/__Mean_Spectra_Absorption_der1.csv?download=1`
- NIR/SWIR Spectral Library of Plastic-Substrate Mixtures — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14419753/files/__Mean_Spectra_Absorption_der2.csv?download=1`
- NIR/SWIR Spectral Library of Plastic-Substrate Mixtures — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14419753/files/__Mean_Spectra_Reflectance.csv?download=1`
- NIR/SWIR Spectral Library of Plastic-Substrate Mixtures — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14419753/files/spectral_library_plastics.hdr?download=1`
- NIR/SWIR Spectral Library of Plastic-Substrate Mixtures — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14419753/files/spectral_library_plastics.sli?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** ASD primary values are not white-normalized ratios. The processed means and derivatives share preparation keys. An extra control has no concentration. One raw acquisition occurs twice.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 5 fields, Y: 1 fields, passport: 6 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Holt, Zachary (2024). NIR/SWIR Spectral Library of Plastic-Substrate Mixtures. Version v2. https://doi.org/10.5281/zenodo.14419753
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.envpol.2025.126426](https://doi.org/10.1016/j.envpol.2025.126426)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `07c5bed69f706be789e8e9f853eaf440141be68fb63698fd9a51bf31f77b8920`
- **Processing hash:** `ba6caf911b6ac6802f2842342fc6d066fba67b59dd680b99dbabd26ded691eb0` | **metadata hash:** `76783e8c948213171d0b5e0cf94ddd26f8a1f7d40307af8731f8ec1e13719772`
