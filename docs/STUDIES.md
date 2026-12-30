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
- **541 source profiles** have no automatic recipe. Use the provider link,
  including for requests, registration, embargoes or a withdrawn version.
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
