# Datasheet — NIST • NIR-SORT 2.0

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Materials and textiles
- **Description:** NIR · Materials and textiles. 8 spectral block(s) in the reviewed conversion of S0308. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0308, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 155 sample(s), 4241 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** ND (identity/repetition information unavailable).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | S0308/FA | *Not specified.* | NIR | 5128–6452 cm-1 | 657 | 128 |
| X2 | S0308/FR | *Not specified.* | NIR | 5128–6452 cm-1 | 657 | 128 |
| X3 | S0308/NA | *Not specified.* | NIR | 4000–1.2e+04 cm-1 | 718 | 4149 |
| X4 | S0308/NR | *Not specified.* | NIR | 4000–1.2e+04 cm-1 | 719 | 4149 |
| X5 | S0308/QA | *Not specified.* | NIR | 4000–1.2e+04 cm-1 | 84 | 4149 |
| X6 | S0308/QR | *Not specified.* | NIR | 4000–1.2e+04 cm-1 | 84 | 4149 |
| X7 | S0308/SA | *Not specified.* | NIR | 5128–6452 cm-1 | 661 | 128 |
| X8 | S0308/SR | *Not specified.* | NIR | 5128–6452 cm-1 | 661 | 128 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| fabric_id | metadata | text | *Not specified.* | *Not specified.* |
| group_id | metadata | text | *Not specified.* | *Not specified.* |
| instrument | metadata | text | *Not specified.* | *Not specified.* |
| replicate | metadata | text | *Not specified.* | *Not specified.* |
| standoff_cm | metadata | text | *Not specified.* | *Not specified.* |
| signal_code | metadata | text | *Not specified.* | *Not specified.* |
| source_archive | metadata | text | *Not specified.* | *Not specified.* |
| source_member | metadata | text | *Not specified.* | *Not specified.* |
| member_sha256 | metadata | text | *Not specified.* | *Not specified.* |
| source_label_unconfirmed | metadata | text | *Not specified.* | *Not specified.* |
| key_adjustment | metadata | text | *Not specified.* | *Not specified.* |
| counterpart | metadata | text | *Not specified.* | *Not specified.* |
| optical_check | metadata | text | *Not specified.* | *Not specified.* |
| quarantine | metadata | text | *Not specified.* | *Not specified.* |
| Source Class | metadata | text | *Not specified.* | *Not specified.* |
| Source | metadata | text | *Not specified.* | *Not specified.* |
| Source Number | metadata | text | *Not specified.* | *Not specified.* |
| Component 1 | metadata | text | *Not specified.* | *Not specified.* |
| Component 1 Subclass | metadata | text | *Not specified.* | *Not specified.* |
| Component 1 % | metadata | text | *Not specified.* | *Not specified.* |
| Component 2 | metadata | text | *Not specified.* | *Not specified.* |
| Component 2 Subclass | metadata | text | *Not specified.* | *Not specified.* |
| Component 2 % | metadata | text | *Not specified.* | *Not specified.* |
| Component 3 | metadata | text | *Not specified.* | *Not specified.* |
| Component 3 Subclass | metadata | text | *Not specified.* | *Not specified.* |
| Component 3 % | metadata | text | *Not specified.* | *Not specified.* |
| Batch | metadata | text | *Not specified.* | *Not specified.* |
| Form Factor | metadata | text | *Not specified.* | *Not specified.* |
| Dye Type | metadata | text | *Not specified.* | *Not specified.* |
| Dye Concentration | metadata | text | *Not specified.* | *Not specified.* |
| Dye Color | metadata | text | *Not specified.* | *Not specified.* |
| Visual Inspected Color | metadata | text | *Not specified.* | *Not specified.* |
| Finish | metadata | text | *Not specified.* | *Not specified.* |
| Approx. Fabric Weight (gsm) | metadata | text | *Not specified.* | *Not specified.* |
| Catalogue ID | metadata | text | *Not specified.* | *Not specified.* |
| Lot Number | metadata | text | *Not specified.* | *Not specified.* |
| Notes: | metadata | text | *Not specified.* | *Not specified.* |
| valid | metadata | numeric | *Not specified.* | *Not specified.* |
| cotton_pct | target | numeric | % | n=4241, missing=1, range 0–100, mean 53.9 ± 44.7 |
| polyester_pct | target | numeric | % | n=4241, missing=1, range 0–100, mean 20.74 ± 33.89 |
| synthetic_polyamides_pct | target | numeric | % | n=4241, missing=1, range 0–100, mean 13.23 ± 33.14 |
| acrylic_pct | target | numeric | % | n=4241, missing=1, range 0–100, mean 0.9906 ± 9.904 |
| spandex_pct | target | numeric | % | n=4241, missing=1, range 0–19, mean 0.6137 ± 2.658 |
| regenerated_cellulosics_pct | target | numeric | % | n=4241, missing=1, range 0–100, mean 6.243 ± 21.45 |
| natural_polyamides_pct | target | numeric | % | n=4241, missing=1, range 0–100, mean 4.289 ± 19.72 |
| fabric_weight_gsm | target | numeric | g/m² | n=4241, missing=2895, range 59–268, mean 144.6 ± 60.05 |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- NIST • NIR-SORT 2.0 — kind `url`, access `open`, license *Not specified.*: `https://datapub.nist.gov/od/id/mds2-3325`

## Preprocessing / cleaning / labeling

- **Conversion warnings:** *Not specified.*
- **Curated views:** *Not specified.*. Original variables and the versioned mapping are retained separately.

## Uses

- **Permitted use:** *Not specified.*
- **Access policy:** Consult the original provider for its terms. The local conversion is restricted.

### Related publications

- *No related publication.*

## Distribution

- **License:** LicenseRef-LocalOnly
- **Tier:** public_origin — Public dataset. Obtain files from the original provider under its terms. No redistribution of the assembled copy is granted.
- **Redistribution rights:** No redistribution grant for the assembled material.
- **DOI:** *Not specified.*

## Maintenance

- **Content version:** 1.0.0 | **schema/protocol:** 2.0
- **Content hash:** `*Not specified.*`
- **Processing hash:** `4ecd18cd4d011ffd2ec27b7403014ad09d54d7a2c6f0a6a030300344aa607877` | **metadata hash:** `1435ac591b512c15d79aaff6263e29dcc041b6d4099eae5dc2c6364a469bc410`
