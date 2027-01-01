# Datasheet — LOPEX93 leaves — optical spectra

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** ecosis
- **Description:** EcoSIS Leaf Optical Properties Experiment database (LOPEX93). Origin database composed from 3 standardized v2.0 leaves: 1 spectral source(s), 3 declared target(s). Auto-generated from dataset_card.json (verify before publication).
- **Keywords:** nir, v2, ecosis
- **Contributor:** Leaf Optical Properties Experiment Database (LOPEX93)

## Composition

- **Alignment:** sample level; 330 sample(s), 330 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Lopex1993_Reflectance__Lopex_Refl | *Not specified.* | NIR | 400–2500 nm | 330 | 2101 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Equivalent_Water_Thickness_g_cm2 | target | numeric | *Not specified.* | n=330, missing=0, range 0.0002927–0.05249, mean 0.01113 ± 0.006979 |
| Leaf_mass_per_area_g_cm2 | target | numeric | *Not specified.* | n=330, missing=0, range 0.001707–0.01573, mean 0.005296 ± 0.002473 |
| Nitrogen_pct_DW | target | numeric | *Not specified.* | n=330, missing=0, range -999–6, mean -72.79 ± 265.6 |
| SpectralRep | metadata | numeric | *Not specified.* | n=330, missing=0, range 1–1, mean 1 ± 0 |
| Refl_file | metadata | categorical | *Not specified.* | n=330, missing=0, classes=330, top lo93r0001.txt (×1) |
| Measurement_type | metadata | categorical | *Not specified.* | n=330, missing=0, classes=1, top reflectance (×330) |
| English Name | metadata | categorical | *Not specified.* | n=330, missing=0, classes=46, top Corn (×30) |
| Latin Name | metadata | categorical | *Not specified.* | n=330, missing=0, classes=46, top Zea mays L. (×30) |
| Plant Type | metadata | categorical | *Not specified.* | n=330, missing=0, classes=2, top 2 (×250) |
| Structure parameter | metadata | numeric | *Not specified.* | n=330, missing=0, range -999–3, mean -28.65 ± 171.8 |
| Chlorophyll_a (µg/cm²) | metadata | numeric | *Not specified.* | n=330, missing=0, range -999–77.6, mean 4.485 ± 178.1 |
| Chlorophyll_b (µg/cm²) | metadata | numeric | *Not specified.* | n=330, missing=0, range -999–23.28, mean -19.18 ± 173.5 |
| Chlorophyll_a+b (µg/cm²) | metadata | numeric | *Not specified.* | n=330, missing=0, range -999–98.8, mean 15.57 ± 180.4 |
| Carotenoid (µg/cm²) | metadata | numeric | *Not specified.* | n=330, missing=0, range -999–28.35, mean -20.28 ± 173.3 |
| Anthocyanin | metadata | numeric | *Not specified.* | n=330, missing=0, range -999–-999, mean -999 ± 0 |
| Equivalent Water Thickness (g/cm²) | metadata | numeric | *Not specified.* | n=330, missing=0, range 0.0002927–0.05249, mean 0.01113 ± 0.006979 |
| Leaf mass per area (g/cm²) | metadata | numeric | *Not specified.* | n=330, missing=0, range 0.001707–0.01573, mean 0.005296 ± 0.002473 |
| Fresh Weight (g) | metadata | numeric | *Not specified.* | n=330, missing=0, range 0.0125–0.24, mean 0.06971 ± 0.03392 |
| Dry Weight (g) | metadata | numeric | *Not specified.* | n=330, missing=0, range 0.007–0.0645, mean 0.0224 ± 0.01068 |
| Leaf Area (cm²) | metadata | numeric | *Not specified.* | n=330, missing=0, range 2.6–9.1, mean 4.26 ± 0.6614 |
| Leaf Thickness (µm) | metadata | numeric | *Not specified.* | n=330, missing=0, range 70–968, mean 191.2 ± 113.7 |
| Carbon (% DW) | metadata | numeric | *Not specified.* | n=330, missing=0, range -999–51.09, mean -32.8 ± 277.1 |
| Hydrogen (% DW) | metadata | numeric | *Not specified.* | n=330, missing=0, range -999–7.74, mean -69.87 ± 266.4 |
| Oxygen (% DW) | metadata | numeric | *Not specified.* | n=330, missing=0, range -999–43.88, mean -39.99 ± 275 |
| Nitrogen (% DW) | metadata | numeric | *Not specified.* | n=330, missing=0, range -999–6, mean -72.79 ± 265.6 |
| Protein_1 (% DW) | metadata | numeric | *Not specified.* | n=330, missing=0, range 7.37–35.85, mean 19.95 ± 7.481 |
| Protein_2 (% DW) | metadata | numeric | *Not specified.* | n=330, missing=0, range 7.08–36.76, mean 19.6 ± 7.056 |
| Cellulose_1 (% DW) | metadata | numeric | *Not specified.* | n=330, missing=0, range 2.1–29.6, mean 16.2 ± 6.209 |
| Cellulose_2 (% DW) | metadata | numeric | *Not specified.* | n=330, missing=0, range 9.06–37.17, mean 19.97 ± 6.575 |
| Lignin_1 (% DW) | metadata | numeric | *Not specified.* | n=330, missing=0, range 0.03–23.31, mean 7.309 ± 5.032 |
| Lignin_2 (% DW) | metadata | numeric | *Not specified.* | n=330, missing=0, range 1.09–27.48, mean 10.22 ± 6.456 |
| Starch_1 (% DW) | metadata | numeric | *Not specified.* | n=330, missing=0, range 0–9.42, mean 1.612 ± 2.157 |
| Starch_2 (% DW) | metadata | numeric | *Not specified.* | n=330, missing=0, range 0–9.99, mean 1.966 ± 2.124 |
| Edited Variable Name | metadata | categorical | *Not specified.* | n=330, missing=302, classes=28, top Sample_# (×1) |
| Original Variable Name | metadata | categorical | *Not specified.* | n=330, missing=302, classes=27, top C_star1 (×2) |
| Comments | metadata | categorical | *Not specified.* | n=330, missing=302, classes=28, top Number assigned to each sample in order to link reflectance and transmittance measurements (×1) |
| dataset | metadata | categorical | *Not specified.* | n=330, missing=0, classes=1, top EcoSIS (×330) |
| n_points_original | metadata | numeric | *Not specified.* | n=330, missing=0, range 2101–2101, mean 2101 ± 0 |
| dimensions | metadata | categorical | *Not specified.* | n=330, missing=0, classes=1, top 1D (×330) |
| axis_note | metadata | categorical | *Not specified.* | n=330, missing=0, classes=1, top wavelengths_as_provided_by_EcoSIS_resource (×330) |
| official_data_url | metadata | categorical | *Not specified.* | n=330, missing=0, classes=1, top https://data.ecosis.org/dataset/leaf-optical-properties-experiment-database--lopex93- (×330) |
| official_package_url | metadata | categorical | *Not specified.* | n=330, missing=0, classes=1, top https://ecosis.org/package/leaf-optical-properties-experiment-database--lopex93- (×330) |
| license | metadata | categorical | *Not specified.* | n=330, missing=0, classes=1, top Other (Open) (×330) |
| rights_status | metadata | categorical | *Not specified.* | n=330, missing=0, classes=1, top explicit_open (×330) |
| usage_scope | metadata | categorical | *Not specified.* | n=330, missing=0, classes=1, top public_reuse_possible (×330) |
| public_release_allowed | metadata | categorical | *Not specified.* | n=330, missing=0, classes=1, top True (×330) |
| notes | metadata | categorical | *Not specified.* | n=330, missing=0, classes=1, top Task-specific EcoSIS target not present in active parent Y table, wavelengths kept as provided by EcoSIS resource, no project interpolation. (×330) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** ok

### Origin sources (where the bytes live)

- *Not specified.* — kind `url`, access `open`, license *Not specified.*: `https://data.ecosis.org/dataset/leaf-optical-properties-experiment-database--lopex93-`
- *Not specified.* — kind `url`, access `open`, license *Not specified.*: `https://data.ecosis.org/api/3/action/package_show?id=leaf-optical-properties-experiment-database--lopex93-`
- *Not specified.* — kind `url`, access `open`, license *Not specified.*: `https://ecosis.org/package/leaf-optical-properties-experiment-database--lopex93-`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Curation identity contract: Sample identifier declared in M
- **Curated views:** M: 3 fields, Y: 3 fields, measurements: 20 fields, passport: 27 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Research and benchmarking.
- **Access policy:** Manual download / private-use-only per source.

### Related publications

- *No related publication.*

## Distribution

- **License:** LicenseRef-not-cleared
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** EcoSIS CKAN API package_show verified open license: Other (Open).
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.1.0 | **schema/protocol:** 2.0
- **Content hash:** `d862fb0b9ef4f505da4372ab2be7a4f024ebfb4a416908116cb7db5941a3225b`
- **Processing hash:** `9c29ae12d987cded2c7259b7110dfdee8c566ba30ee3a64c05b2001c8ec3ff91` | **metadata hash:** `ac18fefe7374ca1b4c9144b21a167519f2f415601ee4a2243cd34ea1b99ea401`
