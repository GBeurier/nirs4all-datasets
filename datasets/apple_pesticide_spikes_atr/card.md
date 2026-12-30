# Datasheet — Pesticide spikes in apple by ATR infrared spectroscopy

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Nominal concentration of added pesticide from the ppm column beside each spectrum.
- **Keywords:** Food & beverages, MIR
- **Contributor:** Nizam Nizamlıoğlu; sulhattin yasar; hulya sen arslan; mehmet onurhan gucus

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 109 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Apple ATR | *Not specified.* | MIR | 399.2–3998 cm-1 | 109 | 1867 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| spike_ppm | target | numeric | ppm | n=109, missing=0, range 0.156–160, mean 27.88 ± 46.25 |
| level_code | metadata | categorical | *Not specified.* | n=109, missing=0, classes=11, top 10 (×10) |
| also_validation_row | metadata | categorical | *Not specified.* | n=109, missing=0, classes=34, top absent (×76) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Nominal concentration of added pesticide from the ppm column beside each spectrum.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- FTIR DATA SET — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/k67cwmhz6k/files/8441612e-7c6f-4506-88c8-2e4f8a8e8f9f/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** All 33 validation records overlap the calibration series within export precision. These are nominal spikes, with no measured residue assay.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 2 fields, Y: 1 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Nizam Nizamlıoğlu; sulhattin yasar; hulya sen arslan; mehmet onurhan gucus (2022). FTIR DATA SET. Version 1. https://doi.org/10.17632/k67cwmhz6k.1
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
- **Content hash:** `6365ca4ff4609e3783751922d72a19de11eefb42d37fb700ea860d854a948713`
- **Processing hash:** `aab3c88b1b86814100f6fce33584ca7281604ed1f4d5c0d8975d09e8ce347675` | **metadata hash:** `907c8c3741e5921a52c9067c69f363b76e1389503f225a8c6bcbf17d3f4929d8`
