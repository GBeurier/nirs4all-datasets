# Datasheet — Raman references and SERS series on gold decorated molybdenum disulfide

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Chemistry
- **Description:** Raman references and SERS series on gold decorated molybdenum disulfide. Native measured series, with the original sampling retained.
- **Keywords:** Chemistry, Raman
- **Contributor:** Zablon, Faith; Pathiraja, Gayani; Aravamudhan, Shyam; Dellinger, Kristen

## Composition

- **Alignment:** observation level; *Not specified.* sample(s), 29 observation(s) total; sample_id available: False.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | Raman_MoS2_MoS2@Au | WiTec Alpha300R | Raman | 200.5–800.6 cm-1 | 2 | 219 |
| X2 | Synthetic indistinguishable labels | WiTec Alpha300R | Raman | 700.1–1899 cm-1 | 10 | 775 |
| X3 | Cellular miR-210-3p_Cy3 | WiTec Alpha300R | Raman | 701.3–1899 cm-1 | 8 | 772 |
| X4 | Cellular miR-9-3p_Cy5.5 | WiTec Alpha300R | Raman | 700.1–1899 cm-1 | 7 | 775 |
| X5 | MoS2@Au_Cy3_Cy5.5 controls | WiTec Alpha300R | Raman | 701.2–1802 cm-1 | 2 | 438 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| series_name | metadata | categorical | *Not specified.* | n=29, missing=0, classes=5, top Synthetic indistinguishable labels (×10) |
| native_condition | metadata | categorical | *Not specified.* | n=29, missing=0, classes=21, top Blank (×3) |
| synthetic_nominal_nmolar | target | numeric | nM | n=29, missing=20, range 10–962, mean 281.1 ± 354.5 |
| cellular_mir210_nominal_nmolar | target | numeric | nM | n=29, missing=22, range 0.0018–1800, mean 285.7 ± 671 |
| cellular_mir9_nominal_nmolar | target | numeric | nM | n=29, missing=23, range 0.018–1800, mean 333.3 ± 722 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Read the nominal nM headers of the cellular miR-210-3p Cy3 sheet only, including the additional 1800 nM column in the workbook. Read the nominal nM headers of the cellular miR-9-3p Cy5.5 sheet only, consistent with the Figure 8 caption and the dilution table. Use the common nM column headers of the two identical synthetic tables once, without assigning a probe. Leave blanks and controls missing.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Datasets for the Raman spectra, UV-Vis, XPS, and PCR for 'In-situ growth of heterogeneous Au on MoS2 nanosheets for SERS detection of breast cancer-derived miR-210-3p and miR-9-3p' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18658130/files/Fig%202a_Raman_MoS2_MoS2%40Au.xlsx?download=1`
- Datasets for the Raman spectra, UV-Vis, XPS, and PCR for 'In-situ growth of heterogeneous Au on MoS2 nanosheets for SERS detection of breast cancer-derived miR-210-3p and miR-9-3p' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18658130/files/Fig%202b_UV-Vis%20MoS2_MoS2%40Au.xlsx?download=1`
- Datasets for the Raman spectra, UV-Vis, XPS, and PCR for 'In-situ growth of heterogeneous Au on MoS2 nanosheets for SERS detection of breast cancer-derived miR-210-3p and miR-9-3p' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18658130/files/Fig%204a_XPS%20Mo3d%20after%20Au.xlsx?download=1`
- Datasets for the Raman spectra, UV-Vis, XPS, and PCR for 'In-situ growth of heterogeneous Au on MoS2 nanosheets for SERS detection of breast cancer-derived miR-210-3p and miR-9-3p' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18658130/files/Fig%204b_XPS%20Sp2%20after%20Au.xlsx?download=1`
- Datasets for the Raman spectra, UV-Vis, XPS, and PCR for 'In-situ growth of heterogeneous Au on MoS2 nanosheets for SERS detection of breast cancer-derived miR-210-3p and miR-9-3p' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18658130/files/Fig%204c_XPS%20Au4f%20with%20MoS2.xlsx?download=1`
- Datasets for the Raman spectra, UV-Vis, XPS, and PCR for 'In-situ growth of heterogeneous Au on MoS2 nanosheets for SERS detection of breast cancer-derived miR-210-3p and miR-9-3p' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18658130/files/Fig%206a_SUPP%20S4b_Raman_Synthetic%20miR-9-3p_Cy5.5.xlsx?download=1`
- Datasets for the Raman spectra, UV-Vis, XPS, and PCR for 'In-situ growth of heterogeneous Au on MoS2 nanosheets for SERS detection of breast cancer-derived miR-210-3p and miR-9-3p' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18658130/files/Fig%207a_SUPP%20S4d_Raman_Cellular%20miR-210-3p_Cy3.xlsx?download=1`
- Datasets for the Raman spectra, UV-Vis, XPS, and PCR for 'In-situ growth of heterogeneous Au on MoS2 nanosheets for SERS detection of breast cancer-derived miR-210-3p and miR-9-3p' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18658130/files/Fig%208a_SUPP%20S4c_Raman_Cellular%20miR-9-3p_Cy5.5.xlsx?download=1`
- Datasets for the Raman spectra, UV-Vis, XPS, and PCR for 'In-situ growth of heterogeneous Au on MoS2 nanosheets for SERS detection of breast cancer-derived miR-210-3p and miR-9-3p' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18658130/files/Fig5a_SUPP%20S4a_Raman_Synthetic%20miR-210-3p_Cy3.xlsx?download=1`
- Datasets for the Raman spectra, UV-Vis, XPS, and PCR for 'In-situ growth of heterogeneous Au on MoS2 nanosheets for SERS detection of breast cancer-derived miR-210-3p and miR-9-3p' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18658130/files/SUPP%20S1a_XPS_Mo3d%20before%20Au.xlsx?download=1`
- Datasets for the Raman spectra, UV-Vis, XPS, and PCR for 'In-situ growth of heterogeneous Au on MoS2 nanosheets for SERS detection of breast cancer-derived miR-210-3p and miR-9-3p' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18658130/files/SUPP%20S1b_XPS_S2s%20before%20Au.xlsx?download=1`
- Datasets for the Raman spectra, UV-Vis, XPS, and PCR for 'In-situ growth of heterogeneous Au on MoS2 nanosheets for SERS detection of breast cancer-derived miR-210-3p and miR-9-3p' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18658130/files/SUPP%20S2_Raman_MoS2%40Au_Cy3_Cy5.5%20controls.xlsx?download=1`
- Datasets for the Raman spectra, UV-Vis, XPS, and PCR for 'In-situ growth of heterogeneous Au on MoS2 nanosheets for SERS detection of breast cancer-derived miR-210-3p and miR-9-3p' — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/18658130/files/SUPP%20S3_PCR%20data_cell%20derived%20miRNA.xlsx?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Figures 5a and 6a duplicate the same table under different probes. Retained once without probe attribution. Nominal labels are not individual PCR results. Keep source codes and label-related fields out of predictors.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.; Observation-level alignment. Do not equate distinct rows with independent physical samples.
- **Curated views:** M: 3 fields, Y: 0 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Zablon, Faith; Pathiraja, Gayani; Aravamudhan, Shyam; Dellinger, Kristen (2026). Datasets for the Raman spectra, UV-Vis, XPS, and PCR for 'In-situ growth of heterogeneous Au on MoS2 nanosheets for SERS detection of breast cancer-derived miR-210-3p and miR-9-3p'. Version v1. https://doi.org/10.5281/zenodo.18658130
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
- **Content hash:** `fb267d7f7056e06fa0a7d16aade329938b8037866e7b3c686c7725caea635d4a`
- **Processing hash:** `1ebc7a15238580e457159d42126de0a75e077500bc83040925ce0f7697fe0a75` | **metadata hash:** `d3b2898e75e8ceada95a602a5623ff6223ba50c11fe5bc117a4ca8a5cc124955`
