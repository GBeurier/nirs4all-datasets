# Datasheet — Methane ice mixtures for infrared astronomy

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Six compositions deposited at 6.7 and 10 K, each with raw and corrected absorbance views. Retain all native grids, including the longer carbon dioxide series.
- **Keywords:** Chemistry, MIR
- **Contributor:** Karteyeva, Varvara; Nakibov, Ruslan; Petrashkevich, Igor; Medvedev, Mikhail; Vasyunin, Anton

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 24 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | corrected_1 | Nicolet iS50 | MIR | 630–4000 cm-1 | 4 | 27960 |
| X2 | corrected_2 | Nicolet iS50 | MIR | 630–4000 cm-1 | 4 | 27960 |
| X3 | corrected_3 | Nicolet iS50 | MIR | 630–4000 cm-1 | 1 | 27960 |
| X4 | corrected_4 | Nicolet iS50 | MIR | 630–4000 cm-1 | 3 | 27960 |
| X5 | raw_1 | Nicolet iS50 | MIR | 630–4000 cm-1 | 4 | 27960 |
| X6 | raw_2 | Nicolet iS50 | MIR | 630–4000 cm-1 | 4 | 27960 |
| X7 | raw_3 | Nicolet iS50 | MIR | 400–4000 cm-1 | 1 | 29868 |
| X8 | raw_4 | Nicolet iS50 | MIR | 630–4000 cm-1 | 3 | 27960 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| mixture | target | categorical | *Not specified.* | n=12, missing=0, classes=6, top CH4 (×2) |
| temperature_k | target | numeric | K | n=12, missing=0, range 6.7–10, mean 8.35 ± 1.723 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Six compositions deposited at 6.7 and 10 K, each with raw and corrected absorbance views. Retain all native grids, including the longer carbon dioxide series.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/10%20K%20CH4%2C%20corrected.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/10%20K%20CH4%2C%20raw.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/10%20K%20CH4_CH3OH%201_3%2C%20corrected.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/10%20K%20CH4_CH3OH%201_3%2C%20raw.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/10%20K%20CH4_CO2%201_15%2C%20corrected.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/10%20K%20CH4_CO2%201_15%2C%20raw.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/10%20K%20CH4_CO2%201_5%2C%20corrected.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/10%20K%20CH4_CO2%201_5%2C%20raw.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/10%20K%20CH4_H2O%201_10%2C%20corrected.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/10%20K%20CH4_H2O%201_10%2C%20raw.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/10%20K%20CH4_NH3%201_3%2C%20corrected.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/10%20K%20CH4_NH3%201_3%2C%20raw.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/6.7%20K%20CH4%2C%20corrected.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/6.7%20K%20CH4%2C%20raw.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/6.7%20K%20CH4_CH3OH%201_3%2C%20corrected.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/6.7%20K%20CH4_CH3OH%201_3%2C%20raw.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/6.7%20K%20CH4_CO2%201_15%2C%20corrected.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/6.7%20K%20CH4_CO2%201_15%2C%20raw.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/6.7%20K%20CH4_CO2%201_5%2C%20corrected.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/6.7%20K%20CH4_CO2%201_5%2C%20raw.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/6.7%20K%20CH4_H2O%201_10%2C%20corrected.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/6.7%20K%20CH4_H2O%201_10%2C%20raw.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/6.7%20K%20CH4_NH3%201_3%2C%20corrected.csv?download=1`
- The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15350566/files/6.7%20K%20CH4_NH3%201_3%2C%20raw.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** One deposition condition per series. Cite the Zenodo release and the associated Karteyeva et al. A&A paper. Film corrections are not additional measurements.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Karteyeva, Varvara; Nakibov, Ruslan; Petrashkevich, Igor; Medvedev, Mikhail; Vasyunin, Anton (2025). The data for 'Infrared spectra of methane-containing ice mixtures for JWST data analysis'. Version v1. https://doi.org/10.5281/zenodo.15350566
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
- **Content hash:** `070e924f1f4428767de15d489992fd34a4b674e463d30930a40c9ad1579cf761`
- **Processing hash:** `ebbc1a2b10e376dae9472a87b7b152948756b1b0afd9fb8bf14e384c280fcdd2` | **metadata hash:** `a403bfde66b232a1e001a3caad006ce88de515b743ecf7d8dffd9d12217b853c`
