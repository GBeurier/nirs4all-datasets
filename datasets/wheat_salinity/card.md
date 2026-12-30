# Datasheet — Raman spectra of salt-treated wheat

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Agriculture
- **Description:** Leaf spectra for a commercial cultivar and two mutant lines.
- **Keywords:** Agriculture, Raman
- **Contributor:** Ayse SEN; Ibrahim KECOGLU; Muhammad AHMED; Ugur PARLATAN; Mehmet Burcin UNLU

## Composition

- **Alignment:** sample level; 4 sample(s), 53134 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 12659–15149 (mean 1.328e+04).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | raman | QE-Pro | Raman | 296–2043 cm-1 | 53134 | 1748 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| genotype | target | categorical | *Not specified.* | n=4, missing=0, classes=3, top COM (×2) |
| treatment | target | categorical | *Not specified.* | n=4, missing=0, classes=2, top 125mM (×3) |
| matrix | metadata | categorical | *Not specified.* | n=4, missing=0, classes=4, top COM (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Leaf spectra for a commercial cultivar and two mutant lines.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- DIFFERENTIATION OF ADVANCED GENERATION MUTANT WHEAT LINES: CONVENTIONAL TECHNIQUES VERSUS RAMAN SPECTROSCOPY — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/7644521/files/Data.mat?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Each treatment matrix lacks plant identifiers. Row counts do not measure biological replication.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 2 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Ayse SEN; Ibrahim KECOGLU; Muhammad AHMED; Ugur PARLATAN; Mehmet Burcin UNLU (2023). DIFFERENTIATION OF ADVANCED GENERATION MUTANT WHEAT LINES: CONVENTIONAL TECHNIQUES VERSUS RAMAN SPECTROSCOPY. Version v1. https://doi.org/10.5281/zenodo.7644521
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.3389/fpls.2023.1116876](https://doi.org/10.3389/fpls.2023.1116876)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `3785361b7525403dda675c74b6fcf6ac6aa54351d4e0c8fe5ec793b504b564d5`
- **Processing hash:** `a067221e8c429bbcdfdd63d2f1226f76ca6418f8acad068454ccc5f95c97da09` | **metadata hash:** `2257d811b2b38509ebdbb1ba3b44a7f73244a1dacd526d5d2fc94417486c5bc4`
