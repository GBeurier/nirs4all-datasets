# Datasheet — Butter composition on four NIR instruments

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** One panel of 99 butters, matched on workbook ID across four devices. All 32 measurements survive. The n-6 to n-3 ratio has an ambiguous percent label and remains metadata. Fat by ether extraction, moisture by drying and fatty acids by GC-FID.
- **Keywords:** Food & beverages, NIR
- **Contributor:** Lorenzo Serva; Severino Segato; Paolo Berzaghi; Giulio Cozzi

## Composition

- **Alignment:** sample level; 99 sample(s), 396 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | DS2500 | DS2500 | NIR | 1102–1600 nm | 99 | 250 |
| X2 | Aurora | Aurora | NIR | 1102–1600 nm | 99 | 250 |
| X3 | ISC | ISC | NIR | 1102–1600 nm | 99 | 250 |
| X4 | JDSU | JDSU | NIR | 1102–1600 nm | 99 | 250 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| ID | metadata | categorical | *Not specified.* | n=99, missing=0, classes=99, top 24LA01380 (×1) |
| moisture | target | numeric | % | n=99, missing=0, range 11.1–21.47, mean 14.53 ± 1.846 |
| fat | target | numeric | % | n=99, missing=0, range 77.32–91.07, mean 85.77 ± 2.474 |
| c4_0 | target | numeric | % | n=99, missing=0, range 1.776–3.67, mean 2.953 ± 0.3178 |
| c6_0 | target | numeric | % | n=99, missing=0, range 1.209–2.464, mean 2.108 ± 0.1901 |
| c8_0 | target | numeric | % | n=99, missing=0, range 0.8067–1.33, mean 1.144 ± 0.09951 |
| c10_0 | target | numeric | % | n=99, missing=0, range 1.402–2.847, mean 2.456 ± 0.3032 |
| c12_0 | target | numeric | % | n=99, missing=0, range 1.606–3.436, mean 2.87 ± 0.3804 |
| c14_0 | target | numeric | % | n=99, missing=0, range 6.72–10.97, mean 9.637 ± 0.8427 |
| c14_1 | target | numeric | % | n=99, missing=0, range 0.4556–1.004, mean 0.8291 ± 0.08956 |
| c15_0 | target | numeric | % | n=99, missing=0, range 0.6162–1.042, mean 0.9325 ± 0.06885 |
| c16_0 | target | numeric | % | n=99, missing=0, range 19.96–31.17, mean 27.59 ± 2.181 |
| c16_1 | target | numeric | % | n=99, missing=0, range 1.088–1.545, mean 1.308 ± 0.11 |
| c17_0 | target | numeric | % | n=99, missing=0, range 0.4222–0.7493, mean 0.5318 ± 0.06303 |
| c17_1 | target | numeric | % | n=99, missing=0, range 0.1343–0.3347, mean 0.1893 ± 0.03554 |
| c18_0 | target | numeric | % | n=99, missing=0, range 7.03–10.68, mean 8.002 ± 0.674 |
| c18_1 | target | numeric | % | n=99, missing=0, range 14.64–23.6, mean 16.78 ± 1.587 |
| c18_1_t11 | target | numeric | % | n=99, missing=0, range 0.1918–4.368, mean 1.811 ± 0.7439 |
| c18_2_n6 | target | numeric | % | n=99, missing=0, range 0.1725–2.802, mean 1.943 ± 0.3589 |
| c18_2_c9_t11 | target | numeric | % | n=99, missing=0, range 0.1938–1.111, mean 0.406 ± 0.2152 |
| c18_3_n6 | target | numeric | % | n=99, missing=0, range 0–0.5166, mean 0.147 ± 0.08703 |
| c18_3_n3 | target | numeric | % | n=99, missing=0, range 0.1398–0.9633, mean 0.4529 ± 0.1441 |
| c20_0 | target | numeric | % | n=99, missing=0, range 0–0.1639, mean 0.09561 ± 0.03583 |
| c20_4_n6 | target | numeric | % | n=99, missing=0, range 0–0.2786, mean 0.1602 ± 0.03722 |
| sfa | target | numeric | % | n=99, missing=0, range 45.5–63.47, mean 58.32 ± 3.383 |
| mufa | target | numeric | % | n=99, missing=0, range 17.76–29.36, mean 20.91 ± 2.181 |
| pufa | target | numeric | % | n=99, missing=0, range 1.815–4.969, mean 3.12 ± 0.5763 |
| pufa_n6 | target | numeric | % | n=99, missing=0, range 0.9706–4.068, mean 2.655 ± 0.4994 |
| pufa_n3 | target | numeric | % | n=99, missing=0, range 0.1378–0.9638, mean 0.4648 ± 0.1506 |
| scfa | target | numeric | % | n=99, missing=0, range 6.717–9.959, mean 8.66 ± 0.6923 |
| cla | target | numeric | % | n=99, missing=0, range 0.1896–1.11, mean 0.4062 ± 0.2162 |
| n6 | target | numeric | % | n=99, missing=0, range 0.5175–3.233, mean 2.251 ± 0.3887 |
| ratio_n6_n3 | metadata | numeric | *Not specified.* | n=99, missing=0, range 0.9916–21.36, mean 5.228 ± 2.033 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** One panel of 99 butters, matched on workbook ID across four devices. All 32 measurements survive. The n-6 to n-3 ratio has an ambiguous percent label and remains metadata. Fat by ether extraction, moisture by drying and fatty acids by GC-FID.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Dataset including 99 spectra collected using four NIR instruments, together with butter quality parameters, for the evaluation of NIR performance. — kind `url`, access `open`, license CC-BY-4.0: `https://researchdata.cab.unipd.it/1890/1/Butter%20database.xlsx`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** The workbook labels percentages while the article reports fatty acids in g/kg of butter. No unit conversion. Some fat plus moisture sums exceed 100%.
- **Curated views:** M: 2 fields, Y: 31 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Lorenzo Serva; Severino Segato; Paolo Berzaghi; Giulio Cozzi (2026). Dataset including 99 spectra collected using four NIR instruments, together with butter quality parameters, for the evaluation of NIR performance. Version record 1890, file 1, metadata revision 2. https://doi.org/10.25430/researchdata.cab.unipd.it.00001890
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.3390/s26196110](https://doi.org/10.3390/s26196110)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `7959a13b132748803abe251c37b76cfa9cc779d6116bbfb8841d947b0e3e2757`
- **Processing hash:** `42ca6c887530f09382b3fd2794526921004f78da22327a36021c4fad5cd16ae8` | **metadata hash:** `7a593356713264f3c1b2ccb14aebe9776f87ddab2c4da55cb1c03caeeeada9c6`
