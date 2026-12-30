# Spectroscopy studies

The December 25, 2026 review contributed by Denis Cornet covers 776 records
in 18 fields. It accompanies the 242 earlier bank entries. A record describes
a source or a version. Counts can include related populations, annexes and
three duplicate notices. Avoid adding the study count to the bank size.

## Find a source

```python
from nirs4all_datasets import get, studies

for record in studies.search("Huelva", technique="NIR", access="Open recipe"):
    print(record["id"], record["dataset"], record["url"])

record = studies.lookup("S0345")
print(record["access"], record["embargo"], record["url"])
```

Use `n4a-datasets study S0345` for JSON or `n4a-datasets study --search "Huelva"`
for matches. In a checkout, run `n4a-datasets site --out site` and open
`site/studies.html`. Filters update the access and reference counts together.
A multi-technique study appears under each relevant technique and counts once
in the selection. Follow its title to the source review.

## Choose the access route

- **235 open recipes** link to dataset cards. Both `get("S0002")` and
  `get("huelva_citrus_leaf_nitrogen")` use the same local-first path.
  An exact local descriptor takes precedence over a study code. The recipe
  checks the pinned originals and preserves the native grids.
- **296 additional structured datasets** have descriptors and cards built from
  reviewed canonical sources. 220 have full block metrics before disclosure
  filtering, 68 report an inventory and selected summaries, and eight use a
  projection of at most 32 channels per block. Read the analysis scope on the
  card. Only a trusted local copy supplies the canonical arrays for these entries.
  Use `register_local("S0004", "/path/to/datasets/nir_atr_archive")` from
  `nirs4all_datasets` to verify its manifest and bind that version to the
  local cache. This records a reference. Keep the original directory in place.
- **245 source records** appear in the catalog under their study IDs. Their cards
  report the available evidence and shapes. Unknown dimensions remain unknown.
  These records include the specialized collections and the duplicate notices.
- **185 original-file routes** span both categories above (156 and 29 respectively).
  The selection contains 1,379 resources with a size and SHA-256. It can cover
  only part of a study, including ancillary material. Check the selection and
  terms before downloading. Use `n4a-datasets access S0182` for the total size,
  then `n4a-datasets retrieve S0182 --no-prepare --max-total-bytes 300000` for
  the files. Python exposes `retrieve("S0182", prepare=False, max_total_bytes=300000)`.
- **356 provider or reference routes** require consulting the source. Use
  `n4a-datasets access S0345 --open` for the original page. This also covers
  registration, embargoes and withdrawn versions.
  An embargo date is a provider statement at review time. It never enables
  automatic retrieval. `get()` and `retrieve()` give guidance before acquisition.
  A repository link alone gives no assurance that every file is downloadable.
- **Project hosting** is independent. For a dataset already available on
  a project service, use its project identifier, an explicit server URL
  and the [project client](PROJECT_CLIENT.md). The service controls access.
  Provider credentials and project credentials have separate scopes.

## Interpret the evidence

[The study index](../catalog/studies.json) contains selected source metadata.
The review reports 531 canonical conversions, 23 specialized collections,
11 annexes, three discrete-mode records, three duplicates and 205 records
with documentation only. These categories describe reviewed material.
They do not guarantee local availability, redistribution rights or a
particular Python loader. The separate [dataset index](../catalog/index.json)
defines the distributed acquisition contracts.

- Per-block ranges preserve differences in sample counts and channel counts.
  For specialized arrays, profiles show up to five frequent shapes. An ordinal
  index carries no physical unit. Repeated sample IDs across blocks, devices
  or partitions can identify the same underlying observation.
- 149 records report quantitative measurements, 290 have other references
  and 337 have no confirmed reference. Types and levels describe the review.
  Use only targets declared in the selected dataset version. Keep assessment
  references for S0011 separate. Inspect repeated spectra in S0057, S0328 and
  S0525 before evaluation. Keep related study groups together.
- The 173-field grid counts earlier, revisited and newly documented fields
  once each, excluding conflicts. Observation, statement and lead counts
  describe evidence items, which may overlap within a field. Unconfirmed
  leads never establish a measurement. Missing information can reflect a
  different workflow or an unexamined field. Bibliography links distinguish
  verified citations from declared documentation.

## Provenance and review limits

This integration uses the December ABC inventory, the second field registry,
the evidence review and the H6 origin recipes. The import retains 233 H6
recipes with matched original-file evidence, open origins and explicit license
metadata. Huelva and lake sediment use independently checked recipes. Follow-up
reference tables, ambiguous attachments, restricted inputs and original
working notes remain separate. The static pages contain no spectra files.
Review each provider's terms, required attribution and third-party material
before sharing data. A successful descriptor check leaves human review pending.


## Local multimodal cohorts

Use a build of the IO Python binding with the requested tensor representations.
For example, the following stores two images and two time series on a shared
sample axis. The first source arrives in a different order.

```python
import numpy as np
import nirs4all_datasets as bank
from nirs4all_io import MultimodalDataset, TensorSource

ids = ["a", "b"]
cohort = MultimodalDataset({
    "camera": TensorSource(np.zeros((2, 8, 8, 3), dtype="uint8"), ids[::-1],
                           representation_id="rgb_image"),
    "sensor": TensorSource(np.ones((2, 4, 2)), ids, representation_id="series_mv",
                           axis_units={"time": "s"}),
}, sample_ids=ids)
bank.save_multimodal("paired", cohort, root="my_bank")
data = bank.get("paired", root="my_bank")
print(data.descriptors())
print(bank.list(root="my_bank", modality="image"))
```

IO owns alignment, presence masks, groups, partitions, repetitions, labels and
variable-length series. It validates the versioned cohort on load. The local
store uses IO's in-memory JSON format and verifies the checksum before reading.
Choose cohorts that fit memory, including the JSON expansion. Keep large
archives at their origin. An existing ID cannot be overwritten.

| IO representation | Non-sample dimensions | Catalog modality |
| --- | --- | --- |
| `rgb_image` | height, width, channel | image |
| `cube_hwb` | height, width, band | hyperspectral |
| `series_mv` | time, variable | time_series |
| `variant_matrix` | variant (int8 calls) | genotype |
| `dosage_matrix` | variant (float32) | genotype |
| `text_raw` | one Unicode string per sample | text |

Declare the cube band coordinates and units when known. Raw sequences can be
kept as text with their supplied identities. Storage does not perform sequence
analysis or establish training support. `n4a-datasets site --root my_bank
--out private_site --include-local` writes local summary pages showing axes,
units, shapes and presence counts. Treat that build as private. It excludes
sample identifiers, coordinate lists and array contents.
