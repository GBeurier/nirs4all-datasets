# Datasheet — MetabEAU single Syrah berry powders and laboratory composition

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Food & beverages
- **Description:** Year and sample_ID identify 153 freeze-dried berries. Spectra and HPLC concentrations occur in the same row. The protocol reports glucose and fructose in mM and tartaric and malic acids in mEq. All eleven expert stages and the original selection flag are retained.
- **Keywords:** Food & beverages, VSWIR
- **Contributor:** Tavernier, Flora

## Composition

- **Alignment:** sample level; 153 sample(s), 153 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Syrah single berries | LabSpec 2500 | VSWIR | 350–2500 nm | 153 | 2151 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| ID | metadata | categorical | *Not specified.* | n=153, missing=0, classes=153, top Cl10B37_101 (×1) |
| sample | metadata | categorical | *Not specified.* | n=153, missing=0, classes=153, top 101_2019 (×1) |
| berry | metadata | categorical | *Not specified.* | n=153, missing=0, classes=152, top Cl 12 B05 (×2) |
| berry_sample_code | metadata | identifier | *Not specified.* | *Not specified.* |
| year | metadata | categorical | *Not specified.* | n=153, missing=0, classes=2, top 2019 (×77) |
| daf | metadata | categorical | *Not specified.* | n=153, missing=0, classes=33, top 21 (×9) |
| expert_stage | metadata | categorical | *Not specified.* | n=153, missing=0, classes=11, top G3 (×28) |
| selection | metadata | categorical | *Not specified.* | n=153, missing=0, classes=2, top Y (×125) |
| rna | metadata | categorical | *Not specified.* | n=153, missing=0, classes=2, top N (×147) |
| berry_volume | metadata | numeric | *Not specified.* | n=153, missing=8, range 0.08–5.07, mean 1.667 ± 1.146 |
| hplc_glucose | target | numeric | mM | n=153, missing=0, range 13.8–714.1, mean 212.5 ± 232.4 |
| hplc_fructose | target | numeric | mM | n=153, missing=0, range 10.5–617.8, mean 162 ± 210.3 |
| hplc_tartaric | target | numeric | mEq | n=153, missing=0, range 79.3–260.3, mean 167.3 ± 56.92 |
| hplc_malic | target | numeric | mEq | n=153, missing=0, range 36.6–374.6, mean 200.1 ± 103.1 |
| hplc_shikimic | metadata | numeric | *Not specified.* | n=153, missing=0, range 0.2–5706, mean 1488 ± 1620 |
| hplc_sum_GF | metadata | numeric | *Not specified.* | n=153, missing=0, range 28.3–1332, mean 374.5 ± 442.5 |
| hplc_ratio_MT | metadata | numeric | *Not specified.* | n=153, missing=0, range 0.2–3.1, mean 1.245 ± 0.6922 |
| hplc_ratio_GF | metadata | numeric | *Not specified.* | n=153, missing=0, range 0.9121–4.768, mean 2.242 ± 1.027 |
| hplc_K | metadata | numeric | *Not specified.* | n=153, missing=0, range 20.28–70.03, mean 39.46 ± 11.89 |
| berry_volume_raw | metadata | categorical | *Not specified.* | n=153, missing=0, classes=111, top NA (×8) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** HPLC on individual berries. Units follow the associated Syrah sampling protocol (Savoi et al., doi:10.1093/jxb/erae502). No conversion of acid equivalents. The 125 selected metabolomics specimens form a subset.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- MetabEAU-VisNIRS_data_for_metabolomic_clock_single_berry — kind `url`, access `open`, license etalab-2.0: `https://entrepot.recherche.data.gouv.fr/api/access/datafile/568917?format=original`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Stages G1 to L4 occur only in 2019 and L5 to Sh11 only in 2018. Stage, sums and ratios depend on measured composition. The shikimic acid scale changes sharply between years. The exported signal convention is unresolved.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 12 fields, Y: 4 fields, passport: 2 fields, measurements: 3 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Tavernier, Flora, Recherche Data Gouv. Updated 2024-11-26. https://doi.org/10.57745/NX5RBR v2.0. File https://doi.org/10.57745/I2TZKG
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *No related publication.*

## Distribution

- **License:** etalab-2.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under etalab-2.0. https://raw.githubusercontent.com/etalab/Licence-Ouverte/master/LO.md
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `f614fe95f37b4ec80019714670274fae369b2a5302a273b337d135e7f176313a`
- **Processing hash:** `895bbba3dbfdcd842b0afcb38c9748a0d7595a26ca64c9799f67ca4e8c65c565` | **metadata hash:** `283d85879968e503d2de6233e1f583f6eec20bb7a46a2eeedf12dc665e3af970`
