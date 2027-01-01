# Datasheet — Raw data for "Benchmarking the in vitro toxicity and chemical composition of plastic consumer products"

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers and microplastics
- **Description:** MIR · Polymers and microplastics. 2 spectral block(s) in the reviewed conversion of S0713. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0713, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 34 sample(s), 34 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | ftir | Spectrum Two | MIR | 452.2–3997 cm-1 | 7 | 2596 |
| X2 | ftir_rotated | Spectrum Two | MIR | 451.9–3997 cm-1 | 27 | 2596 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| report | metadata | categorical | *Not specified.* | n=34, missing=0, classes=34, — |
| polymer | metadata | categorical | *Not specified.* | n=34, missing=0, classes=8, — |
| food_contact | metadata | categorical | *Not specified.* | n=34, missing=0, classes=2, — |
| pdf_rotation | metadata | numeric | *Not specified.* | n=34, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| plot_vertices | metadata | numeric | *Not specified.* | n=34, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| x_tick_residual_cm1 | metadata | numeric | *Not specified.* | n=34, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| y_tick_residual_pct | metadata | numeric | *Not specified.* | n=34, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| peak_count | metadata | numeric | *Not specified.* | n=34, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| peak_error_max_pct | metadata | numeric | *Not specified.* | n=34, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| peak_error_median_pct | metadata | numeric | *Not specified.* | n=34, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| spectrum_code | metadata | categorical | *Not specified.* | n=34, missing=0, classes=34, — |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Raw data for "Benchmarking the in vitro toxicity and chemical composition of plastic consumer products" — kind `url`, access `open`, license *Not specified.*: `https://zenodo.org/records/3263830`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** *Not specified.*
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
- **Processing hash:** `d8c04e3678719c1d022f35c0f713fe085bad931c164f9203c1303c89f7a44524` | **metadata hash:** `bfa36ede6e4d0b8a328cbcd1f45f3b0d753b69b2f881c0e116b1f29647dab334`
