# Datasheet — Mineral water SERS titrations

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Water
- **Description:** Baseline-corrected Raman measurements at 638 and 785 nm tracking mineral water titrations.
- **Keywords:** Water, Raman
- **Contributor:** Duong, Ngoc Mai; Noclain, Angélina; Reichel, Victoria E.; Di Meglio, Jean-Marc; Hersen, Pascal; Charron, Gaëlle

## Composition

- **Alignment:** sample level; 432 sample(s), 864 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | sers_638 | *Not specified.* | Raman | 164.3–3268 cm-1 | 432 | 1010 |
| X2 | sers_785 | *Not specified.* | Raman | 296.9–3201 cm-1 | 432 | 1746 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| water | target | categorical | *Not specified.* | n=864, missing=0, classes=3, top Evian (×288) |
| spectrum | metadata | categorical | *Not specified.* | n=864, missing=0, classes=864, top MD150_II_01 (×1) |
| step_no | metadata | numeric | *Not specified.* | n=864, missing=0, range 0–71, mean 35.5 ± 20.79 |
| series | metadata | categorical | *Not specified.* | n=864, missing=0, classes=4, top A (×216) |
| experiment | metadata | categorical | *Not specified.* | n=864, missing=0, classes=6, top MD150 (×144) |
| meas_sample | metadata | categorical | *Not specified.* | n=864, missing=0, classes=431, top MD154_C55 (×4) |
| EDTA | target | numeric | µmol/L | n=864, missing=0, range 0–2289, mean 497.1 ± 601.5 |
| EBT | metadata | numeric | *Not specified.* | n=864, missing=0, range 3.82–3.82, mean 3.82 ± 4.443e-16 |
| metal | target | numeric | µmol/L | n=864, missing=0, range 0–1117, mean 349.3 ± 452.2 |
| nanoparticles | metadata | categorical | *Not specified.* | n=864, missing=0, classes=2, top AN211_Mix-1 (×432) |
| laser | metadata | numeric | *Not specified.* | n=864, missing=0, range 638–785, mean 711.5 ± 73.54 |
| power_setting | metadata | categorical | *Not specified.* | n=864, missing=0, classes=3, top df (×432) |
| integration_s | metadata | numeric | *Not specified.* | n=864, missing=0, range 2–15, mean 8.5 ± 6.504 |
| averaged | metadata | numeric | *Not specified.* | n=864, missing=0, range 1–3, mean 2 ± 1.001 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Baseline-corrected Raman measurements at 638 and 785 nm tracking mineral water titrations.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Datasets of titrations of mineral water hardness monitored using SERS — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/6980619/files/MD150%20to%20155_Master_df_638_corrected_mod_v02.csv?download=1`
- Datasets of titrations of mineral water hardness monitored using SERS — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/6980619/files/MD150%20to%20155_Master_df_785_corrected_mod_v02.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Calcium plus magnesium is a preparation-level reference. EDTA is a titration condition. Blanks have no metals. No inferred endpoint.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 13 fields, Y: 0 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Duong, Ngoc Mai; Noclain, Angélina; Reichel, Victoria E.; Di Meglio, Jean-Marc; Hersen, Pascal; Charron, Gaëlle (2022). Datasets of titrations of mineral water hardness monitored using SERS. Version Pre-manuscript submission. https://doi.org/10.5281/zenodo.6980619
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
- **Content hash:** `36f3ab1297e298f1cec69900ba7b856901b488b0959f1362ae146567a3530067`
- **Processing hash:** `95a150c0a945bc73ad13f8525fa3d92af0f97ab90d4b2d567c3163e45e3e12f6` | **metadata hash:** `4ed35ca71ae048fa5466873ce68c28c50033efbce2270a7f06698e308400d545`
