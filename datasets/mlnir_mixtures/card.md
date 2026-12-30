# Datasheet — Hydrocarbon mixtures and normalized density

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Fuels
- **Description:** Raw and supplied Savitzky–Golay derivative views of 208 hydrocarbon mixtures.
- **Keywords:** Fuels, NIR
- **Contributor:** Duval, Laurent; Alsouki, Louna; Laxalde, Jérémy; Caillol, Noémie

## Composition

- **Alignment:** sample level; 208 sample(s), 416 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | raw | *Not specified.* | NIR | 3961–9042 cm-1 | 208 | 2635 |
| X2 | derivative | *Not specified.* | NIR | 4000–9001 cm-1 | 208 | 2594 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| normalized_density | target | numeric | 1 | n=208, missing=0, range 0–1, mean 0.5874 ± 0.2472 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Raw and supplied Savitzky–Golay derivative views of 208 hydrocarbon mixtures.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- MLNIRdata: 208 near-infrared spectroscopic spectra and densities of hydrocarbon mixtures for chemometrics, data science, machine learning or signal processing — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/16783068/files/MLNIR_matrixX_NirSpectrumData.csv?download=1`
- MLNIRdata: 208 near-infrared spectroscopic spectra and densities of hydrocarbon mixtures for chemometrics, data science, machine learning or signal processing — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/16783068/files/MLNIR_matrixX_NirSpectrumDataAxis.csv?download=1`
- MLNIRdata: 208 near-infrared spectroscopic spectra and densities of hydrocarbon mixtures for chemometrics, data science, machine learning or signal processing — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/16783068/files/MLNIR_matrixX_NirSpectrumDerivative.csv?download=1`
- MLNIRdata: 208 near-infrared spectroscopic spectra and densities of hydrocarbon mixtures for chemometrics, data science, machine learning or signal processing — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/16783068/files/MLNIR_matrixX_NirSpectrumDerivativeAxis.csv?download=1`
- MLNIRdata: 208 near-infrared spectroscopic spectra and densities of hydrocarbon mixtures for chemometrics, data science, machine learning or signal processing — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/16783068/files/MLNIR_matrixY_NirPropertyDensityNormalized.csv?download=1`
- MLNIRdata: 208 near-infrared spectroscopic spectra and densities of hydrocarbon mixtures for chemometrics, data science, machine learning or signal processing — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/16783068/files/MLNIRdata_matrixXY_NirSpectrum_DensityNormalized.mat?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Density normalized to the unit interval. Views share the same mixtures.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 0 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Duval, Laurent; Alsouki, Louna; Laxalde, Jérémy; Caillol, Noémie (2025). MLNIRdata: 208 near-infrared spectroscopic spectra and densities of hydrocarbon mixtures for chemometrics, data science, machine learning or signal processing. Version 1.0.1. https://doi.org/10.5281/zenodo.16783068
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.chemolab.2023.104813](https://doi.org/10.1016/j.chemolab.2023.104813)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `0112b6349d2a3ef0547ad669a3e3f80905177b4013b0e35be02b2bb6111dc2ba`
- **Processing hash:** `4155af971c678da0d83390df2cadef236345d2ff96d9499ad09438ad414d51bf` | **metadata hash:** `285aaf667c0b54305888663a50fc5b5bbd679bb1b3fb75087b8904257a615c2b`
