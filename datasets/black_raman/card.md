# Datasheet — Raman spectra of plastics and sorting objects

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Visible and deep ultraviolet Raman reference spectra, powder height series, conveyor runs and household objects.
- **Keywords:** Polymers & manufactured materials, Raman
- **Contributor:** Zada, Liron; Ariese, Freek

## Composition

- **Alignment:** sample level; 10 sample(s), 452 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–184 (mean 28.25).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | f2_1465 | *Not specified.* | Raman | 998.5–3199 cm-1 | 2 | 1465 |
| X10 | s3_800 | *Not specified.* | Raman | 65.86–4362 cm-1 | 84 | 800 |
| X2 | f2_2122 | *Not specified.* | Raman | 998.1–3999 cm-1 | 1 | 2122 |
| X3 | f2_800 | *Not specified.* | Raman | 65.86–4362 cm-1 | 3 | 800 |
| X4 | f3_800 | *Not specified.* | Raman | 65.86–4362 cm-1 | 2 | 800 |
| X5 | f3_1232 | *Not specified.* | Raman | 996.6–3798 cm-1 | 2 | 1232 |
| X6 | f4_800 | *Not specified.* | Raman | 65.86–4362 cm-1 | 33 | 800 |
| X7 | f5_800 | *Not specified.* | Raman | 65.86–4362 cm-1 | 24 | 800 |
| X8 | s1_800 | *Not specified.* | Raman | 65.86–4362 cm-1 | 192 | 800 |
| X9 | s2_800 | *Not specified.* | Raman | 65.86–4362 cm-1 | 109 | 800 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| polymer | target | categorical | *Not specified.* | n=452, missing=409, classes=3, top PE (×39) |
| mode | metadata | categorical | *Not specified.* | n=452, missing=0, classes=8, top Static (×142) |
| laser_nm | metadata | numeric | *Not specified.* | n=452, missing=0, range 248.6–532, mean 251.7 ± 29.67 |
| height_code | metadata | numeric | *Not specified.* | n=452, missing=419, range -7–3, mean -2 ± 3.211 |
| speed_ms | target | numeric | m/s | n=452, missing=428, range 0–0.9, mean 0.4125 ± 0.3125 |
| member | metadata | categorical | *Not specified.* | n=452, missing=0, classes=452, top pure PE 532 nm 1 percent 20x extended.txt (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Visible and deep ultraviolet Raman reference spectra, powder height series, conveyor runs and household objects.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Black plastics identification for sorting and recycling with deep-UV Raman spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15545759/files/F2%20-%20Reference%20plastics%20VIS%20and%20DUV%20Raman.zip?download=1`
- Black plastics identification for sorting and recycling with deep-UV Raman spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15545759/files/F3%20-%20Comparison%20black%20and%20white%20HDPE%20VIS%20and%20DUV%20Raman.zip?download=1`
- Black plastics identification for sorting and recycling with deep-UV Raman spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15545759/files/F4-%20MDPE%20powder%20at%20different%20heights.zip?download=1`
- Black plastics identification for sorting and recycling with deep-UV Raman spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15545759/files/F5%20-%2010%20cm%20black%20shampoo%20bottle%20at%20different%20conveyor%20speed.zip?download=1`
- Black plastics identification for sorting and recycling with deep-UV Raman spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15545759/files/S1.zip?download=1`
- Black plastics identification for sorting and recycling with deep-UV Raman spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15545759/files/S2.zip?download=1`
- Black plastics identification for sorting and recycling with deep-UV Raman spectroscopy — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15545759/files/S3.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Some traces recur between modes. Polymer labels are limited to reference and polyethylene series. Collection groups are conservative and do not identify individual articles.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 5 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Zada, Liron; Ariese, Freek (2025). Black plastics identification for sorting and recycling with deep-UV Raman spectroscopy. Version v1. https://doi.org/10.5281/zenodo.15545759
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
- **Content hash:** `161d0aff709af94003211ad3e0e061f1c4b1ab65c221b614b8ec522c887fd620`
- **Processing hash:** `f40e6360ece96cbf7e890a80244033a68c2f49d46c39593cab381d50db62e36f` | **metadata hash:** `fabbc4a1dd6ae754156c3f30709b931aeb3cd5c08ab9028f816b524e8ee40b66`
