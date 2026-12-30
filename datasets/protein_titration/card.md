# Datasheet — Protein and surfactant titration series

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Two infrared titration series with embedded spectral coordinates.
- **Keywords:** Chemistry, MIR
- **Contributor:** Vijayakumar, Shilpa; Schwaighofer, Andreas; Ramer, Georg; Lendl, Bernhard

## Composition

- **Alignment:** sample level; 2 sample(s), 106 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 53–53 (mean 53).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | protein | *Not specified.* | MIR | 1352–1755 cm-1 | 53 | 702 |
| X2 | surfactant | *Not specified.* | MIR | 1352–1755 cm-1 | 53 | 702 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| source_column | metadata | numeric | *Not specified.* | n=106, missing=0, range 2–54, mean 28 ± 15.37 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Two infrared titration series with embedded spectral coordinates.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Multivariate curve resolution -alternating least squares augmented with partial least squares baseline correction applied to mid-IR laser spectra resolves protein denaturation by reducing rotational ambiguity — kind `url`, access `open`, license CC-BY-SA-4.0: `https://zenodo.org/records/10259500/files/F_smooth.mat?download=1`
- Multivariate curve resolution -alternating least squares augmented with partial least squares baseline correction applied to mid-IR laser spectra resolves protein denaturation by reducing rotational ambiguity — kind `url`, access `open`, license CC-BY-SA-4.0: `https://zenodo.org/records/10259500/files/initial_estimate_4c.mat?download=1`
- Multivariate curve resolution -alternating least squares augmented with partial least squares baseline correction applied to mid-IR laser spectra resolves protein denaturation by reducing rotational ambiguity — kind `url`, access `open`, license CC-BY-SA-4.0: `https://zenodo.org/records/10259500/files/protein_spectra_new.mat?download=1`
- Multivariate curve resolution -alternating least squares augmented with partial least squares baseline correction applied to mid-IR laser spectra resolves protein denaturation by reducing rotational ambiguity — kind `url`, access `open`, license CC-BY-SA-4.0: `https://zenodo.org/records/10259500/files/prtn_titration_new.mat?download=1`
- Multivariate curve resolution -alternating least squares augmented with partial least squares baseline correction applied to mid-IR laser spectra resolves protein denaturation by reducing rotational ambiguity — kind `url`, access `open`, license CC-BY-SA-4.0: `https://zenodo.org/records/10259500/files/prtntitrationnewwvcorr.mat?download=1`
- Multivariate curve resolution -alternating least squares augmented with partial least squares baseline correction applied to mid-IR laser spectra resolves protein denaturation by reducing rotational ambiguity — kind `url`, access `open`, license CC-BY-SA-4.0: `https://zenodo.org/records/10259500/files/siurftitrationnewwvcorr.mat?download=1`
- Multivariate curve resolution -alternating least squares augmented with partial least squares baseline correction applied to mid-IR laser spectra resolves protein denaturation by reducing rotational ambiguity — kind `url`, access `open`, license CC-BY-SA-4.0: `https://zenodo.org/records/10259500/files/true_conc_sds_nis_pr_cal.mat?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** No matched concentration labels. Repeated columns belong to the same titration.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 1 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Vijayakumar, Shilpa; Schwaighofer, Andreas; Ramer, Georg; Lendl, Bernhard (2023). Multivariate curve resolution -alternating least squares augmented with partial least squares baseline correction applied to mid-IR laser spectra resolves protein denaturation by reducing rotational ambiguity. Version v1. https://doi.org/10.5281/zenodo.10259500
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1016/j.saa.2024.124228](https://doi.org/10.1016/j.saa.2024.124228)

## Distribution

- **License:** CC-BY-SA-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-SA-4.0. https://creativecommons.org/licenses/by-sa/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `2de67e81b6fc6390029c9531d55751cfac32e1f43269ed77f25b13b5bf07cb79`
- **Processing hash:** `43cf77794e127669a754b0930a7a02ced10fbc6f526f85cd463fe63b5dc371eb` | **metadata hash:** `26d935986a6682398a6d8061ee41c217ac89cd83b991518ee801b10ddfa4c85d`
