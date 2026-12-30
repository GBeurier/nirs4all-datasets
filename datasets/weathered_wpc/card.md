# Datasheet — Outdoor weathering of wood and plastic composites

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Polymers & manufactured materials
- **Description:** ATR profiles for four formulations, initial controls and two exposed sides after one or two years.
- **Keywords:** Polymers & manufactured materials, MIR
- **Contributor:** Vasiļjevs, Lotārs Olivers; Zabarovska, Roze; Guļevska, Eva; Cirule, Dace; Sansonetti, Errj; Andersone, Ingeborga; Andersons, Bruno; Kuka, Edgars

## Composition

- **Alignment:** sample level; 4 sample(s), 23 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 2–6 (mean 4.6).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | grid_1 | Nicolet iS50 | MIR | 399.7–4000 cm-1 | 21 | 7469 |
| X2 | grid_2 | Nicolet iS50 | MIR | 399.7–4000 cm-1 | 2 | 7469 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| side | metadata | categorical | *Not specified.* | n=23, missing=0, classes=3, top North side (×8) |
| years | target | numeric | year | n=23, missing=0, range 0–2, mean 1.043 ± 0.8245 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** ATR profiles for four formulations, initial controls and two exposed sides after one or two years.
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- MicroWPC project dataset about the results published in the paper titled "Changes in Wood Plastic Composite Properties After Natural Weathering and Potential Microplastic Formation" — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14603552/files/ATR_FTIR.xlsx?download=1`
- MicroWPC project dataset about the results published in the paper titled "Changes in Wood Plastic Composite Properties After Natural Weathering and Potential Microplastic Formation" — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14603552/files/Contact_angle_values.xlsx?download=1`
- MicroWPC project dataset about the results published in the paper titled "Changes in Wood Plastic Composite Properties After Natural Weathering and Potential Microplastic Formation" — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14603552/files/Microscopy.zip?download=1`
- MicroWPC project dataset about the results published in the paper titled "Changes in Wood Plastic Composite Properties After Natural Weathering and Potential Microplastic Formation" — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14603552/files/Surface_roughness.xlsx?download=1`
- MicroWPC project dataset about the results published in the paper titled "Changes in Wood Plastic Composite Properties After Natural Weathering and Potential Microplastic Formation" — kind `url`, access `open`, license CC-BY-4.0: `https://zenodo.org/records/14603552/files/WPC_colour.xlsx?download=1`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** One exact initial signal is repeated on a rounded grid and retained once. The other initial profiles differ by sheet. Physical panel keys are unavailable.; The signal is left as exported. The schema does not encode a verified optical transformation for these numbers.
- **Curated views:** M: 2 fields, Y: 0 fields, passport: 1 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the original providers and identify the conversion. Vasiļjevs, Lotārs Olivers; Zabarovska, Roze; Guļevska, Eva; Cirule, Dace; Sansonetti, Errj; Andersone, Ingeborga; Andersons, Bruno; Kuka, Edgars (2025). MicroWPC project dataset about the results published in the paper titled "Changes in Wood Plastic Composite Properties After Natural Weathering and Potential Microplastic Formation". Version 1.0. https://doi.org/10.5281/zenodo.14603552
- **Access policy:** Open at the original provider. No raw files distributed here.

### Related publications

- *Not specified.* — [10.3390/f15122102](https://doi.org/10.3390/f15122102)

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** Under CC-BY-4.0. https://creativecommons.org/licenses/by/4.0/legalcode
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `70275b4580c15861cfdd73b04f0bd0fc5eebd5a9c2dfe07a12e4b501f475c098`
- **Processing hash:** `0bb7a7fe74051f9ce997602a2442396b238ab627df47360d785ec930318e7ec4` | **metadata hash:** `f0f5af0c60900aa2c8ba1cb322b6c292928116d0887448d96b211cc182760748`
