# Datasheet — Synthetic volcanic glasses by particle size

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Geology & planetary materials
- **Description:** Five parent glasses, each with four sieve fractions. The SEM composition table is keyed to the parent via code and material name. Preserve oxide percentages at glass level and mask n.d.
- **Keywords:** Geology & planetary materials, MIR
- **Contributor:** Morlok, Andreas; Burghardt, Oliver; Klemme, Stephan; Weber, Iris; Reitze, Maximilian Paul; Hiesinger, Harald

## Composition

- **Alignment:** sample level; 5 sample(s), 20 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 4–4 (mean 4).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | diffuse | VERTEX 70V | MIR | 555.6–5001 cm-1 | 20 | 2073 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| glass | target | categorical | *Not specified.* | n=20, missing=0, classes=5, top Tholeiitic Basalt (×4) |
| fraction_um | target | categorical | *Not specified.* | n=20, missing=0, classes=4, top 0-25 (×5) |
| temperature_c | metadata | numeric | *Not specified.* | n=20, missing=0, range 23–24, mean 23.4 ± 0.5026 |
| c2o3_reported | metadata | categorical | *Not specified.* | n=20, missing=0, classes=2, top n.d. (×16) |
| na2o | target | numeric | wt.% | n=20, missing=0, range 0.4–3.5, mean 1.54 ± 1.083 |
| mgo | target | numeric | wt.% | n=20, missing=0, range 9.6–30.7, mean 18.16 ± 7.564 |
| al2o3 | target | numeric | wt.% | n=20, missing=0, range 7.5–13.4, mean 10.84 ± 1.955 |
| sio2 | target | numeric | wt.% | n=20, missing=0, range 45.5–57, mean 50.86 ± 5.277 |
| p2o5 | target | numeric | wt.% | n=20, missing=8, range 0.1–0.6, mean 0.2667 ± 0.2462 |
| k2o | target | numeric | wt.% | n=20, missing=0, range 0.1–1.7, mean 0.52 ± 0.6237 |
| cao | target | numeric | wt.% | n=20, missing=0, range 2.6–9.3, mean 6.88 ± 2.608 |
| tio2 | target | numeric | wt.% | n=20, missing=0, range 0.1–3.3, mean 0.94 ± 1.227 |
| mno | metadata | numeric | *Not specified.* | n=20, missing=8, range 0.1–0.1, mean 0.1 ± 1.449e-17 |
| feo | target | numeric | wt.% | n=20, missing=0, range 6.1–12.7, mean 10 ± 2.422 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Five parent glasses, each with four sieve fractions. The SEM composition table is keyed to the parent via code and material name. Preserve oxide percentages at glass level and mask n.d.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/674_Tholeiitic%20Basalt_0-25_24_20e%2B02_i20.txt?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/674_Tholeiitic%20Basalt_125-250_24_20e%2B02_i20.txt?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/674_Tholeiitic%20Basalt_25-63_24_20e%2B02_i20.txt?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/674_Tholeiitic%20Basalt_63-125_24_20e%2B02_i20.txt?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/674_Tholeiitic%20Basalt_SEM.xlsx?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/675_Komatiite%20Mg-rich_0-25_23_20e%2B02_i20.txt?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/675_Komatiite%20Mg-rich_125-250_23_20e%2B02_i20.txt?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/675_Komatiite%20Mg-rich_25-63_23_20e%2B02_i20.txt?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/675_Komatiite%20Mg-rich_63-125_23_20e%2B02_i20.txt?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/675_Komatiite%20Mg-rich_SEM.xlsx?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/676_Boninite%20variation_0-25_23_20e%2B02_i20.txt?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/676_Boninite%20variation_125-250_23_20e%2B02_i20.txt?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/676_Boninite%20variation_25-63_23_20e%2B02_i20.txt?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/676_Boninite%20variation_63-125_23_20e%2B02_i20.txt?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/676_Boninite%20variation_SEM.xlsx?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/677_Boninite_0-25_23_20e%2B02_i20.txt?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/677_Boninite_125-250_23_20e%2B02_i20.txt?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/677_Boninite_25-63_23_20e%2B02_i20.txt?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/677_Boninite_63-125_23_20e%2B02_i20.txt?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/677_Boninite_SEM.xlsx?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/678_Komatiite_0-25_24_20e%2B02_i20.txt?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/678_Komatiite_125-250_24_20e%2B02_i20.txt?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/678_Komatiite_25-63_24_20e%2B02_i20.txt?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/678_Komatiite_63-125_24_20e%2B02_i20.txt?download=1`
- Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18632810/files/678_Komatiite_SEM.xlsx?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Do not count fractions as independent chemistry. The ambiguous C2O3 header is kept verbatim as metadata. SO3 and NiO are entirely n.d.
- **Curated views:** M: 3 fields, Y: 10 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Morlok, Andreas; Burghardt, Oliver; Klemme, Stephan; Weber, Iris; Reitze, Maximilian Paul; Hiesinger, Harald (2026). Mid-Infrared Spectroscopy Dataset of Glass with Tholeiitic, Boninitic, and Komatiitic Compositions. Version v1. https://doi.org/10.5281/zenodo.18632810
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
- **Content hash:** `045a2e22067a6acfe7a7bc7dc9a3c70f0f9d5eb86394099d8199a5ef996c4a40`
- **Processing hash:** `94bf81206baa01261cb727aad9cecfb362b30e83e6059f5db46ad84188143255` | **metadata hash:** `acaf93ed5cffd60379052901debb727d2648b25423b97e7214b41ba059a96d07`
