# December 2026 catalog review

Version 0.7.0 uses the 31 December curation register at
`c2af293b0bc3e3ce564a68d8f76fcd55e6615f0c`. The catalog has 775 descriptors.
One held record (Lyonia) stays out of the site and public loader. The 774 displayed
descriptors and 244 documentary records yield 1,000 active pages and 18 archive
notices. The 776 source studies overlap the descriptor inventory. For example,
S0446 now maps to `zenodo_ftir_plastics`, and S0688 maps to `lake_sediment_loi`.

## Scientific interpretation

The review covers all 3,007 earlier target declarations. It retains 2,633
candidate targets and classifies 175 as metadata. Another 199 are excluded
from target selection and retained for provenance. A candidate may have
missing values or a narrower sampling grain than the signal. The two new
profiles add one target each. The native loader joins targets by textual
observation ID. Row order is insufficient. Study partitions and group
dependencies remain visible without silently assigning a new split.

All 116 reviewed historical Y tables on 83 descriptors have keyed editions.
The standard plans change on 66 descriptors, including a combined instrument
view joined by four origin fields. The other 17 already have consolidated
observation IDs. Replacing those with identifiers from a single historical
view would break alignment. The [revision register](../../catalog/reviewed-tables.json)
preserves prior and current file checksums and the strength of the pairing evidence.
A metadata match alone does not establish independent verification against
original measurements. Retain the previous edition for reproducibility.

In 0.7.0 the [native profile](../NATIVE.md) opens verified standard copies for all 332
public entries. It supports original-to-table preparation for 87 of them.
The other 245 require separately prepared tables. No data are served by Pages.
Public curves cover 1,035 source blocks. The 779 PCA views cover 317 public
entries. Of the other 256 blocks, 182 have fewer than three rows. The 74
remaining dairy blocks each repeat a single standardized spectrum. Their
458 rows have zero within-block variance. Historical qualification manifests identify their original files.
The site applies the reviewed variable dictionary and 25 refreshed statistical
summaries, and identifies the scope of the historical hashes on revised cards.

- **FTIR-Plastics** uses the [measurement archive](https://doi.org/10.5281/zenodo.10736650).
  The 6,000 aggregate spectra have two distinct grids. Fourteen disputed
  labels are masked. The profile uses 2,993 corroborated spectra per grid
  and a systematic stride of 12 for each descriptive PCA. Keep the 2,046
  conservative groups intact in validation. Physical sample count is unknown.
- **Manitoba** keeps edition 3 separate from the earlier processing.
  Sixty plots under three measurement conditions give 180 observation IDs,
  with three representations per condition. The 540 rows span nine blocks.
  Nitrogen summaries count plots once. The additional 2,400 individual ASD
  measurements remain in the archive and are outside the plot-level profile.
- **Published results** have [separate scope and edition rules](../../catalog/display/literature.md).
  The 325 links include repeated citations across records. A result from a
  paper describes the authors' protocol. It does not certify local replication.

## Reproduction

The ordinary Pages build needs the checked-in metadata and public summaries only.
Run the [site build and audit](../../prototype/README.md#public-pages-build).
The offline registry gate checks the descriptor set, named sources, variables,
target order, inventory totals and the generated native contracts.

```sh
cargo run --locked --manifest-path scripts/native-catalog/Cargo.toml -- --check
node --test prototype/literature.test.mjs
```

### Historical reproduction at `6b66bdc3`

For the current catalog use the [edition review procedure](catalog-editions.md).
The following commands document the one-time 0.7 import. Run them only in
a separate checkout of that revision. They overwrite historical files and
the current assembly script refuses a checkout with the edition register.

These maintainer operations require authorized inputs. Use Node 22 or
newer with yaml 2, csv-parse 6 and csv-stringify 6 available via NODE_PATH.
The parser project is the directory providing csv-parse. Use a private working
directory under ignored `incoming/` and retain the original edition separately.
The assembly step reads the frozen 0.6.1 Git objects and requires the full history.
No origin reader from the review checkout runs during these operations.

```sh
revision=c2af293b0bc3e3ce564a68d8f76fcd55e6615f0c
node scripts/import-curation-decisions.cjs --write "$review" "$revision"
node scripts/import-reviewed-tables.cjs "$review" "$revision" "$keyed" "$legacy" "$prepared"
cargo run --locked -p nirs4all-datasets-core --example project_ftir_plastics -- "$ftir_zip" "$prepared/zenodo_ftir_plastics"
cargo run --locked -p nirs4all-datasets-core --example project_potato_manitoba_v3 -- "$plots_zip" "$prepared/potato_manitoba_v3"
node scripts/assemble-review.cjs "$prepared"
node scripts/import-literature.mjs "$review" "$parser_project"
cargo run --locked --manifest-path scripts/review-cards/Cargo.toml -- "$prepared"
cargo run --locked --manifest-path scripts/native-catalog/Cargo.toml
```

The statistics job requires a matching nirs4all Methods shared library
(`N4M_LIBRARY_PATH`) and the unchanged local raw files. Place the 74 dairy X tables listed
in the statistics register under `$prepared/dairy_carbohydrates_ftir/`. It uses Methods
summary, centered PCA and Pearson correlation. Only the signed Manitoba
derivative channels may use a constant translation to avoid extreme dynamic
range from near-zero roundoff in the centered operations. Spectral summaries
remain on the original scale.

## Private inventory

`node scripts/import-private-editions.cjs "$review" "$tree" "$manifest_list" "$out"`
builds a separate offline index and review report from 156 matching private
manifests. Supply relative paths under the manifest tree, one per line.
Use a fresh destination below `incoming/`. Inspect an entry with
`n4ds resolve --index "$out/index.json" nir_atr_archive`. The importer checks
manifest digests, identities, processing hashes and inventory totals. Payload
verification is a separate step on the authorized host.

The 3,908 canonical files match the station inventory (36,784,222,794 bytes).
The 70 partial conversions remain partial. Thirteen reconstruction routes
need 50 additional inputs. Station recipes and local rights stay separate
from public acquisition. The private index describes prepared editions and
does not install the 156 original-file converters or confer access.

The post-0.7.0 Rust checkout supports original-file preparation for 299 public entries and adds the [local original-file readers](../NATIVE.md#prepare-authorized-originals-from-the-private-edition).
The [replay report](2026-12-31-local-origin-readers.md) records which original
inventories were available and which source tables were compared with the reference edition.
