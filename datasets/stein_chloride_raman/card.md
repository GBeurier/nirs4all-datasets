# Datasheet — Polarised Raman spectra of potassium chlorides

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Energy grids and room-temperature wavenumber grids are separate. The Energy scale is retained numerically in meV with an unspecified catalog unit because meV is not supported. Two reported sums accompany ten individual readings.
- **Keywords:** Chemistry, Raman
- **Contributor:** Stein, Philipp; Koethe, Thomas; van Loosdrecht, Paul

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 60 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | energy_1 | *Not specified.* | Raman | 1.243–76.68 none | 46 | 1024 |
| X2 | energy_2 | *Not specified.* | Raman | 1.115–47.23 none | 2 | 614 |
| X3 | reported_sum | *Not specified.* | Raman | 14.22–622.3 cm-1 | 2 | 1024 |
| X4 | wavenumber | *Not specified.* | Raman | 14.22–622.3 cm-1 | 10 | 1024 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| compound | target | categorical | *Not specified.* | n=60, missing=0, classes=2, top K2ReCl6 (×58) |
| temperature_k | target | numeric | K | n=60, missing=14, range 5–200, mean 86.09 ± 49.42 |
| polarisation | target | categorical | *Not specified.* | n=60, missing=0, classes=2, top crossed (×30) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Energy grids and room-temperature wavenumber grids are separate. The Energy scale is retained numerically in meV with an unspecified catalog unit because meV is not supported. Two reported sums accompany ten individual readings.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/Crossed.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/K2SnCl6.txt?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/Parallel.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/RT_crossed_5min.txt?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/RT_par_5min.txt?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/T2g_X100K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/T2g_X105K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/T2g_X110K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/T2g_X115K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/T2g_X120K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/T2g_X130K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/T2g_X150K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/T2g_X175K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/T2g_X200K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/T2g_X20K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/T2g_X30K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/T2g_X40K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/T2g_X50K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/T2g_X5K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/T2g_X60K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/T2g_X70K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/T2g_X75K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/T2g_X80K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/T2g_X85K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/T2g_X90K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/T2g_X95K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/phon_P100K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/phon_P105K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/phon_P110K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/phon_P115K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/phon_P120K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/phon_P130K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/phon_P150K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/phon_P175K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/phon_P200K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/phon_P20K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/phon_P30K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/phon_P40K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/phon_P50K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/phon_P5K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/phon_P60K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/phon_P70K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/phon_P75K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/phon_P80K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/phon_P85K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/phon_P90K_fit.dat?download=1`
- Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023) — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/8082325/files/phon_P95K_fit.dat?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Repeated conditions on the same compounds. No interpolation or imputation. Forty-two fit files are excluded from measured responses.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 1 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Stein, Philipp; Koethe, Thomas; van Loosdrecht, Paul (2023). Raman Spectra of K2ReCl6 and K2SnCl6, published in PRB 107, 214301 (2023). Version v2. https://doi.org/10.5281/zenodo.8082325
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
- **Content hash:** `cba68bf8d2e3f9381c69f2805b2fa3b217b093f5bd656eef39946b0542d3e364`
- **Processing hash:** `8c10c4ed10177d9825c51d1ec3dde1c987958e6e1c7db9cd502377aa31513975` | **metadata hash:** `1fde9a308cc8a74c1d4bcdd0c52ef9c4a4e8f586b4f58dcd322c28d0101e7efb`
