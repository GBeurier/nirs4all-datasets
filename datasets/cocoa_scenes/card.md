# Datasheet — CoCoaSpec cocoa bean scenes

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Scene-level means over central annotation windows in native spectral cubes of closed and open cocoa beans.
- **Keywords:** Food & beverages, VSWIR
- **Contributor:** Kebin Contreras; Mohamad Jouni; Mauro Dalla Mura; Jorge Bacca

## Composition

- **Alignment:** sample level; 19 sample(s), 114 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | specim_iq_closed | IQ | VSWIR | 397.3–1004 nm | 19 | 204 |
| X2 | specim_iq_open | IQ | VSWIR | 397.3–1004 nm | 19 | 204 |
| X3 | toucan_closed | Toucan | VSWIR | 431–877 nm | 19 | 10 |
| X4 | toucan_open | Toucan | VSWIR | 431–877 nm | 19 | 10 |
| X5 | ultris_sr5_closed | Ultris SR5 | VSWIR | 450–850 nm | 19 | 51 |
| X6 | ultris_sr5_open | Ultris SR5 | VSWIR | 450–850 nm | 19 | 51 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| state | metadata | categorical | *Not specified.* | n=114, missing=0, classes=2, top closed (×57) |
| annotation_member | metadata | categorical | *Not specified.* | n=114, missing=0, classes=114, top scenes/scene_01/specim_iq/annotations_closed.txt (×1) |
| annotation_sha256 | metadata | categorical | *Not specified.* | n=114, missing=0, classes=114, top 4b69918e628969de83ba468979c8a004644807f4cf5cd39aa0730177f36959e1 (×1) |
| box_count | metadata | numeric | *Not specified.* | n=114, missing=0, range 18–99, mean 44.18 ± 21.8 |
| pixel_visits | metadata | numeric | *Not specified.* | n=114, missing=0, range 2352–3.42e+05, mean 7.265e+04 ± 9.835e+04 |
| label_0_count | metadata | numeric | *Not specified.* | n=114, missing=0, range 0–32, mean 8.018 ± 6.154 |
| label_1_count | metadata | numeric | *Not specified.* | n=114, missing=0, range 1–52, mean 14.96 ± 8.917 |
| label_2_count | metadata | numeric | *Not specified.* | n=114, missing=0, range 2–64, mean 21.2 ± 12.61 |
| moisture | target | numeric | *Not specified.* | n=114, missing=0, range 4.56–5.68, mean 4.936 ± 0.36 |
| cadmium | target | numeric | *Not specified.* | n=114, missing=0, range 1.23–4.8, mean 2.191 ± 0.9014 |
| polyphenols | target | numeric | *Not specified.* | n=114, missing=0, range 22.76–41.3, mean 32.53 ± 6.259 |
| fermentation | target | numeric | *Not specified.* | n=114, missing=0, range 60–100, mean 84.16 ± 11.79 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Scene-level means over central annotation windows in native spectral cubes of closed and open cocoa beans.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- CoCoaSpec: A multimodal hyperspectral dataset of cocoa beans with physicochemical annotation — kind `url`, access `open`, license CC-BY-4.0: `https://huggingface.co/datasets/ecos-nord-ginp-uis/CoCoaSpec/resolve/a6bf0d72c34e29dd726bd5284cb657ded0cbcb18/dataset.zip`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Different sets of boxes across views. Scene references repeat and are not individual bean labels. Keep repeated scene groups together. No additional dark or flat correction.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 8 fields, Y: 4 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Kebin Contreras; Mohamad Jouni; Mauro Dalla Mura; Jorge Bacca (2025). CoCoaSpec: A multimodal hyperspectral dataset of cocoa beans with physicochemical annotation. Version a6bf0d72c34e29dd726bd5284cb657ded0cbcb18. https://doi.org/10.57967/hf/6961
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
- **Content hash:** `b835e08d3587a2fcf4b0f277fd70c3ba2d1d25fa30416ff0af8389fa7cee9f8e`
- **Processing hash:** `881074a550a67b57038d0ba8ef22bd51543d65354ea5a2ecb51dd81157ceb774` | **metadata hash:** `2c6ecbde485d6122ed5efde2528e73f1eb9f529551a231a06d7557930b5dd28c`
