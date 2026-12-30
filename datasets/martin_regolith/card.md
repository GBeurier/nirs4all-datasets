# Datasheet — Porous olivine and pyroxene regoliths

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Geology & planetary materials
- **Description:** Separate ambient and simulated-asteroid emissivity, plus two wavelength grids. Only the wavelength coordinate is converted from micrometres to nanometres. The uncertainty column remains in each source file.
- **Keywords:** Geology & planetary materials, MIR
- **Contributor:** Martin, Audrey; Emery, Joshua; Loeffler, Mark; Donaldson Hanna, Kerri

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 37 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | ambient | VERTEX 70v | MIR | 129.2–1999 cm-1 | 13 | 971 |
| X2 | wavelength_1 | *Not specified.* | MIR | 1666–2.505e+04 nm | 9 | 2906 |
| X3 | wavelength_2 | *Not specified.* | MIR | 2503–2.502e+04 nm | 4 | 7460 |
| X4 | asteroid | VERTEX 70v | MIR | 129.2–1999 cm-1 | 11 | 971 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| material | target | categorical | *Not specified.* | n=37, missing=0, classes=2, top OLV (×25) |
| sieve_um | target | categorical | *Not specified.* | n=37, missing=0, classes=2, top 45-63 (×26) |
| porosity | target | numeric | % | n=37, missing=0, range 0–90, mean 34.05 ± 30.13 |
| preparation | metadata | categorical | *Not specified.* | n=37, missing=0, classes=13, top OLV_0_20_0 (×3) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Separate ambient and simulated-asteroid emissivity, plus two wavelength grids. Only the wavelength coordinate is converted from micrometres to nanometres. The uncertainty column remains in each source file.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_0_20_0_a.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_0_20_0_r.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_0_20_0_sae.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_0_20_10_a.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_0_20_10_r.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_0_20_10_sae.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_0_20_50_a.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_0_20_50_r.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_0_20_50_sae.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_0_20_90_a.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_0_20_90_r.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_45_63_0_a.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_45_63_0_r.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_45_63_0_sae.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_45_63_10_a.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_45_63_10_r.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_45_63_10_sae.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_45_63_30_a.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_45_63_30_r.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_45_63_30_sae.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_45_63_50_a.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_45_63_50_r.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_45_63_50_sae.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_45_63_90_a.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/OLV_45_63_90_r.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/PYX_45_63_0_a.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/PYX_45_63_0_r.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/PYX_45_63_0_sae.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/PYX_45_63_30_a.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/PYX_45_63_30_r.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/PYX_45_63_30_sae.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/PYX_45_63_50_a.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/PYX_45_63_50_r.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/PYX_45_63_50_sae.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/PYX_45_63_70_a.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/PYX_45_63_70_r.txt?download=1`
- Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13308246/files/PYX_45_63_70_sae.txt?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The deposit identifies r files as ambient reflectance but their ordinate header says emissivity. Signal convention remains unresolved for these files. Different modes are linked by preparation.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 3 fields, Y: 1 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Martin, Audrey; Emery, Joshua; Loeffler, Mark; Donaldson Hanna, Kerri (2024). Mid-Infrared Reflectance and Emissivity Spectra of High Porosity Regoliths. Version v1. https://doi.org/10.5281/zenodo.13308246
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
- **Content hash:** `e43e16bf9a123985e69e8cac91efeba87556942da6edfb79e5943e6da33d24aa`
- **Processing hash:** `2c4eef9a83040274c728d3638aa4ed5b267c4438c9c0ed595a75f5e298868bd2` | **metadata hash:** `8b5636a96b1216f9be0993081129c6808faf83b4625a232a6140c64d1d9be375`
