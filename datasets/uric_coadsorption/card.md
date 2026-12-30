# Datasheet — Uric acid co-adsorption SERS kinetics

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Baseline-subtracted Raman curves with original figure, reagent and time identifiers.
- **Keywords:** Chemistry, Raman
- **Contributor:** Zheng, Yuanhao; Shan, Bohan; Wang, Zhenghe; Xie, Xin; Dong, Xuecheng; Song, Lu; Luo, Wei; Wang, Weipeng; Zhang, Zhengjun

## Composition

- **Alignment:** sample level; 192 sample(s), 1086 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 3–7 (mean 5.656).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | baseline_01 | *Not specified.* | Raman | 200.5–1998 cm-1 | 236 | 914 |
| X2 | baseline_02 | *Not specified.* | Raman | 200.2–1997 cm-1 | 850 | 916 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| figure | metadata | categorical | *Not specified.* | n=192, missing=0, classes=7, top fig3 and fig s3 (×80) |
| reagent_code | metadata | categorical | *Not specified.* | n=192, missing=85, classes=5, top R6G (×69) |
| duration_min | target | numeric | min | n=192, missing=51, range 1–100, mean 13.87 ± 15.42 |
| nominal_uM | target | numeric | µM | n=192, missing=112, range 1–4.5, mean 2.75 ± 1.153 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Baseline-subtracted Raman curves with original figure, reagent and time identifiers.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Raman Spectra Dataset for [Co-adsorption Kinetics Enabled Rapid Quantitative Detection of Uric Acid Using Surface-enhanced Raman Scattering] — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17403606/files/dataset.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Only explicitly unit-labelled concentrations are retained. The target is a nominal level with unspecified species in the figure 3 path. Baseline removal is irreversible.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 4 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Zheng, Yuanhao; Shan, Bohan; Wang, Zhenghe; Xie, Xin; Dong, Xuecheng; Song, Lu; Luo, Wei; Wang, Weipeng; Zhang, Zhengjun (2025). Raman Spectra Dataset for [Co-adsorption Kinetics Enabled Rapid Quantitative Detection of Uric Acid Using Surface-enhanced Raman Scattering]. Version v1. https://doi.org/10.5281/zenodo.17403606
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
- **Content hash:** `5cf8751bb8c5bc4ff05a2fa6156c1dcf9cf73b400e76f83fa1d5f0ec53b7ac17`
- **Processing hash:** `899c10221a6076fe226b6f59e78386a5e21cdeaf57e73db59e1c5e2e5af7f52f` | **metadata hash:** `09ee49e8ecba2ee685f9722b762a06cb7bedfab40ec93a32d129025a272db03e`
