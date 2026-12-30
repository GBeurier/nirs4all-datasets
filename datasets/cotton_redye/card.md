# Datasheet — Underlying cotton colors and overlays

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Pharmaceutical & forensic
- **Description:** Cotton Raman exports for dyed and painted fabrics, including the shorter, scaled second view.
- **Keywords:** Pharmaceutical & forensic, Raman
- **Contributor:** Shannon Bober; Dmitry Kurouski

## Composition

- **Alignment:** sample level; 11 sample(s), 348 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 24–25 (mean 24.86).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | table_one | *Not specified.* | Raman | 350–2000 cm-1 | 200 | 1651 |
| X2 | table_two | *Not specified.* | Raman | 350–1799 cm-1 | 148 | 1450 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| underlying | target | categorical | *Not specified.* | n=11, missing=0, classes=3, top red (×7) |
| overlay | target | categorical | *Not specified.* | n=11, missing=0, classes=7, top behr_white (×3) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Cotton Raman exports for dyed and painted fabrics, including the shorter, scaled second view.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset for: Near-infrared excitation Raman analysis of Underlying colorants on redyed fabric — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18881215/files/Red_Underlying_Raw.csv?download=1`
- Dataset for: Near-infrared excitation Raman analysis of Underlying colorants on redyed fabric — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18881215/files/Table2Data_Raw.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Underlying colors are interpreted from class codes and file context. The 75 painted records occur in both tables on different scales.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 1 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Shannon Bober; Dmitry Kurouski (2026). Dataset for: Near-infrared excitation Raman analysis of Underlying colorants on redyed fabric. Version v1. https://doi.org/10.5281/zenodo.18881215
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1039/D3AY02252H](https://doi.org/10.1039/D3AY02252H)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `20a4741022ddcf01c65c2d3807623fa82f496a92bca4789a01041b0a1db26c69`
- **Processing hash:** `8a3b2d902151036757b298beb179c7a19fc368ad5b9e368a37af73dc7439e718` | **metadata hash:** `1af6d3d981fc980eb47c8547f67d19cba5e9dba8253b70f8bc265c441dbc10a1`
