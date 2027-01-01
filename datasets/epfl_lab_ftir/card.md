# Datasheet — Proof-of-Concept Dataset of Chemical Structures with NMR, IR and MS Spectra.

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry and biochemistry
- **Description:** MIR · Chemistry and biochemistry. 1 spectral block(s) in the reviewed conversion of S0424. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0424, MIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 3 sample(s), 3 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | ir | Spectrum Two IR | MIR | 650–4000 cm-1 | 3 | 3351 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| formula | metadata | categorical | *Not specified.* | n=3, missing=0, classes=3, — |
| molar_mass_g_mol | target | numeric | g/mol | n=3, missing=0, range —, mean *Not specified.* ± *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Proof-of-Concept Dataset of Chemical Structures with NMR, IR and MS Spectra. — kind `url`, access `open`, license *Not specified.*: `https://zenodo.org/records/16881130`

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
- **Processing hash:** `625f2bd7c65e777fb9d340f798ebcfe12262299cac21d8289f933729583b1ed3` | **metadata hash:** `a1126d290f8bff66b7feddaf16b8413c4519691f0c42eec696555ec9a3609104`
