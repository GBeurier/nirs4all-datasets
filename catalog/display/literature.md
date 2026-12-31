# Literature display metadata

`literature.json` binds bibliography and reported performance to catalog content
editions. The Literature tab groups records by DOI. Earlier editions and related
studies have their own labeled section. Result rows retain the target, original
metric and units, available model and protocol fields, scope, and public article
locator. Catalog evaluations and paper results have separate entry points.

The reviewed corpus contains 3,307 reported entries. The display admits 1,661
across 27 records, including the 987 rows represented by the public metadata
companion and 54 paper results on tree tissue. The other entries have an
unconfirmed dataset association (1,286), a separate scope (258),
or pending review (102). Counts describe
reported values, including values sharing a study, a table or an evaluation.

The 288 proposal decisions include 109 scoped attachments, 115 earlier-edition
references, 56 resources and eight excluded links. The display admits 109
attachments and all 115 earlier-edition references with eligible site bindings.
It also preserves eligible existing references, for 324 DOI links and one report across 209
records. A documented public origin can support a citation on a private-package
profile. The exported fields come from public articles and use the same
content-edition and access gates as other literature entries. The gated
profile displays only a citation already declared by the public descriptor.

Eleven documentary entries bind to the study identifier and provider URL.
The two with published scores account for 92 reported values. Simulated sensor
responses (120) and models with additional inputs (8) carry explicit scope labels.
The Manitoba plot profile cites the documented third edition and its companion
study. Performance values are never inherited from a different edition.

To regenerate from the pinned review, run
`node scripts/import-literature.mjs <review checkout> <project with csv-parse installed>`
from the repository root. The importer reads the reviewed Git objects and writes
the browser projection. The normal native Pages command adds each eligible
record's literature to its detail payload. Run the focused checks with
`node --test prototype/literature.test.mjs`.
