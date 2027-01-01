# Datasheet — USGS cores and mine tailings

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Geology and minerals
- **Description:** NIR · Geology and minerals. 9 spectral block(s) in the reviewed conversion of S0400. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0400, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; *Not specified.* sample(s), 125 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | nine-mine-sites-data/catahoula-felder-11spectra.csv | *Not specified.* | NIR | 350–2500 nm | 11 | 2151 |
| X2 | nine-mine-sites-data/goliad-mount-lucas-10spectra.csv | *Not specified.* | NIR | 350–2500 nm | 10 | 2151 |
| X3 | nine-mine-sites-data/jackson-esse-spoonamore-pt1-22spectra.csv | *Not specified.* | NIR | 350–2500 nm | 22 | 2151 |
| X4 | nine-mine-sites-data/jackson-esse-spoonamore-pt2-21spectra.csv | *Not specified.* | NIR | 350–2500 nm | 21 | 2151 |
| X5 | nine-mine-sites-data/jackson-PN-KN-Rosen-Barg-5spectra.csv | *Not specified.* | NIR | 350–2500 nm | 5 | 2151 |
| X6 | nine-mine-sites-data/jackson-winerich-14spectra.csv | *Not specified.* | NIR | 350–2500 nm | 14 | 2151 |
| X7 | nine-mine-sites-data/jackson-wright-mccrady-8spectra.csv | *Not specified.* | NIR | 350–2500 nm | 8 | 2151 |
| X8 | nine-mine-sites-data/oakcata-felder-22spectra.csv | *Not specified.* | NIR | 350–2500 nm | 22 | 2151 |
| X9 | nine-mine-sites-data/oakville-felder-12spectra.csv | *Not specified.* | NIR | 350–2500 nm | 12 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| column | metadata | text | *Not specified.* | *Not specified.* |
| site_file | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- USGS cores and mine tailings — kind `url`, access `manual`, license *Not specified.*: `https://doi.org/10.5066/p9zhh7ws`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The source review covers a subset of the original material.
- **Curated views:** *Not specified.*. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** *Not specified.*
- **Access policy:** Consult the original provider for its terms. The local conversion is restricted.

### Related publications

- *No related publication.*

## Distribution

- **License:** LicenseRef-LocalOnly
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** No redistribution grant for the assembled material.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `*Not specified.*`
- **Processing hash:** `5fb3a7c6dc87fb5bbacf350db08427710dccecee79f04ca31d4f7823d4bcd0ce` | **metadata hash:** `c089305098804993c2e4264171c55db0e5adc74d33a447160c4d46258c254a94`
