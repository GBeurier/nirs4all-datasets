# Datasheet — Milk MIR and GreenFeed methane

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Agriculture
- **Description:** Milk MIR with methane averaged within a centered eleven-day window.
- **Keywords:** Agriculture, MIR
- **Contributor:** Frizzarin, Maria; Manzocchi, Elisa; Reiche, Anna-Maria; Schlegel, Patrick; Lazzari, Giovanni; Tretola, Marco; Schori, Fredy; Dohme-Meier, Frigga; Kasper, Claudia

## Composition

- **Alignment:** sample level; 155 sample(s), 864 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–23 (mean 5.574).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | mir | Combifoss | MIR | 9–1067 index | 864 | 1059 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| animal | metadata | categorical | *Not specified.* | n=864, missing=0, classes=155, top AN00104 (×23) |
| date | metadata | categorical | *Not specified.* | n=864, missing=0, classes=52, top 2019-02-20 (×29) |
| n_visits | metadata | numeric | *Not specified.* | n=864, missing=0, range 1–131, mean 40.27 ± 20.82 |
| n_ch4 | metadata | numeric | *Not specified.* | n=864, missing=0, range 1–131, mean 40.27 ± 20.82 |
| n_experiments | metadata | numeric | *Not specified.* | n=864, missing=0, range 1–2, mean 1.135 ± 0.3424 |
| experiment | metadata | categorical | *Not specified.* | n=864, missing=117, classes=5, top EXP002 (×474) |
| parity | metadata | numeric | *Not specified.* | n=864, missing=117, range 1–8, mean 2.288 ± 1.536 |
| calving | metadata | categorical | *Not specified.* | n=864, missing=117, classes=171, top 2016-09-06 (×21) |
| days_since_calving | metadata | numeric | *Not specified.* | n=864, missing=117, range 19–364, mean 154.9 ± 68.79 |
| ch4_window_mean | target | numeric | g/day | n=864, missing=148, range 63.43–641.4, mean 418.3 ± 80.73 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Milk MIR with methane averaged within a centered eleven-day window.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset relative to the publication "Biological validation of milk mid-infrared predicted dry matter intake, nitrogen use efficiency, and methane production across lactation in dairy cows" — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/22282977/files/CH4_share.xlsx?download=1`
- Dataset relative to the publication "Biological validation of milk mid-infrared predicted dry matter intake, nitrogen use efficiency, and methane production across lactation in dairy cows" — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/22282977/files/spectra_share.xlsx?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Keep cow groups. Only unambiguous single-experiment and single-lactation windows have labels. The axis is the native column index.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 9 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Frizzarin, Maria; Manzocchi, Elisa; Reiche, Anna-Maria; Schlegel, Patrick; Lazzari, Giovanni; Tretola, Marco; Schori, Fredy; Dohme-Meier, Frigga; Kasper, Claudia (2026). Dataset relative to the publication "Biological validation of milk mid-infrared predicted dry matter intake, nitrogen use efficiency, and methane production across lactation in dairy cows". Version v1. https://doi.org/10.5281/zenodo.22282977
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.3168/jds.2026-29014](https://doi.org/10.3168/jds.2026-29014)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `8f67572a4228579a991280a046d73ae8982d9579a4e9af2fc5db6a1c8837565e`
- **Processing hash:** `a559344a3e6909f0f977c71baba6724dd6b015819ff10a43ba5b248517902433` | **metadata hash:** `f36bc05d472e114da07714f5293206cc9617489e689a6aedb38ebd256995551b`
