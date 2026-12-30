# Datasheet — Exciton and phonon Raman series

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Read the keyed Raman matrices and spectra only. Separate pump delay from spectral shift. The identical oscillation and long-delay files and the numerically equivalent labelled export represent a single map. Four two-picosecond profiles are matched by exact values to the wider anti-Stokes fluence map, retaining the complete view once. The measurement names round or abbreviate the map fluences.
- **Keywords:** Chemistry, Raman
- **Contributor:** Hedayat, Hamoon

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 177 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | anti_fluence | *Not specified.* | Raman | -687.7–256.3 cm-1 | 8 | 1340 |
| X10 | static_pol | *Not specified.* | Raman | 64.14–241.9 none | 2 | 290 |
| X11 | static_temp | *Not specified.* | Raman | 70.5–220.8 none | 8 | 245 |
| X2 | anti_1 | *Not specified.* | Raman | -687.7–-98.64 cm-1 | 9 | 812 |
| X3 | anti_2 | *Not specified.* | Raman | -400.7–-98.64 cm-1 | 3 | 426 |
| X4 | fluence | *Not specified.* | Raman | 91.06–251 none | 10 | 238 |
| X5 | hf | *Not specified.* | Raman | 84.92–279 none | 39 | 289 |
| X6 | lf | *Not specified.* | Raman | 91.74–338.7 none | 51 | 369 |
| X7 | stokes_1 | *Not specified.* | Raman | 95.75–721.6 cm-1 | 12 | 958 |
| X8 | stokes_2 | *Not specified.* | Raman | 95.75–400.5 cm-1 | 4 | 457 |
| X9 | long | *Not specified.* | Raman | 91.06–279 cm-1 | 31 | 280 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| series | metadata | categorical | *Not specified.* | n=177, missing=0, classes=9, top LF (×51) |
| delay_ps | target | numeric | ps | n=177, missing=24, range -20–20, mean 4.234 ± 5.831 |
| nominal_fluence | metadata | numeric | *Not specified.* | n=177, missing=131, range 5–1389, mean 173.1 ± 245.1 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Read the keyed Raman matrices and spectra only. Separate pump delay from spectral shift. The identical oscillation and long-delay files and the numerically equivalent labelled export represent a single map. Four two-picosecond profiles are matched by exact values to the wider anti-Stokes fluence map, retaining the complete view once. The measurement names round or abbreviate the map fluences.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/295%20K%20map.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/Amplitude_phason.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/Anti-Stokes_130uJcm-2.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/Anti-Stokes_18uJcm-2.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/Anti-Stokes_230uJcm-2.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/Anti-Stokes_46uJcm-2.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/AntiStokes_25K.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/AntiStokes_35K.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/AntiStokes_50K.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/AntiStokes_65K.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/Chi%20extracted.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/DFT_software_and_licences.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/Fluence%20Stokes.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/FluenceDep_A1g_dynamics.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/HF-5K.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/INCAR.both?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/KPOINTS?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/LF-5K.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/Osc_%20phason_46.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/POSCAR.cdw?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/POSCAR.normal?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/Stokes_130uJcm-2.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/Stokes_18uJcm-2.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/Stokes_230uJcm-2.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/Stokes_46uJcm-2.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/Stokes_AntiStokes%20dynamics_18uJcm-2.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/TRR_fluence.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/TRR_normalized_data_matrix.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/Temperatur%20and%20Chi%20dynamics.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/Temperature%20extracted.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/Trends%20Statics%20and%20Dynamics.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/data%20tr-raman.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/data%20tr-raman_5%20K_long%20dynamics.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/fluence_antistokes.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/intensity%20modes%20fluence.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/oscillation%20map%20long.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/parameters_TRR.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/phason_dynamcis.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/phonopy_inputs.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/pol-depend%20Raman%20Static.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/static_stok_temperature.txt?download=1`
- Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20395573/files/stokes%20_antiStokes%20_18%20uJ.txt?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Unkeyed one-picosecond tails, unscaled maps, calculations, reflectivity transients and fit traces remain outside the Raman blocks.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 3 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Hedayat, Hamoon (2026). Tracking the Catastrophic Collapse of Hybrid Exciton-Phonon Order in a Quantum Material. Version v2. https://doi.org/10.5281/zenodo.20395573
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
- **Content hash:** `40e5a6aadfe17d379914c8a668a036bd40a1f002a757f2aab52ee9545d28b818`
- **Processing hash:** `18e09218c3cef784db93979587b99d23da7a4662d8bd1614159dff2a0c917fd2` | **metadata hash:** `4d2633791ce2b8c55446a1927cbe7648125d7e9a9f5752f1b0c1ff85be35c44a`
