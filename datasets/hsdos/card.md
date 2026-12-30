# Datasheet — Hungarian Soil Degradation Observation System

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Soil science
- **Description:** Laboratory soil assays and visible to shortwave infrared reflectance.
- **Keywords:** Soil science, VSWIR
- **Contributor:** Mészáros, János; Zsófia, Kovács; László, Péter; Vass-Meyndt, Szilvia; Koós, Sándor; Pirkó, Béla; Szűcs-Vásárhelyi, Nóra; Bakacsi, Zsófia; Laborczi, Annamária; Balog, Kitti; Pásztor, László

## Composition

- **Alignment:** sample level; 5490 sample(s), 5490 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | visnir | FieldSpec 4 | VSWIR | 350–2500 nm | 5490 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| SAMPLE_TDR_ID | metadata | categorical | *Not specified.* | n=5490, missing=0, classes=5490, top 02010/06A/11-10-07/NIT/2 (×1) |
| SAMPLING_DATE | metadata | categorical | *Not specified.* | n=5490, missing=0, classes=114, top 2011-10-04 (×184) |
| NORTHING_EOV | metadata | numeric | *Not specified.* | n=5490, missing=0, range 4.774e+04–3.577e+05, mean 2.056e+05 ± 6.955e+04 |
| EASTING_EOV | metadata | numeric | *Not specified.* | n=5490, missing=0, range 4.401e+05–9.33e+05, mean 6.725e+05 ± 1.196e+05 |
| LON_WGS84 | metadata | numeric | *Not specified.* | n=5490, missing=0, range 16.29–22.84, mean 19.35 ± 1.582 |
| LAT_WGS84 | metadata | numeric | *Not specified.* | n=5490, missing=0, range 45.77–48.54, mean 47.18 ± 0.6223 |
| pH_KCl | target | numeric | *Not specified.* | n=5490, missing=0, range 4.18–9.93, mean 7.362 ± 0.851 |
| PLI | target | numeric | *Not specified.* | n=5490, missing=0, range 24–81, mean 42.68 ± 9.033 |
| SOM | target | numeric | % | n=5490, missing=0, range 0.1–8, mean 1.629 ± 0.9911 |
| CaCO3 | target | numeric | % | n=5490, missing=0, range 0–90, mean 7.806 ± 10.16 |
| TSC | target | numeric | % | n=5490, missing=0, range 0.02–0.51, mean 0.03964 ± 0.03716 |
| TN | target | numeric | mg/kg | n=5490, missing=0, range 0.5–491, mean 12.36 ± 16.32 |
| P2O5_AL | target | numeric | mg/kg | n=5490, missing=0, range 1.5–7900, mean 162.7 ± 297.3 |
| K2O_AL | target | numeric | mg/kg | n=5490, missing=0, range 5.1–3320, mean 197.1 ± 160.7 |
| PROFILE_LEVEL | metadata | numeric | *Not specified.* | n=5490, missing=0, range 1–3, mean 1.992 ± 0.8162 |
| profile_key | metadata | categorical | *Not specified.* | n=5490, missing=0, classes=1878, top 02010/08A/11-08-29/NIT (×3) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Laboratory soil assays and visible to shortwave infrared reflectance.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Vis-NIR Soil Spectral Library of the Hungarian Soil Degradation Observation System — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/13955229/files/HSDOS_SSL_ver1.1.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Group by profile and sampling area. The release tag differs from the internal CSV version.
- **Curated views:** M: 8 fields, Y: 8 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Mészáros, János; Zsófia, Kovács; László, Péter; Vass-Meyndt, Szilvia; Koós, Sándor; Pirkó, Béla; Szűcs-Vásárhelyi, Nóra; Bakacsi, Zsófia; Laborczi, Annamária; Balog, Kitti; Pásztor, László (2024). Vis-NIR Soil Spectral Library of the Hungarian Soil Degradation Observation System. Version v2. https://doi.org/10.5281/zenodo.13955229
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
- **Content hash:** `42b59ff1d64309dce7abb387f4c109bfaacb07d801959b0d9b0b1dd2144bafee`
- **Processing hash:** `c5cd96cae10b4bb84d86632f9ca7936528c4a0645717bfabab939766c537be0f` | **metadata hash:** `52d19398b87a0f05660004455d504bf67c68ab32119c18167e2dd96fd15595b1`
