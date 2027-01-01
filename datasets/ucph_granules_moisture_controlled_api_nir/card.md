# Datasheet — Pharmaceutical granules — controlled moisture, NIR (UCPH)

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** ucph
- **Description:** UCPH granules moisture-controlled API NIR. v2.0 standardized NIRS package: 1 spectral source(s), 1 declared target(s). Auto-generated from dataset_card.json (verify before publication).
- **Keywords:** nir, v2, ucph
- **Contributor:** Granules NIR moisture controlled

## Composition

- **Alignment:** sample level; 216 sample(s), 648 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 3–3 (mean 3).
- **Documented technical repetitions:** 3.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | granules NIR spectra | *Not specified.* | NIR | 3952–1.154e+04 cm-1 | 648 | 1899 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| api_reference_percent_w_w | target | numeric | % w/w | n=648, missing=0, range 2–15, mean 8.75 ± 4.236 |
| measurement_state | metadata | categorical | *Not specified.* | n=648, missing=0, classes=1, top after_moisture_control_desiccators (×648) |
| measurement_datetime_serial | metadata | categorical | *Not specified.* | n=648, missing=0, classes=648, top 738652.5135185185 (×1) |
| target_file | metadata | categorical | *Not specified.* | n=648, missing=0, classes=1, top Granules_API_reference_moisture_controlled.mat (×648) |
| license | metadata | categorical | *Not specified.* | n=648, missing=0, classes=1, top NOASSERTION (×648) |
| rights_status | metadata | categorical | *Not specified.* | n=648, missing=0, classes=1, top manual_review_needed (×648) |
| usage_scope | metadata | categorical | *Not specified.* | n=648, missing=0, classes=1, top internal_benchmark_only_until_license_review (×648) |
| public_release_allowed | metadata | categorical | *Not specified.* | n=648, missing=0, classes=1, top False (×648) |
| spectroscopy_type | metadata | categorical | *Not specified.* | n=648, missing=0, classes=1, top NIR (×648) |
| axis_unit | metadata | categorical | *Not specified.* | n=648, missing=0, classes=1, top cm-1 (×648) |
| axis_min | metadata | numeric | *Not specified.* | n=648, missing=0, range 3952–3952, mean 3952 ± 0 |
| axis_max | metadata | numeric | *Not specified.* | n=648, missing=0, range 1.154e+04–1.154e+04, mean 1.154e+04 ± 0 |
| n_points_original | metadata | numeric | *Not specified.* | n=648, missing=0, range 1899–1899, mean 1899 ± 0 |
| notes | metadata | categorical | *Not specified.* | n=648, missing=0, classes=1, top Bruker MPA II NIR, 8 cm-1 resolution, 64 scans, labels parsed from MATLAB dataset object. (×648) |
| original_split | metadata | categorical | *Not specified.* | n=648, missing=0, classes=2, top Cal (×432) |
| nir_sample_id | metadata | categorical | *Not specified.* | n=648, missing=0, classes=72, top RH11p0_API02p00_RW1p0 (×9) |
| relative_humidity_percent | metadata | numeric | *Not specified.* | n=648, missing=0, range 11–62, mean 37.25 ± 18.4 |
| api_concentration_design_percent | metadata | numeric | *Not specified.* | n=648, missing=0, range 2–15, mean 8.75 ± 4.236 |
| riblet_mass_g | metadata | numeric | *Not specified.* | n=648, missing=0, range 1–2, mean 1.5 ± 0.4086 |
| solid_fraction | metadata | numeric | *Not specified.* | n=648, missing=0, range 0.7798–0.8219, mean 0.8036 ± 0.0113 |
| desiccator | metadata | categorical | *Not specified.* | n=648, missing=0, classes=8, top 11p0b (×81) |
| batch_number | metadata | categorical | *Not specified.* | n=648, missing=0, classes=72, top RH11p0_API02p00_RW1p0 (×9) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- *Not specified.* — kind `url`, access `open`, license *Not specified.*: `https://sid.erda.dk/share_redirect/ea3PYMcBzm/Granules.zip`
- *Not specified.* — kind `url`, access `manual`, license *Not specified.*: `https://ucphchemometrics.com/granulesnir/`
- standardization script (maintainer-only) — kind `script`, access `manual`, license *Not specified.*: `source_to_standard.py`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Curation identity contract: The NIR sample ID is a batch/design combination; the vial is identified by _vN and each acquisition by .0/.1/.2. 216 vials × 3 acquisitions. The 64 instrument scans are averaged within each acquisition.
- **Curated views:** M: 5 fields, Y: 1 fields, measurements: 0 fields, passport: 21 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Research and benchmarking; private use only.
- **Access policy:** Manual download / private-use-only per source.

### Related publications

- *No related publication.*

## Distribution

- **License:** LicenseRef-not-cleared
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** No explicit redistribution license found on checked UCPH/ERDA source.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.2.0 | **schema/protocol:** 2.0
- **Content hash:** `63905661a079541e892220bcf7cc8cf0d39fb0981ded862d04a8ac5661d47916`
- **Processing hash:** `9a05069deace46280cc4c5232316b44695644edf31b0b8e4927913e5356a3e51` | **metadata hash:** `bcbc6b2915a41a956433b05feda7e1e78af5830dc9a30cbb8e0c39215c270544`
