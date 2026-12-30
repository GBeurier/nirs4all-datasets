# Datasheet — Reclaimed asphalt binders under ageing

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** FTIR absorbance profiles paired to binder-level penetration and softening point records.
- **Keywords:** Polymers & manufactured materials, MIR
- **Contributor:** Stępień, Justyna

## Composition

- **Alignment:** sample level; 14 sample(s), 55 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 3–6 (mean 3.929).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | ftir | *Not specified.* | MIR | 525–4000 cm-1 | 55 | 7209 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| Lepiszcze | metadata | numeric | *Not specified.* | n=55, missing=0, range 1–14, mean 7.345 ± 4.056 |
| Sample | metadata | numeric | *Not specified.* | n=55, missing=0, range 1–6, mean 2.636 ± 1.253 |
| Destrukt2 | metadata | categorical | *Not specified.* | n=55, missing=0, classes=4, top DR2 (×18) |
| RAP_typ | metadata | categorical | *Not specified.* | n=55, missing=0, classes=4, top SM (×18) |
| RAP_Lepiszcze | metadata | categorical | *Not specified.* | n=55, missing=0, classes=2, top PMB (×29) |
| Czas | metadata | numeric | *Not specified.* | n=55, missing=0, range 0–12, mean 6.218 ± 3.823 |
| T_zag | metadata | numeric | *Not specified.* | n=55, missing=0, range 70–70, mean 70 ± 0 |
| Label | metadata | categorical | *Not specified.* | n=55, missing=0, classes=14, top DR2-3 (×6) |
| Destrukt | metadata | categorical | *Not specified.* | n=55, missing=0, classes=2, top DR (×34) |
| Pen | target | numeric | *Not specified.* | n=55, missing=0, range 9.98–27.87, mean 19.33 ± 5.469 |
| PiK | target | numeric | *Not specified.* | n=55, missing=0, range 64.09–73.85, mean 68.89 ± 2.538 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** FTIR absorbance profiles paired to binder-level penetration and softening point records.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- Outcome dataset for project: Miniatura 2023/07/X/ST8/01311 — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20755510/files/FTIR_Index.csv?download=1`
- Outcome dataset for project: Miniatura 2023/07/X/ST8/01311 — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20755510/files/FTIR_Index_srednie.csv?download=1`
- Outcome dataset for project: Miniatura 2023/07/X/ST8/01311 — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20755510/files/FTIR_Spectro.csv?download=1`
- Outcome dataset for project: Miniatura 2023/07/X/ST8/01311 — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20755510/files/MINI_OSC.csv?download=1`
- Outcome dataset for project: Miniatura 2023/07/X/ST8/01311 — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20755510/files/PEN-PIK%20do%20R.csv?download=1`
- Outcome dataset for project: Miniatura 2023/07/X/ST8/01311 — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20755510/files/Wyniki_ITS_CTIndex.csv?download=1`
- Outcome dataset for project: Miniatura 2023/07/X/ST8/01311 — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20755510/files/Wyniki_ITS_Mieszanki_CTIndex.csv?download=1`
- Outcome dataset for project: Miniatura 2023/07/X/ST8/01311 — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/20755510/files/Wyniki_ITS_krzywe.csv?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Replicates share a binder reference. Values appear scaled and target units are unspecified.
- **Curated views:** M: 8 fields, Y: 2 fields, passport: 2 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Stępień, Justyna (2026). Outcome dataset for project: Miniatura 2023/07/X/ST8/01311. Version 1.0.0.. https://doi.org/10.5281/zenodo.20755510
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
- **Content hash:** `3bad32a1e867e8d38161f8ad51a4ae3fe143c749d345fafb2f38d9d54f4fa7b3`
- **Processing hash:** `c3db526c119d02e13626cd0db02b20748f45206b3ed50f9b5b6363ec50405a84` | **metadata hash:** `a093cc52acb1d8a5e1152136aef9b38a099a00f7013115cf9f22e5e62b595f8e`
