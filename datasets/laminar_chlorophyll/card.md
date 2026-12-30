# Datasheet — Leaf reflectance and assayed pigments

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plant ecology & vegetation
- **Description:** Laminar leaf survey and separate original floodplain validation with native contact-probe reflectance and meter readings.
- **Keywords:** Plant ecology & vegetation, VSWIR
- **Contributor:** Lhotáková, Zuzana; Neuwirthová, Eva; Hunt, Lena; Potůčková, Markéta; Červená, Lucie; Lukeš, Petr; Kupková, Lucie; Albrechtová, Jana

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 426 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | survey | FieldSpec 4 Wide-Res | VSWIR | 350–2500 nm | 193 | 2151 |
| X2 | validation | FieldSpec 4 Wide-Res | VSWIR | 350–2500 nm | 233 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Year | metadata | numeric | *Not specified.* | n=426, missing=0, range 2019–2019, mean 2019 ± 0 |
| DOY | metadata | numeric | *Not specified.* | n=426, missing=0, range 115–294, mean 222 ± 65.11 |
| Anatomy | metadata | categorical | *Not specified.* | n=426, missing=0, classes=1, top Laminar (×426) |
| Species | metadata | categorical | *Not specified.* | n=426, missing=0, classes=22, top Carpinus_betulus (×65) |
| leaf_type | metadata | categorical | *Not specified.* | n=426, missing=0, classes=3, top Mesomorphic (×345) |
| TotalChl_ugcm2 | target | numeric | µg/cm2 | n=426, missing=0, range 0.24–100.9, mean 34.36 ± 20.27 |
| CCMCFR | metadata | numeric | *Not specified.* | n=426, missing=2, range 0.41–1.853, mean 1.228 ± 0.319 |
| Dxvalues | metadata | numeric | *Not specified.* | n=426, missing=30, range 1.47–67.8, mean 30.2 ± 14.63 |
| SPADvalues | metadata | numeric | *Not specified.* | n=426, missing=4, range 0–86.2, mean 36.12 ± 16.83 |
| MSPQvalues | metadata | numeric | *Not specified.* | n=426, missing=114, range -1.87–78.78, mean 42.42 ± 18.76 |
| Exposition | metadata | categorical | *Not specified.* | n=426, missing=233, classes=1, top Shaded (×193) |
| needle_age | metadata | numeric | *Not specified.* | n=426, missing=426, range —, mean *Not specified.* ± *Not specified.* |
| Plot | metadata | categorical | *Not specified.* | n=426, missing=233, classes=2, top BG (×168) |
| taxon | metadata | categorical | *Not specified.* | n=426, missing=233, classes=18, top Hedera_helix (×21) |
| Leaf_Thickness_um | target | numeric | µm | n=426, missing=366, range 83.13–648.4, mean 186.9 ± 122 |
| Mesophyll_thickness_um | target | numeric | µm | n=426, missing=366, range 56.55–548.6, mean 142.3 ± 105.4 |
| Palisade_Parenchyma_um | target | numeric | µm | n=426, missing=366, range 21.14–208.9, mean 41.56 ± 29.48 |
| Spongy_Parenchyma_um | target | numeric | µm | n=426, missing=366, range 31.83–335.6, mean 98.44 ± 86.37 |
| Lower_Epidermis_um | target | numeric | µm | n=426, missing=366, range 8.023–32.64, mean 15.21 ± 6.203 |
| Upper_Epidermis_um | target | numeric | µm | n=426, missing=366, range 10.44–64.38, mean 26.8 ± 15.97 |
| LMA_gcm2 | target | numeric | g/cm2 | n=426, missing=233, range 0.001513–0.02049, mean 0.006205 ± 0.003289 |
| EWT_gcm2 | target | numeric | g/cm2 | n=426, missing=233, range 0.001425–0.02479, mean 0.01173 ± 0.004852 |
| Car_nmolcm2 | target | numeric | nmol/cm2 | n=426, missing=233, range 1.263–21.47, mean 8.432 ± 4.066 |
| TotalChl_nmolcm2 | metadata | numeric | *Not specified.* | n=426, missing=233, range 0.2659–112.5, mean 38.17 ± 24.92 |
| Anth_nmolcm2 | target | numeric | nmol/cm2 | n=426, missing=238, range 0.4676–154.1, mean 21.87 ± 23.37 |
| Anth_category | metadata | categorical | *Not specified.* | n=426, missing=238, classes=2, top LA (×115) |
| Mesophyll_area_fraction | target | numeric | 1 | n=426, missing=410, range 0.3691–0.764, mean 0.6036 ± 0.09295 |
| Non_photos_area_fraction | target | numeric | 1 | n=426, missing=410, range 0.236–0.6309, mean 0.3964 ± 0.09295 |
| Photo_NonPhoto_ratio | metadata | numeric | *Not specified.* | n=426, missing=410, range 0.5851–3.237, mean 1.657 ± 0.6452 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Laminar leaf survey and separate original floodplain validation with native contact-probe reflectance and meter readings.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Mind the leaf anatomy while taking ground truth with portable chlorophyll meters. — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14615430/files/01_2025Lhotakova_et_al_All%20leaves_LMA_PhotosTissues.txt?download=1`
- Mind the leaf anatomy while taking ground truth with portable chlorophyll meters. — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14615430/files/01_2025Lhotakova_et_al_All%20leaves_chlorophyll_meters.txt?download=1`
- Mind the leaf anatomy while taking ground truth with portable chlorophyll meters. — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14615430/files/01_2025Lhotakova_et_al_Floodplain_validation.txt?download=1`
- Mind the leaf anatomy while taking ground truth with portable chlorophyll meters. — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14615430/files/01_2025Lhotakova_et_al_Laminar_Chlm_anatomy.txt?download=1`
- Mind the leaf anatomy while taking ground truth with portable chlorophyll meters. — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14615430/files/01_2025Lhotakova_et_al_Laminar_Chlm_biophys.txt?download=1`
- Mind the leaf anatomy while taking ground truth with portable chlorophyll meters. — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14615430/files/02_2024Lhotakova_et_al_Laminar_LA_HA.txt?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Survey and floodplain validation are distinct. No leaf identifier shared across all ancillary tables. Meter indices are metadata. Two complementary tissue fractions for 16 leaves linked by year, day, taxon and leaf mass per area. Ratio is auxiliary.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 12 fields, Y: 13 fields, passport: 4 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Lhotáková, Zuzana; Neuwirthová, Eva; Hunt, Lena; Potůčková, Markéta; Červená, Lucie; Lukeš, Petr; Kupková, Lucie; Albrechtová, Jana (2025). Mind the leaf anatomy while taking ground truth with portable chlorophyll meters. Version v2. https://doi.org/10.5281/zenodo.14615430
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
- **Content hash:** `3dc616fad66d793e0e49f4cfdc172a437fc6dc2708b9b7834e697040dc143655`
- **Processing hash:** `5eba9e51eaf62fb9fffd01de4bc6a32b0fccda1c4648d4cc301e4f6a8b8df007` | **metadata hash:** `00c7f6482fe295188438cabfdfd6b0d678e80dd40802b2a07dd56a8dee1ef7cc`
