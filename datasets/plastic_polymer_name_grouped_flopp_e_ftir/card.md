# Datasheet — FLOPP-e polymers — FTIR

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** plastic
- **Description:** FLOPP-e FTIR polymer classification. v2.0 standardized NIRS package: 1 spectral source(s), 1 declared target(s). Auto-generated from dataset_card.json (verify before publication).
- **Keywords:** nir, v2, plastic
- **Contributor:** ATR-FTIR Spectral Libraries of Plastic Particles, FLOPP and FLOPP-e

## Composition

- **Alignment:** sample level; 195 sample(s), 195 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** sample_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X | FLOPP-e FTIR spectra | ATR-FTIR instruments as represented in source library | MIR | 399.2–4002 cm-1 | 195 | 1869 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| polymer_name | target | categorical | *Not specified.* | n=195, missing=0, classes=26, top PP (×66) |
| library_name | metadata | categorical | *Not specified.* | n=195, missing=0, classes=1, top FLOPP-e (×195) |
| spectroscopy_type | metadata | categorical | *Not specified.* | n=195, missing=0, classes=1, top FTIR (×195) |
| sample_type | metadata | categorical | *Not specified.* | n=195, missing=0, classes=1, top plastic particle (×195) |
| sample_description | metadata | categorical | *Not specified.* | n=195, missing=0, classes=53, top White Fragment (×17) |
| axis_unit | metadata | categorical | *Not specified.* | n=195, missing=0, classes=1, top cm^-1 (×195) |
| axis_min | metadata | numeric | *Not specified.* | n=195, missing=0, range 399.2–399.2, mean 399.2 ± 5.699e-14 |
| axis_max | metadata | numeric | *Not specified.* | n=195, missing=0, range 4002–4002, mean 4002 ± 4.559e-13 |
| n_points_original | metadata | numeric | *Not specified.* | n=195, missing=0, range 1869–1869, mean 1869 ± 0 |
| signal_type | metadata | categorical | *Not specified.* | n=195, missing=0, classes=1, top ATR-FTIR intensity (×195) |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- **original** (documented, not applied): not_provided: 195

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- *Not specified.* — kind `url`, access `open`, license *Not specified.*: `https://acs.figshare.com/articles/dataset/_ATR-FTIR_Spectral_Libraries_of_Plastic_Particles_FLOPP_and_FLOPP-e_for_the_Analysis_of_Microplastics/17070059`
- *Not specified.* — kind `url`, access `open`, license *Not specified.*: `https://api.figshare.com/v2/articles/17070059`
- *Not specified.* — kind `url`, access `open`, license *Not specified.*: `https://figshare.com/ndownloader/articles/17070059/versions/1`
- figshare — kind `figshare`, access `open`, license *Not specified.*: `10.6084/m9.figshare.17070059`
- standardization script (maintainer-only) — kind `script`, access `manual`, license *Not specified.*: `source_to_standard.py`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** Curation identity contract: Sample identifier declared in M
- **Curated views:** M: 0 fields, Y: 1 fields, measurements: 0 fields, passport: 17 fields. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** Research and benchmarking; private use only.
- **Access policy:** Manual download / private-use-only per source.

### Related publications

- *Not specified.* — [10.1021/acs.analchem.1c02549](https://doi.org/10.1021/acs.analchem.1c02549)

## Distribution

- **License:** LicenseRef-not-cleared
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** Rights are not cleared for public redistribution, internal/private use only by default.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.2.0 | **schema/protocol:** 2.0
- **Content hash:** `a1ce34ceb504b0c155bb72cd1096126661c105b9b38b2ba7fde09a58c9083607`
- **Processing hash:** `c33c73c282448fd02554388b1d8188c8f966bd0982f08f11793ff75fbf256738` | **metadata hash:** `8a6c8dc0bf5cfb6dcd6a4960aa727328933159b603a2bd02aee83d3b42ede93e`
