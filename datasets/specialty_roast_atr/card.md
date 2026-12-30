# Datasheet — Roasted specialty coffee, ATR infrared spectra

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Roasted specialty coffee, ATR infrared spectra. Native measured series, with the original sampling retained.
- **Keywords:** Food & beverages, MIR
- **Contributor:** Gentil Andres Collazos-Escobar; Andrés Felipe Bahamón-Monje; Nelson Gutierrez Guzman

## Composition

- **Alignment:** sample level; 9 sample(s), 27 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 3–3 (mean 3).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Roasted | Cary 630 | MIR | 648.6–3999 cm-1 | 27 | 900 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| sample_number | metadata | categorical | *Not specified.* | n=27, missing=0, classes=9, top 1 (×3) |
| repeat_number | metadata | categorical | *Not specified.* | n=27, missing=0, classes=3, top 1 (×9) |
| sieve_um | metadata | categorical | *Not specified.* | n=27, missing=0, classes=1, top 250 (×27) |
| lot_moisture_wet_basis | target | numeric | % | n=27, missing=0, range 2.097–2.574, mean 2.301 ± 0.1811 |
| lot_moisture_dry_basis | target | numeric | % | n=27, missing=0, range 2.142–2.642, mean 2.355 ± 0.1899 |
| lot_water_activity | target | numeric | 1 | n=27, missing=0, range 0.1172–0.138, mean 0.1256 ± 0.006301 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Mean of three recorded dry-basis moisture percentages per roasted lot, checked against the wet-basis values. Mean wet-basis moisture for each roasted whole-bean lot from three oven assays at 105 °C, joined by Sample to the corresponding ground-coffee readings. Mean of three initial whole-bean water activity readings per roasted lot by vapor sorption analyzer, joined by Sample.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Statistical dataset on water sorption isotherms in roasted specialty coffee (Coffee arabica L.) — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/6dnw4dymkp/files/3235a984-6aa5-4b16-a545-20999506cd6e/file_downloaded`
- Statistical dataset on water sorption isotherms in roasted specialty coffee (Coffee arabica L.) — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/6dnw4dymkp/files/42aa501c-a0e4-4f02-b4ca-48575ab660ba/file_downloaded`
- Statistical dataset on water sorption isotherms in roasted specialty coffee (Coffee arabica L.) — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/6dnw4dymkp/files/65ebff69-b548-45ec-a1a1-a00d96839da5/file_downloaded`
- Statistical dataset on water sorption isotherms in roasted specialty coffee (Coffee arabica L.) — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/6dnw4dymkp/files/c7288186-0b2e-433c-9312-6f0df49be341/file_downloaded`
- Statistical dataset on water sorption isotherms in roasted specialty coffee (Coffee arabica L.) — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/6dnw4dymkp/files/d473abcb-9c6b-45fe-947d-7a4011fd848a/file_downloaded`
- Statistical dataset on water sorption isotherms in roasted specialty coffee (Coffee arabica L.) — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/6dnw4dymkp/files/d4e7da9a-81d6-44bc-ba95-5d34e8f351bd/file_downloaded`
- Statistical dataset on water sorption isotherms in roasted specialty coffee (Coffee arabica L.) — kind `url`, access `open`, license CC-BY-4.0: `https://data.mendeley.com/public-files/datasets/6dnw4dymkp/files/f1ddc51d-b551-42db-9311-5b5245ac5951/file_downloaded`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Ground and sieved to 250 micrometres for ATR. 25 profiles recur in the green and roasted coffee collection. Only nine independent lot keys. Laboratory and spectral replicates are unordered within each lot. Twenty-five profiles also occur in the green and roasted coffee collection. Keep source codes and label-related fields out of predictors.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 2 fields, Y: 3 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Gentil Andres Collazos-Escobar; Andrés Felipe Bahamón-Monje; Nelson Gutierrez Guzman (2025). Statistical dataset on water sorption isotherms in roasted specialty coffee (Coffee arabica L.). Version 2. https://doi.org/10.17632/6dnw4dymkp.2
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
- **Content hash:** `7f583561b8379061bc70a8b7ef1a5a42d081a0a4b930dcdbad30dc272631b769`
- **Processing hash:** `d67e4bec66aaeb8835db33af109e30e946e99c16dd9179bd022a0d1bffaa78b4` | **metadata hash:** `0caa0ba9ec7accf9097808854e5a27b7dbd31cbc39056aad6e256157457576c3`
