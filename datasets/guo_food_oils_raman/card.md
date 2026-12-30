# Datasheet — Raman spectra of edible oils

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Oil-only deposit component, with 560 native Raman spectra. The associated report describes a Bruker MultiRAM system with a 1064 nm laser.
- **Keywords:** Food & beverages, Raman
- **Contributor:** Leibniz Institute of Photonic Technology; Guo, Shuxia

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 560 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Oil Raman spectra | MultiRAM | Raman | 353–3098 cm-1 | 560 | 916 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| source_row | metadata | categorical | *Not specified.* | n=560, missing=0, classes=560, top 10 (×1) |
| oil_type | target | categorical | *Not specified.* | n=560, missing=0, classes=8, top olive (×70) |
| oil_batch | metadata | categorical | *Not specified.* | n=560, missing=0, classes=7, top batch_0 (×80) |
| oil_partition | metadata | categorical | *Not specified.* | n=560, missing=0, classes=2, top train (×320) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Oil_data/metadata.csv labels, aligned to spec.csv in author-defined row order and checked against batch and partition counts.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Raman spectral datasets from Single bacterial cells and different oil. — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/15279321/files/Oil_data.zip?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The authors use the same permutation on both files. This is row-order evidence without shared measurement keys. Keep batches grouped and the native partition unapplied. Negative processed values retained. Keep source codes and label-related fields out of predictors.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 1 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Leibniz Institute of Photonic Technology; Guo, Shuxia (2025). Raman spectral datasets from Single bacterial cells and different oil. Version v1. https://doi.org/10.5281/zenodo.15279321
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1021/acs.analchem.4c02329](https://doi.org/10.1021/acs.analchem.4c02329)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `d31c0a0a2b5dcbdb297d2b514b31d00ca6615669884a493a95312a1119503821`
- **Processing hash:** `4ff4934d28958a529c42f22c26e123cfdd80eb9eb6d0ac6e65fe9223829ca8e0` | **metadata hash:** `145ca70b9f0499521330bfb5797eb1617158c31642f0939c5cfeb3a6e84a959a`
