# Datasheet — ATR-FTIR spectra of fermented coffee silverskin

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** The 420 spectra and wet-basis moisture values are unchanged between releases 3 and 5. Cultivars and fermentation settings follow the revised workbook.
- **Keywords:** Food & beverages, MIR
- **Contributor:** Gentil Andres Collazos-Escobar; Anyi Lorena Ramón Ossa; Maria Elena Medina Orjuela; Andrés F. Bahamón-Monje; Nelson Gutierrez Guzman

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 420 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Coffee silverskin ATR-FTIR | *Not specified.* | MIR | 648.6–3999 none | 420 | 900 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Treatment | metadata | categorical | *Not specified.* | n=420, missing=0, classes=36, top SD-Caturra-T(25ºC)-F(24h) (×20) |
| Washed | metadata | categorical | *Not specified.* | n=420, missing=0, classes=2, top 0 (×210) |
| Semi-dry | metadata | categorical | *Not specified.* | n=420, missing=0, classes=2, top 1 (×210) |
| Caturra | metadata | categorical | *Not specified.* | n=420, missing=0, classes=2, top 0 (×270) |
| Colombia | metadata | categorical | *Not specified.* | n=420, missing=0, classes=2, top 0 (×280) |
| Castillo | metadata | categorical | *Not specified.* | n=420, missing=0, classes=2, top 0 (×290) |
| ED | metadata | categorical | *Not specified.* | n=420, missing=0, classes=2, top 0 (×360) |
| T(15ºC) | metadata | categorical | *Not specified.* | n=420, missing=0, classes=2, top 0 (×300) |
| T(25ºC) | metadata | categorical | *Not specified.* | n=420, missing=0, classes=2, top 0 (×300) |
| T(35ºC) | metadata | categorical | *Not specified.* | n=420, missing=0, classes=2, top 0 (×300) |
| F(12h) | metadata | categorical | *Not specified.* | n=420, missing=0, classes=2, top 0 (×300) |
| F(24h) | metadata | categorical | *Not specified.* | n=420, missing=0, classes=2, top 0 (×240) |
| F(48h) | metadata | categorical | *Not specified.* | n=420, missing=0, classes=2, top 0 (×300) |
| moisture_wet_basis | target | numeric | % | n=420, missing=0, range 3.892–6.2, mean 5.33 ± 0.4817 |
| workbook_row | metadata | categorical | *Not specified.* | n=420, missing=0, classes=420, top 10 (×1) |
| coffee_process | target | categorical | *Not specified.* | n=420, missing=0, classes=2, top Semi-dry (×210) |
| coffee_cultivar | target | categorical | *Not specified.* | n=420, missing=0, classes=3, top Castillo (×140) |
| fermentation_temperature | target | numeric | °C | n=420, missing=60, range 20–32, mean 25.67 ± 4.928 |
| fermentation_duration | target | numeric | h | n=420, missing=0, range 12–48, mean 27.43 ± 13.94 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Cultivar from release 5 indicators verified against Treatment. Ten contradictory labels in release 3 are resolved in both releases 4 and 5. Washed or semi-dry treatment from mutually exclusive indicators checked against Treatment. Nominal fermentation duration in hours from the F indicators and Treatment. Nominal setpoint in release 5. Settings of 20, 25 and 32 degrees Celsius replace the earlier 15, 25 and 35. ED rows have no numeric temperature. Reported wet-basis moisture percentage in column N of data, repeated across spectral readings.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Exploratory modeling of the influence of coffee fermentation on silverskin spectral fingerprints using Fourier-Transform Infrared spectral data and R-based statistical tools — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/zk545wdcz2/files/734c44d9-1aaa-43bc-9280-97c949cccd7a/file_downloaded`
- Exploratory modeling of the influence of coffee fermentation on silverskin spectral fingerprints using Fourier-Transform Infrared spectral data and R-based statistical tools — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/zk545wdcz2/files/1d27fc57-8128-447e-bf19-2763e77d9735/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Original indicators in metadata preserve edition 3. Use the corrected labels from edition 5 for cultivar and temperature. The companion R script uses older settings. Temperatures are nominal and missing for ED. The exported axis and signal units are unspecified. Keep repeated treatments grouped. Keep source codes and label-related fields out of predictors.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 4 fields, Y: 2 fields, passport: 13 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Gentil Andres Collazos-Escobar; Anyi Lorena Ramón Ossa; Maria Elena Medina Orjuela; Andrés F. Bahamón-Monje; Nelson Gutierrez Guzman (2026). Exploratory modeling of the influence of coffee fermentation on silverskin spectral fingerprints using Fourier-Transform Infrared spectral data and R-based statistical tools. Version 3. https://doi.org/10.17632/zk545wdcz2.3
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
- **Content hash:** `0e65ee59821674a6c0d5b9639e78cc8768fd632d8123a5f38ccd83f839ca75de`
- **Processing hash:** `c02c887f04b88ff9c054466cde017feaf0667155c0eede9d77477b8b93e9cbad` | **metadata hash:** `a46861428808d636af4bcd04b4a055ef2434a61e4debad3afddd955cb11a9541`
