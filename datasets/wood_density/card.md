# Datasheet — Amazonian wood surfaces and log properties

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Fuels
- **Description:** Radial and transverse wood spectra by taxon and log, with wet-basis moisture and basic density where keys match.
- **Keywords:** Fuels, NIR
- **Contributor:** Michael Douglas Roque Lima; Paulo Trugilho; Lina Bufalino; Ananias Dias Júnior; Fernanda Ramalho; Thiago Protásio; Paulo Hein

## Composition

- **Alignment:** sample level; 72 sample(s), 1724 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 14–32 (mean 23.94).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | sphere | *Not specified.* | NIR | 3599–1.249e+04 cm-1 | 1724 | 2307 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| sequence | metadata | numeric | *Not specified.* | n=1724, missing=0, range 1–1724, mean 862.5 ± 497.8 |
| species | target | categorical | *Not specified.* | n=1724, missing=0, classes=12, top Dinizia excelsa (×144) |
| surface | metadata | categorical | *Not specified.* | n=1724, missing=0, classes=2, top Radial (×862) |
| route | metadata | categorical | *Not specified.* | n=1724, missing=0, classes=1, top Sphere (×1724) |
| log | metadata | numeric | *Not specified.* | n=1724, missing=0, range 1–6, mean 3.492 ± 1.7 |
| reference_species | metadata | categorical | *Not specified.* | n=1724, missing=104, classes=12, top D. excelsa (×144) |
| moisture_wet | target | numeric | % | n=1724, missing=120, range 20.64–45.91, mean 29.98 ± 6.494 |
| basic_density | target | numeric | g/cm3 | n=1724, missing=104, range 0.3355–0.938, mean 0.6977 ± 0.1898 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Radial and transverse wood spectra by taxon and log, with wet-basis moisture and basic density where keys match.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Near-infrared spectroscopy efficiency in classifying Amazonian wood wastes for bioenergy generation — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/ftmr7ryjrk/files/fcdd5429-357d-49f6-8faf-0b580218fd9e/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Repeated sides and scans by log. Some log labels have no matching reference. The species workbook repeats the same data. The charcoal series reuses wood density records.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 4 fields, Y: 3 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Michael Douglas Roque Lima; Paulo Trugilho; Lina Bufalino; Ananias Dias Júnior; Fernanda Ramalho; Thiago Protásio; Paulo Hein (2021). Near-infrared spectroscopy efficiency in classifying Amazonian wood wastes for bioenergy generation. Version 1. https://doi.org/10.17632/ftmr7ryjrk.1
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *No related publication.*

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `8e216545ae3b97ae88b4a856252461bcf99099eb0d609665f44759590e7c93ed`
- **Processing hash:** `603226e3eb47d3e85220dc0faa7e937401ffb0d4e9fead0d7a6b3643b1f6eac2` | **metadata hash:** `17246b332593ebce46a5229eecc5b5b2c84be3b51bcb5362ad40748cfefd863c`
