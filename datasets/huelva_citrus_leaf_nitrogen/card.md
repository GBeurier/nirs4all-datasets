# Datasheet — Huelva citrus leaves — fresh VNIR reflectance and Dumas nitrogen

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** agriculture
- **Description:** 684 composite leaf samples from nine citrus orchards in Huelva, Spain. Capture identifiers index fresh spectra. Sample identifiers link the analytical table to the laboratory audit. Keep orchards together when evaluating transfer to unseen farms. Exclude the instrument prediction N_MV_NIR from predictors and responses when modelling nitrogen. Mean_Channels_fresca is a derived signal summary.
- **Keywords:** citrus, leaf, nitrogen, Huelva, VNIR
- **Contributor:** Eduardo Moreno Cuesta et al.

## Composition

- **Alignment:** sample level; 684 sample(s), 684 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | Fresh leaf composite reflectance | Specim IQ | hyperspectral | 397.3–1004 nm | 684 | 204 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| N_Dumas | target | numeric | % | n=684, missing=0, range 1.03–4.27, mean 2.211 ± 0.5024 |
| ID_captura_seca | metadata | identifier | *Not specified.* | *Not specified.* |
| fecha_muestra | metadata | categorical | *Not specified.* | n=684, missing=0, classes=10, top 04/06/2025 (×115) |
| finca | metadata | categorical | *Not specified.* | n=684, missing=0, classes=9, top orchard_5 (×136) |
| variedad | metadata | categorical | *Not specified.* | n=684, missing=0, classes=10, top Nadorcott (×112) |
| patron | metadata | categorical | *Not specified.* | n=684, missing=480, classes=1, top Carrizo (×204) |
| muestreador | metadata | categorical | *Not specified.* | n=684, missing=0, classes=3, top operator_1 (×526) |
| fruto | metadata | categorical | *Not specified.* | n=684, missing=0, classes=2, top No (×647) |
| tipo_hoja | metadata | categorical | *Not specified.* | n=684, missing=0, classes=5, top Ult. Brotac. (×537) |
| tipo_hoja2 | metadata | categorical | *Not specified.* | n=684, missing=0, classes=2, top Madura (×547) |
| tipo_hoja3 | metadata | categorical | *Not specified.* | n=684, missing=15, classes=2, top Madura (×537) |
| n_hojas | metadata | numeric | *Not specified.* | n=684, missing=0, range 6–16, mean 8.044 ± 2.088 |
| peso_f | metadata | numeric | g | n=684, missing=0, range 0.8–12.44, mean 6.109 ± 1.327 |
| peso_s | metadata | numeric | g | n=684, missing=0, range 1.2–30.9, mean 2.688 ± 1.289 |
| lote | metadata | categorical | *Not specified.* | n=684, missing=0, classes=15, top 5,0 (×50) |
| fecha_envio | metadata | categorical | *Not specified.* | n=684, missing=0, classes=15, top 22/04/2025 (×50) |
| ID_laboratorio | metadata | identifier | *Not specified.* | *Not specified.* |
| fecha_analisis | metadata | categorical | *Not specified.* | n=684, missing=0, classes=15, top 23/04/2025 (×50) |
| S | metadata | numeric | % | n=684, missing=0, range 0.09–0.66, mean 0.2052 ± 0.07217 |
| B | metadata | numeric | mg/kg | n=684, missing=0, range 13.9–249.3, mean 56.36 ± 30.15 |
| Ca | metadata | numeric | % | n=684, missing=0, range 0.54–8.09, mean 2.634 ± 1.26 |
| Cl | metadata | numeric | *Not specified.* | n=684, missing=0, range 250–3.553e+04, mean 1314 ± 1725 |
| Cu | metadata | numeric | mg/kg | n=684, missing=0, range 2–523.6, mean 76.35 ± 81.18 |
| P | metadata | numeric | % | n=684, missing=0, range 0.06–0.65, mean 0.1331 ± 0.04881 |
| Fe | metadata | numeric | mg/kg | n=684, missing=0, range 23.4–254, mean 77.61 ± 31.63 |
| Mg | metadata | numeric | % | n=684, missing=0, range 0.09–1.17, mean 0.3317 ± 0.1221 |
| Mn | metadata | numeric | mg/kg | n=684, missing=0, range 10–248, mean 38.69 ± 31.63 |
| Mo | metadata | numeric | *Not specified.* | n=684, missing=0, range 10–10, mean 10 ± 0 |
| N_MV_NIR | metadata | numeric | % | n=684, missing=488, range 1.46–4.02, mean 2.269 ± 0.3056 |
| K | metadata | numeric | % | n=684, missing=0, range 0.24–7.16, mean 1.07 ± 0.5473 |
| Na | metadata | numeric | mg/kg | n=684, missing=0, range 250–1.926e+04, mean 628.3 ± 836.7 |
| Zn | metadata | numeric | mg/kg | n=684, missing=0, range 8.71–348, mean 36.4 ± 26.35 |
| Mean_Channels_fresca | metadata | numeric | *Not specified.* | n=684, missing=0, range 0.2315–0.3974, mean 0.2961 ± 0.0239 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** Dumas combustion on dry matter (LECO 828)
- **Conversion status:** *Not specified.*

### Origin sources (where the bytes live)

- *Not specified.* — kind `zenodo`, access `open`, license CC-BY-4.0: `10.5281/zenodo.22764834`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** *Not specified.*
- **Curated views:** M: 30 fields, Y: 1 fields, passport: 3 fields, measurements: 0 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Attribute the authors and source, link the license and indicate modifications.
- **Access policy:** Open download from the pinned Zenodo record.

### Related publications

- *No related publication.*

## Distribution

- **License:** CC-BY-4.0
- **Tier:** public — Open — freely usable and redistributable under the stated license.
- **Redistribution rights:** The data files are CC BY 4.0. The archive separately licenses scripts under MIT.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `c827b584e7940e25376278bfe164a10818b62adc5a682a7d47af2df6e87473d3`
- **Processing hash:** `90fb4d8a0d879036d4614f5450eae99f82f832b6fbdf4d6a1929ac8a0afe7c18` | **metadata hash:** `06cd32de858420c1f336e4a7d4696ff66fc569652454c3b1543692b62d347fd2`
