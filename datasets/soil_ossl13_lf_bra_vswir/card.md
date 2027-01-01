# Datasheet — OSSL v1.3 — LF_BRA

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** NIR · Soil science. 1 spectral block(s) in the reviewed conversion of S0038. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0038, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 102 sample(s), 102 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | LF_BRA | Veris MSP3 | VSWIR | 450–2150 nm | 102 | 851 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| id.layer_local_c | metadata | categorical | *Not specified.* | n=102, missing=0, classes=102, — |
| dataset.code_ascii_txt | metadata | categorical | *Not specified.* | n=102, missing=0, classes=1, — |
| id.layer_uuid_txt | metadata | categorical | *Not specified.* | n=102, missing=0, classes=102, — |
| loc.field_src_txt | metadata | categorical | *Not specified.* | n=102, missing=0, classes=2, — |
| layer.upper.depth_usda_cm | metadata | numeric | cm | n=102, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| layer.lower.depth_usda_cm | metadata | numeric | cm | n=102, missing=0, range —, mean *Not specified.* ± *Not specified.* |
| lab_match | metadata | categorical | *Not specified.* | n=102, missing=0, classes=1, — |
| clay.tot_usda.a334_w.pct | target | numeric | w.pct | n=102, missing=0, range 17.5–51.1, mean 34.54 ± 9.417 |
| oc_iso.10694_w.pct | target | numeric | w.pct | n=102, missing=0, range 1.4–3.7, mean 2.539 ± 0.5954 |
| cec_usda.a723_cmolc.kg | target | numeric | cmolc.kg | n=102, missing=0, range 3.75–14.89, mean 8 ± 2.594 |
| ph.cacl2_iso.10390_index | target | numeric | index | n=102, missing=0, range 4.6–6.3, mean 5.325 ± 0.4418 |
| p.ext_brazil.ier_mg.kg | target | numeric | mg.kg | n=102, missing=0, range 4–104, mean 21.46 ± 14.46 |
| k.ext_brazil.ier_cmolc.kg | target | numeric | cmolc.kg | n=102, missing=0, range 0.09–1.03, mean 0.3393 ± 0.2399 |
| ca.ext_brazil.ier_cmolc.kg | target | numeric | cmolc.kg | n=102, missing=0, range 0.8–7.8, mean 3.49 ± 1.922 |
| mg.ext_brazil.ier_cmolc.kg | target | numeric | cmolc.kg | n=102, missing=0, range 0.3–5.4, mean 1.787 ± 1.26 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- OSSL v1.3 — LF_BRA — kind `url`, access `open`, license *Not specified.*: `https://docs.soilspectroscopy.org/datasets/LF_BRA.html`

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
- **Processing hash:** `3bfa16a491d439f9b6fa2993980473c8825c401c5c2c341daa50cc6004593807` | **metadata hash:** `70afde474cf840bde7e522d6ba15726720bd0c515b17e5642836da9d0149aed3`
