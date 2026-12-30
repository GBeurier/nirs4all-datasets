# Datasheet — Raman maps of biomolecule droplets

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Mapped Raman counts from four treatment codes with local spatial coordinates.
- **Keywords:** Chemistry, Raman
- **Contributor:** Blake, Nathan

## Composition

- **Alignment:** sample level; 4 sample(s), 21072 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1005–1245 (mean 1054).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | short_1_1 | inVia | Raman | 349.7–1850 cm-1 | 1033 | 1356 |
| X10 | short_3_2 | inVia | Raman | 349.6–1850 cm-1 | 1005 | 1356 |
| X11 | short_3_3 | inVia | Raman | 349.7–1850 cm-1 | 1005 | 1356 |
| X12 | short_3_4 | inVia | Raman | 349.6–1850 cm-1 | 1005 | 1356 |
| X13 | short_4_1 | inVia | Raman | 349.5–1850 cm-1 | 1005 | 1356 |
| X14 | short_4_2 | inVia | Raman | 349.7–1850 cm-1 | 1005 | 1356 |
| X15 | short_4_3 | inVia | Raman | 349.7–1850 cm-1 | 1005 | 1356 |
| X16 | short_4_4 | inVia | Raman | 349.5–1850 cm-1 | 1005 | 1356 |
| X17 | wide_1_1 | inVia | Raman | 97.96–3200 cm-1 | 1245 | 3189 |
| X18 | wide_2_1 | inVia | Raman | 97.9–3200 cm-1 | 1245 | 3189 |
| X19 | wide_3_1 | inVia | Raman | 97.9–3200 cm-1 | 1245 | 3189 |
| X2 | short_1_2 | inVia | Raman | 349.5–1850 cm-1 | 1005 | 1356 |
| X20 | wide_4_1 | inVia | Raman | 97.9–3200 cm-1 | 1225 | 3189 |
| X3 | short_1_3 | inVia | Raman | 349.8–1850 cm-1 | 1005 | 1356 |
| X4 | short_1_4 | inVia | Raman | 349.8–1850 cm-1 | 1005 | 1356 |
| X5 | short_2_1 | inVia | Raman | 349.7–1850 cm-1 | 1005 | 1356 |
| X6 | short_2_2 | inVia | Raman | 349.6–1850 cm-1 | 1009 | 1356 |
| X7 | short_2_3 | inVia | Raman | 349.6–1850 cm-1 | 1005 | 1356 |
| X8 | short_2_4 | inVia | Raman | 349.7–1850 cm-1 | 1005 | 1356 |
| X9 | short_3_1 | inVia | Raman | 349.7–1850 cm-1 | 1005 | 1356 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| treatment | target | categorical | *Not specified.* | n=21072, missing=0, classes=4, top mix_1 (×5293) |
| replicate | metadata | categorical | *Not specified.* | n=21072, missing=0, classes=4, top 1 (×9008) |
| map_name | metadata | categorical | *Not specified.* | n=21072, missing=0, classes=20, top wide_1_1 (×1245) |
| x_um | metadata | numeric | *Not specified.* | n=21072, missing=0, range -4001–3.961e+04, mean 1.605e+04 ± 1.239e+04 |
| y_um | metadata | numeric | *Not specified.* | n=21072, missing=0, range -7912–2.076e+04, mean 6243 ± 9248 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Mapped Raman counts from four treatment codes with local spatial coordinates.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- In Vitro experiment to create a ground-truth signal for the publication: Causal Responsibility Based Explainable AI for Vibrational Spectroscopy Applied to Cancer Diagnostics — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17938435/files/LabData-20240804T090506Z-001.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Technical replicates and repeated maps. No assignment of chemical concentrations or pointwise pairing across maps.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 5 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Blake, Nathan (2025). In Vitro experiment to create a ground-truth signal for the publication: Causal Responsibility Based Explainable AI for Vibrational Spectroscopy Applied to Cancer Diagnostics. Version v1. https://doi.org/10.5281/zenodo.17938435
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
- **Content hash:** `3a2ef04da91af12483baf4cd035020d39f7d8c328450e74b6f1faea6392c6ec8`
- **Processing hash:** `dbbeaf3efaf4d57a498ef5e1cf58578e57b97dc96668238546c1523aa0c76aed` | **metadata hash:** `687d6b89753a6b57d200c1a9c2209c6ea2e0ba74bb8d6f974ce79093950c5c80`
