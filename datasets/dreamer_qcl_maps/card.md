# Datasheet — Infrared spectra of murine PDX tissues from paper entitled "DREAMER-S: Deep leaRning-Enabled Attention-based Multiple-instance approaches with Explainable Representations for…

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Medicine and biology
- **Description:** MIR · Medicine and biology. 1 spectral block(s) in the reviewed conversion of S0437. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0437, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 18 sample(s), 40 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 2–4 (mean 2.222).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | image_001 | Spero-QT 340 | MIR | 952–1800 cm-1 | 40 | 213 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| pixel_count | metadata | numeric | *Not specified.* | n=40, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| series | metadata | categorical | *Not specified.* | n=40, missing=0, classes=2, — |
| study_arm | target | categorical | *Not specified.* | n=40, missing=0, classes=4, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Infrared spectra of murine PDX tissues from paper entitled "DREAMER-S: Deep leaRning-Enabled Attention-based Multiple-instance approaches with Explainable Representations for… — kind `url`, access `manual`, license *Not specified.*: `https://zenodo.org/records/17099733`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The source review covers a subset of the original material.
- **Curated views:** *Not specified.*. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** *Not specified.*
- **Access policy:** Consult the original provider for its terms. The local conversion is restricted.

### Related publications

- *No related publication.*

## Distribution

- **License:** LicenseRef-LocalOnly
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** No redistribution grant for the assembled material.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `*Not specified.*`
- **Processing hash:** `3d734763bcfaf32854fef5e3b908652ed36c6608ce45d78414fde8dd4c7468ae` | **metadata hash:** `c59c2989d472710d106919fab2d2cd67b99569f6df0187e80567abbbf1f1139f`
