# Datasheet — Raman sugar mixture scans

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Measured Raman intensities and recipe volumes under two acquisition protocols.
- **Keywords:** Chemistry, Raman
- **Contributor:** Georgiev, Dimitar; Fernández-Galiana, Álvaro; Vilms Pedersen, Simon; Papadopoulos, Georgios; Stevens, Molly M.; Barahona, Mauricio

## Composition

- **Alignment:** sample level; 245 sample(s), 9800 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 8–32 (mean 20).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | standard | EAGLE Raman-S | Raman | 142.2–3685 cm-1 | 1960 | 2000 |
| X2 | fast | EAGLE Raman-S | Raman | 142.2–3685 cm-1 | 7840 | 2000 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| samp | metadata | numeric | *Not specified.* | n=9800, missing=0, range 1–96, mean 43.85 ± 27.03 |
| row | metadata | categorical | *Not specified.* | n=9800, missing=0, classes=8, top A (×1440) |
| col | metadata | numeric | *Not specified.* | n=9800, missing=0, range 1–12, mean 6.429 ± 3.458 |
| plate | metadata | numeric | *Not specified.* | n=9800, missing=0, range 1–3, mean 1.824 ± 0.7599 |
| round | metadata | numeric | *Not specified.* | n=9800, missing=0, range 1–8, mean 3.9 ± 2.385 |
| meas | metadata | numeric | *Not specified.* | n=9800, missing=0, range 1–1, mean 1 ± 0 |
| rep | metadata | numeric | *Not specified.* | n=9800, missing=0, range 1–4, mean 2.5 ± 1.118 |
| sucrose_ul | target | numeric | µL | n=9800, missing=0, range 0–375, mean 54.06 ± 49.34 |
| fructose_ul | target | numeric | µL | n=9800, missing=0, range 0–375, mean 54.06 ± 49.34 |
| maltose_ul | target | numeric | µL | n=9800, missing=0, range 0–375, mean 54.06 ± 49.34 |
| glucose_ul | target | numeric | µL | n=9800, missing=0, range 0–375, mean 54.06 ± 49.34 |
| water_ul | target | numeric | µL | n=9800, missing=0, range 0–375, mean 158.8 ± 82.67 |
| Total Volume [ul] | metadata | numeric | *Not specified.* | n=9800, missing=0, range 375–375, mean 375 ± 0 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Measured Raman intensities and recipe volumes under two acquisition protocols.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Research data supporting "Hyperspectral unmixing for Raman spectroscopy via physics-constrained autoencoders" — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/10779223/files/Raw%20data.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Repeated scans of the same wells. Recipe volumes are not concentrations.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 11 fields, Y: 0 fields, passport: 3 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Georgiev, Dimitar; Fernández-Galiana, Álvaro; Vilms Pedersen, Simon; Papadopoulos, Georgios; Stevens, Molly M.; Barahona, Mauricio (2024). Research data supporting "Hyperspectral unmixing for Raman spectroscopy via physics-constrained autoencoders". Version v1. https://doi.org/10.5281/zenodo.10779223
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1073/pnas.2407439121](https://doi.org/10.1073/pnas.2407439121)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `f699fa19d86ea53e8c3b8596633d424d2ff770a2b8b135310608e37ecf764b0d`
- **Processing hash:** `9c5649f5ca3f51b8b4456ec77ac9faf8b7e0e414f5cb558475f0bdf77fb08645` | **metadata hash:** `221a6b42857952eee5bc65c5f4d44b6113fb050b9dd514834ef11f90eb367ddd`
