# Datasheet — Binary vapor-liquid equilibrium by Raman spectroscopy

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Single acquisitions, their exact medians and corrected vapor calibrations for four binary systems. Liquid calibration fractions are attached to median spectra only.
- **Keywords:** Chemistry, Raman
- **Contributor:** Busch, Christoph

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 2154 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | auRaVLE dark median | auRaVLE | Raman | -114.8–4501 cm-1 | 8 | 2000 |
| X2 | auRaVLE dark single | auRaVLE | Raman | -114.8–4501 cm-1 | 24 | 2000 |
| X3 | auRaVLE liquid median | auRaVLE | Raman | -114.8–4501 cm-1 | 250 | 2000 |
| X4 | auRaVLE liquid single | auRaVLE | Raman | -114.8–4501 cm-1 | 750 | 2000 |
| X5 | auRaVLE vapor corrected | auRaVLE | Raman | -114.8–4501 cm-1 | 25 | 2000 |
| X6 | auRaVLE vapor corrected original grid | auRaVLE | Raman | -114.8–4501 cm-1 | 1 | 2000 |
| X7 | auRaVLE vapor median | auRaVLE | Raman | -114.8–4501 cm-1 | 274 | 2000 |
| X8 | auRaVLE vapor single | auRaVLE | Raman | -114.8–4501 cm-1 | 822 | 2000 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| reading | metadata | categorical | *Not specified.* | n=2154, missing=0, classes=2154, top corrected original grid:diethylether_cyclopentane:20260725_191550__vapor_calib_spec_cyclopentane_#0_median (×1) |
| system | metadata | categorical | *Not specified.* | n=2154, missing=0, classes=4, top acetone_ethanol (×768) |
| run | metadata | categorical | *Not specified.* | n=2154, missing=0, classes=6, top 20260724_163712_diethylether_cyclopentane (×434) |
| stage_code | metadata | categorical | *Not specified.* | n=2154, missing=0, classes=145, top vle_vapor=0.0400340.959966 (×40) |
| phase | metadata | categorical | *Not specified.* | n=2154, missing=0, classes=2, top vapor (×1138) |
| series | metadata | categorical | *Not specified.* | n=2154, missing=0, classes=4, top single (×1596) |
| timestamp_code | metadata | categorical | *Not specified.* | n=2154, missing=0, classes=1596, top 20260725_191550 (×3) |
| measurement | metadata | categorical | *Not specified.* | n=2154, missing=0, classes=532, top 20260725_191550__vapor_calib_spec_cyclopentane_#0_median (×5) |
| nominal_x1 | target | numeric | 1 | n=2154, missing=2123, range 0–1, mean 0.5 ± 0.3697 |
| corrected_x1 | metadata | numeric | 1 | n=2154, missing=1918, range 0.03455–1, mean 0.5159 ± 0.3019 |
| corrected_y1 | metadata | numeric | 1 | n=2154, missing=1918, range 0.1406–0.9801, mean 0.6127 ± 0.2501 |
| corrected_valid | metadata | categorical | *Not specified.* | n=2154, missing=1918, classes=2, top True (×168) |
| equilibrium_time | metadata | categorical | *Not specified.* | n=2154, missing=1848, classes=153, top 2025-10-22 15:20:21 (×2) |
| temperature_K | metadata | numeric | K | n=2154, missing=1761, range 303.1–328.2, mean 317 ± 9.692 |
| pressure_Pa | metadata | numeric | Pa | n=2154, missing=1761, range 9928–1.909e+05, mean 7.703e+04 ± 4.314e+04 |
| initial_x1 | metadata | numeric | 1 | n=2154, missing=1918, range 0.03455–1, mean 0.5152 ± 0.3022 |
| initial_y1 | metadata | numeric | 1 | n=2154, missing=1918, range 0.1406–0.995, mean 0.6151 ± 0.253 |
| initial_valid | metadata | categorical | *Not specified.* | n=2154, missing=1918, classes=2, top True (×204) |
| single_x1 | metadata | numeric | 1 | n=2154, missing=2084, range 0.02853–0.9631, mean 0.5367 ± 0.3444 |
| single_y1 | metadata | numeric | 1 | n=2154, missing=2084, range 0.01623–0.9839, mean 0.5617 ± 0.3705 |
| single_valid | metadata | categorical | *Not specified.* | n=2154, missing=2084, classes=2, top True (×66) |
| component | metadata | categorical | *Not specified.* | n=2154, missing=2084, classes=7, top acetone (×21) |
| nitrogen_fraction | metadata | numeric | 1 | n=2154, missing=2084, range 0–0.935, mean 0.4805 ± 0.2707 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Nominal mole fraction of the first component in the published system name, prepared by volume. Exact spectrum path in evaluated/liquid_calibration workbooks. Independent of PEAXACT predictions and filename volume ratios.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Data collection: Consistency-guided vapor-liquid-equilibrium measurements with Raman spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://www.research-collection.ethz.ch/server/api/core/bitstreams/5f8bb442-fa68-47c5-a73c-489a05ad840f/content`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** VLE composition estimates, time, stage, pressure, nominal dosing labels and related spectra are dependent information. The reactive system is marked by its component names.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 22 fields, Y: 1 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Busch, Christoph (2026). Data collection: Consistency-guided vapor-liquid-equilibrium measurements with Raman spectroscopy. Version 5f8bb442-fa68-47c5-a73c-489a05ad840f. https://doi.org/10.3929/ethz-c-000808177
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *No related publication.*

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `2869f6bdea3645182175a4cf10f50852fce3fedd899b5f8a12f268b3be8c0e57`
- **Processing hash:** `57f39789cd396734d36b08e162e97f1c8d0100cc36837b6a7b3b3cb70b2a6874` | **metadata hash:** `c09c598aa3d50a5c6a0988e44da2fa5ee2486e9059340d1b621d1ee7d6605292`
