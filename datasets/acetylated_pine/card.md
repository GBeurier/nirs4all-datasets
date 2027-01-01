# Datasheet — Acetylation of Never-Dried Wood via Diffusion-Driven Solvent Exchange

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plants and forests
- **Description:** MIR + Raman · Plants and forests. 4 spectral block(s) in the reviewed conversion of S0406. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0406, MIR, Raman
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 20 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | wood_3601 | Spectrum Two | MIR | 400–4000 cm-1 | 4 | 3601 |
| X2 | holocellulose_3551 | Spectrum Two | MIR | 450–4000 cm-1 | 4 | 3551 |
| X3 | raman_944 | inVia QONTOR | Raman | 300.6–3598 cm-1 | 8 | 944 |
| X4 | raman_763 | inVia QONTOR | Raman | 800.2–2000 cm-1 | 4 | 763 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| region | metadata | categorical | *Not specified.* | n=20, missing=0, classes=5, — |
| treatment | metadata | categorical | *Not specified.* | n=20, missing=0, classes=4, — |
| acetyl_mmol_g | target | numeric | mmol/g | n=20, missing=12, range 0.44–4.63, mean 2.766 ± 1.65 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Acetylation of Never-Dried Wood via Diffusion-Driven Solvent Exchange — kind `url`, access `open`, license *Not specified.*: `https://zenodo.org/records/20675391`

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
- **Processing hash:** `3854c5a4d1e7c58285c8f6b7653639bee7a2a1f77dce3aae072cc61ee8783db8` | **metadata hash:** `d838daf0104fae25da716811f5c861faff6215f7342d9bde96624e324e7fa8c2`
