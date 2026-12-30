# Datasheet — Rocha pear spectra and soluble solids from CEOT (2019)

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Task 16. Soluble solids by digital refractometry (Atago PAL-1). The TG-9405CA export is narrower than the acquisition range.
- **Keywords:** Food & beverages, NIR
- **Contributor:** Rui Guerra, Dário Passos and CEOT–University of Algarve

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 3300 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Rocha | Hamamatsu TG-9405CA | NIR | 499.6–1102 nm | 3300 | 875 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| measurement | metadata | categorical | *Not specified.* | n=3300, missing=0, classes=3300, top 0 (×1) |
| brix | target | numeric | °Brix | n=3300, missing=0, range 7–19.1, mean 12.95 ± 1.75 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- **original** (documented, not applied): train: 2640, test: 660

## Collection process

- **Reference method:** Task 16. Soluble solids by digital refractometry (Atago PAL-1). The TG-9405CA export is narrower than the acquisition range.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- CEOT pear spectroscopy datasets, 16-CEOT_pears_2019_brix — kind `url`, access `open`, license CC-BY-4.0: `https://raw.githubusercontent.com/DeepLightLab/NIRBENCH_DL_v0.1/5228f229ac3b284f227b12b0c15884291ef9b2b2/datasets/16-CEOT_pears_2019_brix/data_test.csv`
- CEOT pear spectroscopy datasets, 16-CEOT_pears_2019_brix — kind `url`, access `open`, license CC-BY-4.0: `https://raw.githubusercontent.com/DeepLightLab/NIRBENCH_DL_v0.1/5228f229ac3b284f227b12b0c15884291ef9b2b2/datasets/16-CEOT_pears_2019_brix/data_train.csv`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Measurement numbers do not establish physical fruit identity. Reflectance and log(1/R) are both discussed in the article. Native file membership retained.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Rui Guerra, Dário Passos and CEOT–University of Algarve, CEOT pear spectroscopy datasets, distributed through NIRBENCH-DL v0.1, CC BY 4.0. © 2026 Dário Passos. See https://doi.org/10.3390/s19235165. Provided as-is without warranties.
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.3390/s19235165](https://doi.org/10.3390/s19235165)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `d1169ba35421f79f8491431c72439eb5808d71ee454fcf52e149c505040d0815`
- **Processing hash:** `0235331ca21c30e060d0525b333a38bf387eaef03bbc04f23ec8eb5facdd4afd` | **metadata hash:** `531664dd4b8dd8e70dc4ad8f69de6f11c5067a6b95455fa0d00a0e72c9161c2a`
