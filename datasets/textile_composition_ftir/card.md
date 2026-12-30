# Datasheet — Textile fibre and blend FTIR

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Eight named single fibres and five nominal blends. Preserve the deposited composition strings, including spelling and blend proportions. Separate both native grids.
- **Keywords:** Polymers & manufactured materials, MIR
- **Contributor:** Slobodkina, Lyudmila; Sajdak, Marcin; Muzyka, Roksana; Sobek, Szymon; Werle, Sebastian; EL HYANI, HOUDA

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 13 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | ftir_1 | *Not specified.* | MIR | 399.7–4000 none | 6 | 7469 |
| X2 | ftir_2 | *Not specified.* | MIR | 399.9–4000 none | 7 | 14936 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| composition | target | categorical | *Not specified.* | n=13, missing=0, classes=13, top 58_polyester_42_wool (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Eight named single fibres and five nominal blends. Preserve the deposited composition strings, including spelling and blend proportions. Separate both native grids.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- FTIR of textile fibres — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18478872/files/58_polyester_42_wool.CSV?download=1`
- FTIR of textile fibres — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18478872/files/80_polyacryle_20_bamboo_fibre.CSV?download=1`
- FTIR of textile fibres — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18478872/files/90_polyamide_10_elastane.CSV?download=1`
- FTIR of textile fibres — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18478872/files/92_polyamide_8_elastane.CSV?download=1`
- FTIR of textile fibres — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18478872/files/95_polyamide_5_elastane.CSV?download=1`
- FTIR of textile fibres — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18478872/files/Cotton.CSV?download=1`
- FTIR of textile fibres — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18478872/files/Linen.CSV?download=1`
- FTIR of textile fibres — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18478872/files/Poliacryle.CSV?download=1`
- FTIR of textile fibres — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18478872/files/Polyamide.CSV?download=1`
- FTIR of textile fibres — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18478872/files/Polyester.CSV?download=1`
- FTIR of textile fibres — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18478872/files/Tencel.CSV?download=1`
- FTIR of textile fibres — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18478872/files/Viscose.CSV?download=1`
- FTIR of textile fibres — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18478872/files/Wool.CSV?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Names encode nominal materials. No independent assay, calibrated composition unit or signal convention is documented by the CSVs.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 1 fields, Y: 0 fields, passport: 0 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Slobodkina, Lyudmila; Sajdak, Marcin; Muzyka, Roksana; Sobek, Szymon; Werle, Sebastian; EL HYANI, HOUDA (2026). FTIR of textile fibres. Version v1. https://doi.org/10.5281/zenodo.18478872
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
- **Content hash:** `1715f2fa5389da99781f501f0e46f2adf42072b03c0716777ff587bd48196c16`
- **Processing hash:** `a5f3dbcfbd50d3239797bb3437aaf058c30e0ef0ca5fe51ebafea447dc3c62d2` | **metadata hash:** `76af9df8530f52545c830004eccd5056094a7a7085afac99714df3779ebb25de`
