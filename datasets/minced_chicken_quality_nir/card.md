# Datasheet — Quality of minced chicken breast fillets

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Reference columns on the same row as the minced fillet spectrum. Four quality labels use the legend at the foot of the table.
- **Keywords:** Food & beverages, NIR
- **Contributor:** Barbon Junior, Sylvio; Costa Barbon, Ana Paula Ayub da; Mantovani, Rafael Gomes; Barbin, Douglas Fernandes

## Composition

- **Alignment:** sample level; 156 sample(s), 158 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–2 (mean 1.013).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Minced fillets | FOSS XDS | NIR | 400–2498 nm | 158 | 1050 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| ph | target | numeric | *Not specified.* | n=156, missing=0, range 5.62–6.43, mean 5.951 ± 0.1564 |
| lightness | target | numeric | *Not specified.* | n=156, missing=0, range 43.53–67.53, mean 57.27 ± 6.458 |
| quality | target | categorical | *Not specified.* | n=156, missing=0, classes=4, top pale (×84) |
| redness | target | numeric | *Not specified.* | n=156, missing=0, range -1.377–7.6, mean 1.329 ± 1.323 |
| yellowness | target | numeric | *Not specified.* | n=156, missing=0, range -2.64–14.66, mean 4.484 ± 4.787 |
| ratio | metadata | numeric | *Not specified.* | n=156, missing=0, range -18.97–12.68, mean 0.2135 ± 2.579 |
| whc | target | numeric | *Not specified.* | n=156, missing=0, range 57.9–77.44, mean 66.07 ± 4.387 |
| texture | target | numeric | *Not specified.* | n=156, missing=0, range 6.883–24.57, mean 12.01 ± 2.839 |
| chroma | metadata | numeric | *Not specified.* | n=156, missing=0, range 0.0922–14.73, mean 5.33 ± 4.254 |
| hue | metadata | numeric | *Not specified.* | n=156, missing=0, range -1.534–1.56, mean 0.6731 ± 0.9519 |
| fillet_code | metadata | categorical | *Not specified.* | n=156, missing=0, classes=156, top 9 (×1) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Reference columns on the same row as the minced fillet spectrum. Four quality labels use the legend at the foot of the table.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Near-infrared spectral data and physicochemical attributes for chicken meat quality classification — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/22772884/files/Dados%20spectra%20frango.xlsx?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The codes 48 and 87 recur. Quality is a source classification potentially derived from measured attributes. Avoid treating the class and colour summaries as independent assays.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 4 fields, Y: 7 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Barbon Junior, Sylvio; Costa Barbon, Ana Paula Ayub da; Mantovani, Rafael Gomes; Barbin, Douglas Fernandes (2026). Near-infrared spectral data and physicochemical attributes for chicken meat quality classification. Version 1.0.0. https://doi.org/10.5281/zenodo.22772884
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.1155/2018/8949741](https://doi.org/10.1155/2018/8949741)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `523047be115d75ed1fe24cfc2c3ad6f56359b90610f1a432be05379be532f095`
- **Processing hash:** `e0e6f84895b5a56ebe5b94983ce371b62c39cf4d7983adf0a5de072aeaa2eba1` | **metadata hash:** `431494c9f619bbe41dc9bbfcfe9a9c9aa627eba956c76f0950489160cc99fe6c`
