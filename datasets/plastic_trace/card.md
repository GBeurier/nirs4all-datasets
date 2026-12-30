# Datasheet — Microplastic micro-FTIR validation spectra

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** Input spectra by file and native grid with PET labels where explicitly stated.
- **Keywords:** Polymers & manufactured materials, MIR
- **Contributor:** Bettencourt da Silva, Ricardo; Fernandes, Rafaela

## Composition

- **Alignment:** sample level; 515 sample(s), 522 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–2 (mean 1.002).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | macro_3401 | *Not specified.* | MIR | 600–4000 cm-1 | 9 | 3401 |
| X10 | validation3_1529 | *Not specified.* | MIR | 549.6–3496 cm-1 | 5 | 1529 |
| X11 | validation1_3401 | *Not specified.* | MIR | 600–4000 cm-1 | 198 | 3401 |
| X12 | validation1_3501 | *Not specified.* | MIR | 500–4000 cm-1 | 2 | 3501 |
| X2 | macro_869 | *Not specified.* | MIR | 651.8–4000 cm-1 | 27 | 869 |
| X3 | macro_432 | *Not specified.* | MIR | 678.8–4004 cm-1 | 51 | 432 |
| X4 | macro_1529 | *Not specified.* | MIR | 549.6–3496 cm-1 | 30 | 1529 |
| X5 | validation2_3401 | *Not specified.* | MIR | 600–4000 cm-1 | 104 | 3401 |
| X6 | validation2_3501 | *Not specified.* | MIR | 500–4000 cm-1 | 4 | 3501 |
| X7 | validation2_432 | *Not specified.* | MIR | 678.8–4004 cm-1 | 12 | 432 |
| X8 | validation2_869 | *Not specified.* | MIR | 651.8–4000 cm-1 | 8 | 869 |
| X9 | validation2_1529 | *Not specified.* | MIR | 549.6–3496 cm-1 | 72 | 1529 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| input_label | metadata | categorical | *Not specified.* | n=522, missing=0, classes=521, top PET 3568 (×2) |
| laboratory_code | metadata | categorical | *Not specified.* | n=522, missing=405, classes=3, top I (×78) |
| pet_class | target | categorical | *Not specified.* | n=522, missing=77, classes=2, top PET (×367) |
| series | metadata | categorical | *Not specified.* | n=522, missing=0, classes=4, top validation1 (×200) |
| pair_number | metadata | numeric | *Not specified.* | n=522, missing=0, range 1–200, mean 90.26 ± 56.47 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Input spectra by file and native grid with PET labels where explicitly stated.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Inter-equipment reliable identification of microplastics by micro-FTIR using low computational resources — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17791782/files/Supplementary%20Material%2001_spectra%20used%20in%20macro.xlsx?download=1`
- Inter-equipment reliable identification of microplastics by micro-FTIR using low computational resources — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17791782/files/Supplementary%20Material%2002_spectra%20used%20for%20validation%20ii.xlsx?download=1`
- Inter-equipment reliable identification of microplastics by micro-FTIR using low computational resources — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17791782/files/Supplementary%20Material%2002_spectra%20used%20for%20validation%20iii.xlsx?download=1`
- Inter-equipment reliable identification of microplastics by micro-FTIR using low computational resources — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17791782/files/Supplementary%20Material%2002_spectra%20used%20for%20validation.xlsx?download=1`
- Inter-equipment reliable identification of microplastics by micro-FTIR using low computational resources — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17791782/files/Supplementary%20Material%2003_Match_Determination.xlsx?download=1`
- Inter-equipment reliable identification of microplastics by micro-FTIR using low computational resources — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17791782/files/Supplementary%20Material%2004_Match%20Performance.xlsx?download=1`
- Inter-equipment reliable identification of microplastics by micro-FTIR using low computational resources — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/17791782/files/autoID_PET4FTIR.xlsx?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Do not infer polymer from automatic identification or pair particles by number alone. Transmission scales vary. Some validation profiles recur in the macro set.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 4 fields, Y: 1 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Bettencourt da Silva, Ricardo; Fernandes, Rafaela (2025). Inter-equipment reliable identification of microplastics by micro-FTIR using low computational resources. Version v1. https://doi.org/10.5281/zenodo.17791782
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
- **Content hash:** `0aafda0db15a62cda2c75d414c087bf384ca065d949998fc143567f0c5d3d6a3`
- **Processing hash:** `569d13e20bf46d4b3fdf8ef5e063f4328a919576da5312c0f14b87d15f05de29` | **metadata hash:** `91f31afeb0a50b976b79a201e79b07b2449449c16ecd3916454de23bcc2bb2dd`
