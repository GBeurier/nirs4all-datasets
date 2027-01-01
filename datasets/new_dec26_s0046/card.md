# Datasheet — Near infrared imaging data from brown rot decayed wood

_Generated from the dataset card and descriptor (Datasheets for Datasets, Gebru et al. 2021)._

## Motivation

- **Domain / purpose:** Plants and forests
- **Description:** NIR · Plants and forests. 2 spectral block(s) in the reviewed conversion of S0046. Source files, archived conversions and their reference tables have separate access conditions.
- **Keywords:** S0046, NIR
- **Contributor:** Denis Cornet (source inventory and conversion)

## Composition

- **Alignment:** sample level; 70 sample(s), 70 observation(s) total; sample_id available: True.
- **Exported observations per source unit:** 1–1 (mean 1).
- **Documented technical repetitions:** *Not specified.*.
- **Variable grain / join key:** observation_id.

### Sources (X)

| ID | Name | Instrument | Modality | Axis | Observations | Wavelengths |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | S0046/reflectance | *Not specified.* | hyperspectral | 0–287 index | 63 | 288 |
| X2 | S0046/unscaled | *Not specified.* | hyperspectral | 0–287 index | 7 | 288 |

### Variables (Y / metadata)

| Name | Role | Type | Unit | Summary |
| --- | --- | --- | --- | --- |
| source_id | metadata | text | *Not specified.* | *Not specified.* |
| file | metadata | text | *Not specified.* | *Not specified.* |
| group_id | metadata | text | *Not specified.* | *Not specified.* |
| position | metadata | text | *Not specified.* | *Not specified.* |
| finite | metadata | text | *Not specified.* | *Not specified.* |
| nonpositive | metadata | text | *Not specified.* | *Not specified.* |
| suffix | metadata | text | *Not specified.* | *Not specified.* |
| mass_loss_percent | target | numeric | % | n=70, missing=0, range -4.657–57.2, mean 17.91 ± 19.35 |
| scale | metadata | text | *Not specified.* | *Not specified.* |

## Statistics — splits

Splits are **documented, never auto-applied** (the supervised task is a consumer choice).

- *No native split documented.*

## Collection process

- **Reference method:** *Not specified.*
- **Conversion status:** partial

### Origin sources (where the bytes live)

- Near infrared imaging data from brown rot decayed wood — kind `url`, access `open`, license *Not specified.*: `https://zenodo.org/records/6616006`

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
- **Processing hash:** `6d3257f7fa0446c1d715ee3e29508d8fc88164051820cba4d14a0d527d948c13` | **metadata hash:** `cc6bbde448eedafa1f3516c19de4a79331c09c2769d22a15bea74ad493d10b3d`
