# Dataset catalog and scientific record design

This is a local design review for datasets.nirs4all.org. Keep the existing landing page, guide and inbound URLs. Put one searchable catalog behind the main call to action. Give each record a stable address, with direct links to the scientific question the reader is trying to answer. The preview opens on the landing page and reuses the production chart generator.

## Public Pages build

The Pages build uses versioned catalog metadata, qualification cards and reviewed summaries. The public edition has 1,018 records, including 1,000 active records and 18 archive notices. The active catalog contains 774 structured datasets and 226 source records. The [publication snapshot](../scripts/native-catalog/publication-snapshot.json) tracks the reviewed totals. Pages shows field status and definitions, published references and eligible spatial illustrations. Restricted access records show eligible aggregate summaries, and partially released PCA projections omit cells containing one spectrum.

From the repository root, use Rust, Node.js 22 and a fresh destination:

```bash
cargo run --locked --manifest-path scripts/native-catalog/Cargo.toml -- --pages prototype/pages-dist
npm --prefix prototype ci
npm --prefix prototype run build:pages
cargo run --locked --manifest-path scripts/native-catalog/Cargo.toml -- --audit prototype/pages-dist
node --test prototype/literature.test.mjs
```

The output is `prototype/pages-dist/`. Serve it on loopback with `python3 -m http.server 18470 --bind 127.0.0.1 --directory prototype/pages-dist`. With Playwright and Chromium available, run `node prototype/check-browser.cjs http://127.0.0.1:18470/` for the desktop and mobile checks. The [Pages workflow](../.github/workflows/docs.yml) runs these checks on pull requests and before uploading the deployment artifact.

The [December review](../docs/maintenance/december-2026.md) records the catalog's curation provenance. The workstation review below the examples retains its historical counts.

## Try it

| Question | View | What to try |
| --- | --- | --- |
| What does the collection cover? | [Home](http://127.0.0.1:18470/) | Inspect the 13 original charts for the 774 structured datasets. Follow a scatter point to its record. The shortcuts also include eligible previews from the 226 active source records. |
| Can I use this dataset? | [Huelva citrus leaves](http://127.0.0.1:18470/#/record/huelva_citrus_leaf_nitrogen/Overview) | Compare the reflectance envelope and Dumas nitrogen distribution. Switch the statistic, inspect a channel with arrow keys, expand the plot and open the loading snippet. |
| How can I find related datasets? | [Catalog](http://127.0.0.1:18470/#/catalog) | Scroll through all matches as cards or a table, filter by domain and task, search for a target or export the filtered metadata to CSV. |
| How do datasets differ? | [Compare](http://127.0.0.1:18470/#/compare) | Add up to four records from the catalog or search here. Choose a signal source per column and toggle Differences only. Median curves use independent scales. Compare bars within a single row. |
| How do I read a cube? | [SpectroFood leek](http://127.0.0.1:18470/#/record/S0382/Overview) | Switch between the FX10 and FX17, inspect a band and open Spectra. Each camera has an example scene. The views do not assert pixel or individual correspondence. |
| Which values did the authors report? | [Tree tissue](http://127.0.0.1:18470/#/record/dryad_tree_tissue_nsc_nir_manual/Literature) | Filter reported values by target and metric, then check the study protocol and table locator. |
| Which prediction result applies? | [Perten cereals](http://127.0.0.1:18470/#/record/perten_cereals_nir/Results) | Compare the archived treatments for the same year contrast. Inspect the selected dimension, interval, split digest and underlying metric rows. |
| Do records contradict each other? | [S0054](http://127.0.0.1:18470/#/record/new_dec26_s0054/Sources) | Filter by Conflict. Inspect the subject, statement, source, locator and original assertions. |
| Which records are inactive? | [Archive](http://127.0.0.1:18470/#/archive) | Follow the CIRAD embargo, inspect a withdrawal or use the primary record linked by a duplicate. |
| How should access work? | [S0345](http://127.0.0.1:18470/#/record/S0345/Access) and [project access](http://127.0.0.1:18470/#/record/grapevine_leaftraits_multisensor_nir/Access) | Distinguish the dated CIRAD embargo from a project client template. Neither sends a token from the browser. |
| How much of the collection supports an analysis? | [Coverage](http://127.0.0.1:18470/#/coverage) | Inspect counts by analysis scope, primary route and local availability. Search definitions and review the field states. |

## Baseline and proposal

The baseline is the local Datasets checkout at `5df9937a`, including the December integration. The production renderer lives in [pages.py](../src/nirs4all_datasets/site/pages.py) and [studies.py](../src/nirs4all_datasets/site/studies.py). The review uses [Denis Cornet's documentary edition](https://github.com/dcornet/nirs4all-datasets_pdf/tree/abef652681a98b8e68397723d7f7aa1f276aa77b) and the associated delivery directories on the workstation. The counts below describe the review snapshot dated 25 December 2026. They do not measure live provider availability.

| Area | Existing site and library | Denis's contribution | Proposed experience |
| --- | --- | --- | --- |
| Landing | Collection statistics, spectral coverage, sample scatter, profile summaries and guide | Multiple inventories and versions | Retain the identity and overview. Give counts explicit units and link them to filtered records. Keep heuristic profiles in the diagnostic section. |
| Discovery | Separate catalog and Studies index, with a study review embedded on matching cards | Private `catalog_delivery/suivi_catalogue.html` has search, counts that follow the selection, expandable rows, manual actions, version and rights information, CSV export | One result per passport in a continuous card grid or table. Both views use domain labels and colors, median profiles when available, contextual route counts, comparison and CSV export. |
| Record | Hero, KPIs, source views, alignment, profiles, variables, provenance and loading instructions on a long page | Passport books, field states, block inventories, scientific reviews, units and population decisions | Overview answers what, how many, measured how and available where. Secondary tabs preserve full precision, methods and source rows. |
| Scientific interpretation | Computed qualification fields, diagnostic hypotheses, PCA, correlations and metric explanations | Conditional registry v2, method details, derivations, evidence, uncertainty, conflicts, overlap checks | Keep reported, observed, computed and tentative statements distinguishable. Make the field path and the producer visible. |
| Evaluations | Descriptive measurements and supplied partitions | Frozen postharvest designs, manifests, exclusion logs, tasks and scores | Results is conditional. Search a target, distinguish internal and external evaluation and inspect within-task values. No leaderboard across populations or versions. |
| Acquisition | Local cache, download recipes, original files, provider pages and project client | Reviewed file selections, acquisition scripts, rights tables and transfer monitoring | Promote the applicable action. Keep distribution rights, local presence and remote access separate. |
| Multimodal | IO-backed cohorts and specialized source records, uneven availability of previews | Geometry, masks, instruments, native and converted views, special readers | Keep a common record shell. Choose a plot only when its input is available. Fall back to the actual shape and block inventory. |

The workstation dashboard is an operational tracking prototype dated 16 December. Other HTML views in the recovery archive track transfers and conversions. The registry examples show documentary views, typed claims and disputes. I found no finished public-facing dataset card mockup in the reviewed delivery directories. The tab layout, compare workflow and visual hierarchy here are a new proposal.

## What was counted in the workstation snapshot

| Identity | Records | How it appears |
| --- | ---: | --- |
| Historical catalog identifiers | 241 | One historical descriptor is on hold. See the [review list for Denis](DATASETS_TO_REVIEW.md). |
| Recent S number with a catalog identifier | 531 | One record with both identifiers |
| Recent S number without a structured dataset descriptor | 245 | 205 documentation records, 23 specialized records, 11 annexes, 3 discrete modes and 3 duplicate notices |
| Audit records | 1,017 | 241 + 531 + 245 |
| Active catalog | 999 | 772 structured datasets and 227 source records. Both catalog layouts include every matching record. |
| Archived notices | 18 | 14 reported embargoes, three duplicates and one withdrawal. Direct links and inclusion in the coverage audit are preserved. |

There are 776 recent S numbers and 772 visible structured datasets. Their intersection contains 531 records. An S number tracks a source or a version. Several can describe one population. A record can contain many instruments, blocks, targets or papers. Source relationships are relevant to leakage checks. Even a unique sample identifier can refer to a composite, a visit or a repeated unit.

The [ABC review](https://github.com/dcornet/nirs4all-datasets_pdf/blob/abef652681a98b8e68397723d7f7aa1f276aa77b/integration/abc/BILAN.md) reports access on the source workstation for 554 recent records, comprising 531 native and 23 specialized. There are 19,853 blocks, including 16,066 specialized blocks, and 524 precautionary partition groups. The broad presence of Y covers 439 of the 554 records, with a documented measurement on 149. These definitions differ from the library's declared target count. The workstation has evidence about 1,437 instrument rows and 1,508 reference rows. Neither is a count of distinct instruments or analytes.

The optional local inventory dated 30 December records 375 recent canonical copies, 241 historical copies, seven complete raw inventories, six partial raw inventories and 389 documentation entries. Inventory status does not establish that the current default loader can reproduce a specific version. The preview reads the inventory and one existing local scene. The local review can also consume a separate directory of derived display summaries. The source tables and volumes remain on the workstation.

### Coverage by operation

| Available output | Records | Interpretation |
| --- | ---: | --- |
| Structured descriptor | 772 | Each displayed descriptor has a current card. |
| Current card | 772 | 476 protocol 7 cards and 296 reviews with narrower or different scope |
| Source review | 296 | 220 full block summaries, 68 inventories with selected summaries and 8 column projections |
| Distinct sample IDs | 479 | Use the alignment count when available. It does not establish statistical independence. |
| Observation counts | 772 | All structured records expose total rows. The remaining 293 without a sample count can contain repetitions across or within sources. |
| Spatial previews | 18 | 24 image previews, including scenes from two cameras and selected regions of larger cubes. |
| At least one declared target | 635 | A separate reference document does not create a target. |
| Multiple sources | 317 | Inspect the chosen source's grid and observation count. |
| Supplied split | 38 | Declared partitions only. No generated folds. |
| Spectral profile | 602 | The signal, axis, scope and assessment protocol govern interpretation. |
| Spectral curves | 791 | 4,138 profiles including relative outlines and selected blocks. Displayed coordinates can be a subset of the native grid. |
| Target histogram | 310 | 1,928 target histograms. Preserve edges, counts, units and missing values. |
| Channel correlations | 281 | 2,968 source–target associations on the stated pairs |
| PCA scores | 756 | 2,044 exploratory projections. Component count for a predictive model requires training-only selection. |
| Archived evaluations | 15 | 16 reviewed datasets include one without a scored task. |

These counts include the private display summaries. Counts refer to records out of 1,017 and overlap. A single qualifying source or target suffices for an availability flag. Cards adapt to the available units. Matrix rows, spatial blocks, frequency modes and documentary counts remain distinct. The SpectroFood product counts use complete, unambiguous matches in `integration/abc/spectrofood.csv`. The 288 leek codes span 576 cubes. These counts do not modify sample alignment in the canonical cards. Instrument models listed as reported come from `integration/abc/instruments.csv` and may describe another view. Reference variables may require a separate join.

Channel totals use the widths of the analyzed source matrices. The preview retains the original descriptor total separately. For ChEMBL the two analyzed grids have 1,024 channels in total against 582 declared. For Dryad gastropods the corresponding counts are 2,422 and 2,482. The grapevine chloride descriptor lacks widths and the analyzed sources supply 228 and 2,177 channels. The differences remain open for source review.

A dash means information is unavailable. The sizes of a profile, a file and an evidence bundle measure different things.

### Record refresh on 30 December 2026

The [coverage page](http://127.0.0.1:18470/#/coverage) exports a record audit CSV. The catalog exports the same fields for the current selection. Each row links to the overview or directly to the unresolved fields. The CSV and local review links belong to the private review.

- All 330 qualified public records have a curve for every source (1,024 sources). The [review list](DATASETS_TO_REVIEW.md) documents the withheld Lyonia record. Its descriptor remains in the historical crosswalk. The preview excludes the record, its claims and its contribution to the totals.
- Across tiers, 765 records have curves for all sources, three have both usable and empty sources, and 23 have selected block previews. Four OSSL records have no finite spectral measurements. All 35 records with curves but no two-component PCA have at most two rows per source.
- All 554 recent records with reviewed spectral blocks have a profile, with 526 showing at least one PCA. There are also three calculated mode tables with frequency and intensity distributions. The remaining 219 recent entries comprise 205 documentary notices, 11 annexes and three duplicates with links to their representatives.
- The 296 source reviews cover 2,870 canonical sources. The original review cards have curves on 83 records. The additional summaries bring the local review to 296 records with curves and 282 with PCA. Source terms, the distribution tier of an assembled package and the presence of a chart are separate fields. The five restricted entries in the December source rights draft do not establish how many records may be published.
- The 44 documentary disagreements on 32 records remain visible. Six concern access or licensing. All six retain provider routes and link to their conflicting statements in Access. The audit does not adjudicate statements from different sources or versions.

For 232 public records, verify the SHA-256 of each canonical source table against the local manifest and the source workstation manifest. For numeric targets, also verify the variables table. Match by source ID and variable name. Use the protocol 7 functions in [qualification metrics](../src/nirs4all_datasets/qualify/metrics.py) on the source workstation. The refresh added 911 `spectral_curve` summaries with at most 250 coordinates, 656 `pca_score_plot` projections with at most 800 rows and 465 `histogram_bins` tables. Only the derived results were transferred. The original qualification timestamps, content identities and earlier numerical results were preserved.

Three additional aggregate reviews gained 13 curves with at most 140 coordinates. For 22 reviews with exact source binding, compatible usage conditions and verified join keys, [the qualification pipeline](../src/nirs4all_datasets/qualify/profile.py) supplied 310 additional channel associations with at least 20 matched units. These original review cards contain no individual PCA points. For 66 reviews the canonical metadata established 59 observation keys and seven sample keys for the variables table. The JSON, Markdown and Croissant records use those keys consistently.

### Display summaries from the workstation

[visuals.py](visuals.py) runs beside the data. The local exporter combines the summaries with a presentation copy of each card. Reviewed card files, protocols, retrieval actions and license decisions stay unchanged. The source license filter uses the reported source terms where available. The separate review category comes from the draft rights table. Neither grants publication rights.

- Canonical jobs verify the manifest digest from the registry and each input hash. Each block keeps its native axis. New envelopes have at most 160 coordinates, rounded to five significant digits. For fewer than five observations or a confidentiality review the median outline uses at most 120 channels, rescaled to integer heights from zero to 100. If the displayed median is constant, the chart initially selects the mean when available. Single observations have no envelope.
- The qualification PCA uses up to 800 rows of one source. The additional scatterplots show occupied cells with counts, quantized over 100 intervals per dimension or 32 for protected sources. The fraction of variance is taken from the original projection. Counts, row order and cell positions cannot be used to join target values. These reductions are for local display and carry no guarantee of anonymity.
- New numeric histograms and associations require at least five finite values or paired units respectively. Private targets and protected jobs are excluded from the new computations. Associations use the declared unique observation or sample key via the qualification pipeline. The existing card takes precedence for any already recorded pair.
- The 23 specialist records contain 80 previews and 65 projections. The local station used the reviewed conversion reader and verified arrays, masks and axes. For each distinct role, grid and instrument the preview takes one block or combines up to 800 verified per-scene means on the same grid. The SpectroFood reader supplies one native scene per camera. No image registration or additional segmentation is applied. The block helper selects up to 1,600 evenly spaced rows or pixels before applying masks and removing empty rows. The inventory still describes all blocks. Overlapping ranges use channel indices with the original coordinates available on hover.
- Separate histograms for three discrete mode tables count calculated lines in 48 bins without broadening them. No frequency unit is inferred when absent. These charts do not count as spectra, target distributions or PCA.

## How the overview adapts

Every record uses the same view. The renderer makes its choices from the card, source, variable, review and experiment fields. It contains no switches for particular dataset IDs. It initially selects the source shown in the spatial preview, then prioritizes PCA scores, a median curve and the first source in that order. The initial target comes from those with a histogram if available. Within that set, or among all targets otherwise, the first one with a recorded correlation for the selected source takes priority. These defaults use availability alone, independent of the numerical results. Source menus on the spectral profile, PCA and correlation share the same selection. The distribution and correlation menus share the target. Choosing a combination with no reported correlation keeps both choices and explicitly identifies the gap. A change of source never silently changes the target.

| Inputs | Summary |
| --- | --- |
| Source and native grid | Instrument, axis, sample IDs, total rows, selected source rows, channels, target count and fraction of finite cells |
| Spatial image | A false-color composite with the exact band mapping, nine band thumbnails, zoom, native geometry, crop bounds when applicable and a link to the spectral summary |
| Reported median curve | Interactive mean or median, central interval, displayed and original channel counts |
| Multiple sources with matching axis units and no curve | Bounds for up to five sources on the same axis, selected source first |
| Target histogram or five-number summary | Original bin counts when provided, otherwise the reported quartiles with minimum and maximum. Present equals total minus missing. |
| PCA projection | PC1 and PC2 scores with their joint explained variance. The additional workstation summaries group scores into occupied cells with a count. Individual points cannot be linked to target values by position. |
| Matching target and channel measurements | Signed Pearson coefficients on a fixed −1 to +1 axis. A vertical line locates the reported absolute peak, even if its exact channel was omitted from the displayed subset. Missing values break the curve. |
| Source profile, review or archived evaluations | Signal checks, design, partitions, direct links to supporting statements and a named archive scenario where available |
| Source-only record | Recorded dimensions or source inventory, access and documentary context. A local cube preview requires an explicit cohort binding. |

In this snapshot 302 records support both PCA and target histograms. They appear side by side for exploration, with independent denominators. The [four-instrument example](http://127.0.0.1:18470/#/record/padua_butter_nir/Overview) illustrates how switching source or target changes the reported association. The four spectral envelopes (250 channels each), four PCA projections and 31 target histograms were added on 30 December 2026 using the protocol 7 qualification functions `spectral_curve` with the full grid, `pca_score_plot` and `histogram_bins` on the canonical tables verified against the [Butter manifest](../datasets/padua_butter_nir/manifest.json). The original qualification timestamp and channel correlations are preserved. The [reference method](http://127.0.0.1:18470/#/record/huelva_citrus_leaf_nitrogen/Sources/variables.reference_method) illustrates a link directly to the statement and its locator.

## Scientific hierarchy

1. **Overview** places the access route, version and license alongside the question being studied. The identity card separates sample IDs, observation rows, channels, bounds with units and targets. Source-only records show actual block and shape counts. Sparklines use independent scales. Compare lists units and grids without overlaying incompatible signals.
2. **Signals** exposes the selected source's reported mean, median, interquartile and 5th–95th percentile envelopes. These describe observations, without implying a confidence interval. A cursor reports displayed coordinates. The horizontal scale increases to the right, and descending native storage is labelled. PCA and channel–target associations retain their source arrays.
3. **Variables** separates loaded targets, metadata and references in other documents. Show distributions, quartiles, missingness, denominator, original name, normalization, aliases and dependencies where supplied. For S0002 the response is N_Dumas. N_MV_NIR is already an instrument prediction. Exclude it from predictors and responses. Keep orchards together when evaluating generalization to unseen farms.
4. **Quality** provides a variance plot and grouped exact values for integrity, amplitude, derivatives, noise proxies, artefacts, repeatability, structure, outliers, reference comparisons and spacing. Expose nulls, units, evidence and interpretation limits. The searchable inventory has 175 rows, including aliases and migration records. It is not a set of 175 independent measurements per source. A diagnostic score is an uncalibrated prompt for verification.
5. **Design** preserves identity, grouping, joins, repetitions, masks, partitions, potential overlap and scientific decisions, including the 16 priority questions across 13 records. The native block inventory is searchable by source, shape and instrument. A reported split and a recommended grouping policy stay distinct.
6. **Results** includes 311 external and 191 internal tasks and 2,776 metric rows from [the postharvest study](https://github.com/dcornet/nirs4all-datasets_pdf/blob/abef652681a98b8e68397723d7f7aa1f276aa77b/parsing/enrichment/food_post_recolte/REPORT.md). Match by record, source, target, task, domain, response, evaluation kind and unit. The archive selected preprocessing and dimension internally. For Perten barley moisture transferred to 2011, training and test contain 73 and 19 units. Selected SNV with 10 components gives RMSE 2.207 percentage points, compared with 1.592 for raw and 7.057 for the baseline. Selecting raw after seeing this test would change the experiment. Other factors can change with year. The bread classification uses balanced accuracy. Scenarios can share observations. The preview displays archived values without refitting.
7. **Sources & notes** distinguishes reported statements, file observations, leads and conflicts. The overview opens the corresponding field directly. This section exposes a searchable grid and loads the original compressed documentary bundle only on that tab. The [December review](https://github.com/dcornet/nirs4all-datasets_pdf/blob/abef652681a98b8e68397723d7f7aa1f276aa77b/integration/passport_review/BILAN.md) adds evidence to 9,919 fields across 984 visible passports. The preview retains 50,951 review rows, 26,707 ABC evidence rows and 240,368 original or retained assertions. These layers overlap. Original quotations keep their source language. An item can be reported and still await human review.
8. **Access** distinguishes recipe routes, original-file routes, provider pages, requests, embargoes, duplicates, guestbooks, withdrawals and project routes. Original files can cover only a subset. Project credentials belong in the client. A provider restriction remains in force independently of local possession.

### Access in the public Pages catalog

The website presents profiles and links to providers. It does not host original files, run acquisition code or accept credentials. The library retrieves files from their origin or a separately authorized project service. The access filter reflects the recipe and retrieval contracts in this snapshot. It does not establish current provider availability.

| Filter | Active records | Meaning |
| --- | ---: | --- |
| Get & prepare | 327 | A public packaged recipe exists and its provider route allows automatic acquisition. The library prepares the dataset locally. |
| External access | 636 | The user needs a provider page or further preparation. A raw-only route downloads selected originals and may cover a subset. |
| Gated access | 37 | There are 31 requests and one guestbook. Five sources have an explicit restricted-rights review. Their profiles remain available. No project hosting or access grant is assumed. |

The five restricted reviews concern source usage. Their providers can still have public landing pages. All 775 datasets are public. The 333 open licenses apply to the assembled copies. For the other 442 datasets the provider retains rights and the catalog grants no redistribution permission. A service may refuse an authenticated request.

The Access tab lists the acquisition action, available file sizes, source terms, version and recipe version when present. For packaged recipes, the user can provide an authorized download directory via `bank.get(id, path=...)`. The Harvard guestbook still requires the provider's form. For original-file routes the example uses `bank.get(id, output="raw")`. Structured records can also accept a matching standardized bundle or an explicit IO specification for native files. Source-only records can use an explicit IO specification for files obtained from the provider. Direct records also show examples for original files, standard export and SDK loading. The 233 measured recipes list the sizes and SHA-256 values of their pinned inputs. A volume notice marks known transfers of at least 1 GiB and reminds the user to budget working space.

### Registry and implementation gaps

The [v2 registry candidate](https://github.com/dcornet/nirs4all-datasets_pdf/tree/abef652681a98b8e68397723d7f7aa1f276aa77b/registries/field-registry-v2-20261104) preserves 140 identifiers and adds 47. Its 187 keys include 173 scientific fields, 12 envelope keys and two legacy entries. Conditional deposit requirements divide the 173 fields into 54 necessary, 113 useful and six optional. They do not limit extraction. Preserve subject and applicability for metrology, FT settings, field geometry, materials and sampling, reference chemistry, derivatives, domain transfer, governance, imaging, processes and simulation.

Across 175,941 record–field pairs, 28,461 have evidence outside conflicts, 44 are conflicted on 32 records, 2,092 have leads alone, 130,633 have no extracted information, 14,701 follow another workflow and 10 are marked inapplicable. The largest additions concern variables (2,789), identity and links (2,283), source material (1,212), experimental design (1,189), quality (872), validation (667) and acquisition (293). One populated field can describe only one instrument. A single completeness score would misrepresent this evidence.

The Python variable model and the external dataset schema need reconciliation for `semantic_role`, `original_name`, `equivalent_to`, `derived_from`, `missing_values`, `numeric_sentinels`, `decimal_separator` and `thousands_separator`. The prototype preserves the supplied descriptors. It does not amend the published schema.

## Boundaries for implementation

- Keep the landing page and static indexable record URLs, canonical links and Dataset structured data. Map former Studies URLs to the same record or to its source-only view. Preserve keyboard navigation, direct section links and an accessible static summary. The preview uses hash routes and client-side filtering. Production should encode filter and compare state in links.
- Reuse the Datasets brand, `SpectraPlot`, `PcaScatter`, `Histogram`, `ImagePixels`, `ComparisonTable`, `Sparkline`, `BinnedDistribution`, `IntervalPlot` and `CorrelationProfile` from nirs4all-ui. Their inputs are supplied by the host. Keep scientific calculations in their existing owners. Datasets resolves source identity, rights, metadata, tabs and routes.
- Require an explicit publication projection before deploying. Exclude private evidence, contact details, local holdings, non-cleared previews, project metadata and private file locations. Review the license and disclosure scope of each derivative. Preserve anonymized boundaries. The local exporter rejects anonymized cross-links. Never publish this output directory.
- S0265 illustrates one verified 64 × 64 × 421 simulated scene among 50 inventory blocks. Fifteen planes from 400 to 2500 nm use one linear 8-bit display range based on those planes. It is a display derivative. Future image, time-series, marker and sequence panels should use IO-provided axes, masks, units, grouping and provenance. No additional reader or execution capability is implied by a modality label.
- A production handoff to IO or Preflight should require an explicit user action, an authorized materialization and a version-matched owner contract. The design preview provides inspection, source links, copyable commands and metadata CSV. It does not start downloads, training, remote execution or login.

## Reproduce the private preview

Use the project Python environment with the Datasets checkout, IO and NumPy, Node 24, and a sibling nirs4all-ui checkout containing commit `24e6a50`. From the Datasets root run the following commands with an authorized local documentary checkout.

```bash
(cd ../nirs4all-ui && npm run build)
(cd prototype && npm ci && npm run build)
python prototype/export.py "$DOCUMENTARY_CHECKOUT" --visuals "$DISPLAY_SUMMARIES" --scene-root "$LOCAL_BANK" --scene S0265 hyperblend_s0265_scene
python prototype/serve.py
```

Omit `--visuals` for the card-only baseline. For the extended review, use an authorized, private directory of 322 JSON summaries named by record ID. The input directory is independent of the static server root. Preserve it alongside the local inventory. The exporter checks the expected records before rebuilding.

To refresh a canonical summary, run `python -B prototype/visuals.py` from the workstation data root using the installed qualification package. Supply one JSON job per line with the record `id`, relative `folder`, manifest SHA-256 in `manifest`, variable join `key`, sample-key availability in `samples`, the `protected` flag and reviewed numeric `targets`. Use the confidentiality review or restricted status to set `protected` and an empty target list for private targets. Mode jobs take `kind` equal to `modes`, the record ID and relative folder. The worker outputs one ID and one base64-encoded gzip JSON document per successful job. Reject error lines and check the returned ID before storing the decoded document. For specialized sources, call `preview_block` with verified arrays from the external readers and supply the resulting dictionaries under `sources`, keyed by the reviewed block identifier, alongside the record `id`. A directory of display summaries is insufficient to reconstruct the source datasets.

To add spatial examples, use [spatial.py](spatial.py) with NumPy and Pillow on the workstation. Pass verified band-last arrays, the original grid, mask when applicable, full shape and window origin to `spatial_preview`. The output contains nine band images sampled on a grid up to 200 pixels per side. Each band has its own 2nd–98th percentile display stretch. Missing pixels are transparent. The red, green and blue components use the eighth, fifth and second displayed bands. These previews cannot be compared quantitatively by color.

Save each private display bundle as `$DISPLAY_SUMMARIES/spatial/<record ID>.json` with `id` and `images` keyed by reviewed source ID. For native cubes use the conversion, volume and SpectroFood readers with the reviewed receipts. For an explicitly verified flattened grid, provide the original study ID in `study` and set `layout` to `pixel grid`. For an original cube linked to a table of regional means, use `original cube`. The exporter checks source, shape or pixel count, band count and endpoints. Establish geometry using the original reader before generating the display. Salinas uses its verified row and column coordinates. An arbitrary matrix does not imply an image.

The local snapshot includes images for 13 of the 14 specialist records with 3D blocks. S0267 remains under confidentiality review. Five more records have verified pixel grids or original scenes, including SpectroFood apple and mushroom, the apple tile, papaya and Salinas. Source summaries preserve their original scope. The spatial files are private design assets and have no publication clearance.

The optional `--scene STUDY COHORT` binding checks the sample identifier, cube shape, axis bounds and units against the reviewed record. Omit both optional arguments to skip the local inventory and image. The server binds to 127.0.0.1 on port 18470 and refuses other host names. Files in `out/` are ignored. The static preview uses bundled fonts and no third-party scripts.

In a second terminal, use a Python environment with Playwright and its Chromium installation. The optional CHROMIUM environment variable selects a local executable.

```bash
python prototype/check.py --all
```

The snapshot check validates the record, field, evidence, block and result counts, source identity, variable join keys, histogram denominators, quantile ordering and correlation bounds, plus the identity of every assertion and the task join for every metric. Browser checks cover the landing charts, all active catalog results in both views without pagination, access filter membership, archived notice links, raw acquisition, gated profiles, local preparation examples, download size warnings, search, CSV, comparison source switching and difference filtering, distributions, keyboard inspection, zoom, source and target selection, evidence, metrics, access, the optional scene and all mobile overviews. They do not contact upstream providers or validate every individual external link.
