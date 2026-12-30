# Dataset catalog and scientific record design

This is a local design review for datasets.nirs4all.org. Keep the existing landing page, guide and inbound URLs. Put one searchable catalog behind the main call to action. Give each record a stable address, with direct links to the scientific question the reader is trying to answer. The preview opens on the catalog and leaves the production generator unchanged.

## Try it

| Question | View | What to try |
| --- | --- | --- |
| Can I use this dataset? | [Huelva citrus leaves](http://127.0.0.1:18470/#/record/huelva_citrus_leaf_nitrogen/Overview) | Compare the reflectance envelope and Dumas nitrogen distribution. Switch the statistic, inspect a channel with arrow keys, expand the plot and open the loading snippet. |
| How can I find related datasets? | [Catalog](http://127.0.0.1:18470/#/catalog) | Filter to records with evaluations, search for a target, add up to four entries to Compare, or export the filtered metadata to CSV. |
| How do I read a cube? | [S0265](http://127.0.0.1:18470/#/record/S0265/Overview) | Scrub the local canopy scene, then open Design and inspect the other source shapes. |
| Which prediction result applies? | [Perten cereals](http://127.0.0.1:18470/#/record/perten_cereals_nir/Results) | Compare the archived treatments for the same year contrast. Inspect the selected dimension, interval, split digest and underlying metric rows. |
| Do records contradict each other? | [S0054](http://127.0.0.1:18470/#/record/new_dec26_s0054/Sources) | Filter by Conflict. Inspect the subject, statement, source, locator and original assertions. |
| How should access work? | [S0345](http://127.0.0.1:18470/#/record/S0345/Access) and [project access](http://127.0.0.1:18470/#/record/grapevine_leaftraits_multisensor_nir/Access) | Distinguish the dated CIRAD embargo from a project client template. Neither sends a token from the browser. |
| How much of the collection supports an analysis? | [Coverage](http://127.0.0.1:18470/#/coverage) | Inspect counts by analysis scope, primary route and local availability. Search definitions and review the field states. |

## Baseline and proposal

The baseline is the local Datasets checkout at `5df9937a`, including the December integration. The production renderer lives in [pages.py](../src/nirs4all_datasets/site/pages.py) and [studies.py](../src/nirs4all_datasets/site/studies.py). The review uses [Denis Cornet's documentary edition](https://github.com/dcornet/nirs4all-datasets_pdf/tree/abef652681a98b8e68397723d7f7aa1f276aa77b) and the associated delivery directories on the workstation. The counts below describe the review snapshot dated 25 December 2026. They do not measure live provider availability.

| Area | Existing site and library | Denis's contribution | Proposed experience |
| --- | --- | --- | --- |
| Landing | Collection statistics, spectral coverage, sample scatter, profile summaries and guide | Multiple inventories and versions | Retain the identity and overview. Give counts explicit units and link them to filtered records. Keep heuristic profiles in the diagnostic section. |
| Discovery | Separate catalog and Studies index, with a study review embedded on matching cards | Private `catalog_delivery/suivi_catalogue.html` has search, counts that follow the selection, expandable rows, manual actions, version and rights information, CSV export | A single result per passport, two identifiers where available, a small median profile, access action, type, scope and comparison. The preview implements contextual route counts and CSV. |
| Record | Hero, KPIs, source views, alignment, profiles, variables, provenance and loading instructions on a long page | Passport books, field states, block inventories, scientific reviews, units and population decisions | Overview answers what, how many, measured how and available where. Secondary tabs preserve full precision, methods and source rows. |
| Scientific interpretation | Computed qualification fields, diagnostic hypotheses, PCA, correlations and metric explanations | Conditional registry v2, method details, derivations, evidence, uncertainty, conflicts, overlap checks | Keep reported, observed, computed and tentative statements distinguishable. Make the field path and the producer visible. |
| Evaluations | Descriptive measurements and supplied partitions | Frozen postharvest designs, manifests, exclusion logs, tasks and scores | Results is conditional. Search a target, distinguish internal and external evaluation and inspect within-task values. No leaderboard across populations or versions. |
| Acquisition | Local cache, download recipes, original files, provider pages and project client | Reviewed file selections, acquisition scripts, rights tables and transfer monitoring | Promote the applicable action. Keep distribution rights, local presence and remote access separate. |
| Multimodal | IO-backed cohorts and specialized source records, uneven availability of previews | Geometry, masks, instruments, native and converted views, special readers | Keep a common record shell. Choose a plot only when its input is available. Fall back to the actual shape and block inventory. |

The workstation dashboard is an operational tracking prototype dated 16 December. Other HTML views in the recovery archive track transfers and conversions. The registry examples show documentary views, typed claims and disputes. I found no finished public-facing dataset card mockup in the reviewed delivery directories. The tab layout, compare workflow and visual hierarchy here are a new proposal.

## What is being counted

| Identity | Records | How it appears |
| --- | ---: | --- |
| Historical catalog identifiers | 242 | One catalog record per historical passport |
| Recent S number with a catalog identifier | 531 | One record with both identifiers |
| Recent S number without a structured dataset descriptor | 245 | 205 documentation records, 23 specialized records, 11 annexes, 3 discrete modes and 3 duplicate notices |
| Total passports | 1,018 | 242 + 531 + 245 |

There are 776 recent S numbers and 773 structured datasets. Their intersection contains 531 records. An S number tracks a source or a version. Several can describe one population. A record can contain many instruments, blocks, targets or papers. Source relationships are relevant to leakage checks. Even a unique sample identifier can refer to a composite, a visit or a repeated unit.

The [ABC review](https://github.com/dcornet/nirs4all-datasets_pdf/blob/abef652681a98b8e68397723d7f7aa1f276aa77b/integration/abc/BILAN.md) reports access on the source workstation for 554 recent records, comprising 531 native and 23 specialized. There are 19,853 blocks, including 16,066 specialized blocks, and 524 precautionary partition groups. The broad presence of Y covers 439 of the 554 records, with a documented measurement on 149. These definitions differ from the library's declared target count. The workstation has evidence about 1,437 instrument rows and 1,508 reference rows. Neither is a count of distinct instruments or analytes.

The optional local inventory dated 30 December records 375 recent canonical copies, 241 historical copies, seven complete raw inventories, six partial raw inventories and 389 documentation entries. Inventory status does not establish that the current default loader can reproduce a specific version. The preview reads the inventory and one existing local scene. Rebuilding the preview requires no transfer from the source workstation.

### Coverage by operation

| Available output | Records | Interpretation |
| --- | ---: | --- |
| Structured descriptor | 773 | The historical Lyonia record has a descriptor without a current card. |
| Current card | 772 | 476 protocol 7 cards and 296 reviews with narrower or different scope |
| Source review | 296 | 220 full block summaries, 68 inventories with selected summaries and 8 column projections |
| Sample count | 479 | Missing counts stay unknown. Cross-source row totals can exceed sample counts. |
| At least one declared target | 635 | A separate reference document does not create a target. |
| Multiple sources | 302 | Inspect the chosen source's grid and observation count. |
| Supplied split | 38 | Declared partitions only. No generated folds. |
| Spectral profile | 602 | The signal, axis, scope and assessment protocol govern interpretation. |
| Quantile curves | 555 | 1,451 source curves. Displayed coordinates can be a subset of the native grid. |
| Target histogram | 307 | 1,924 target histograms. Preserve edges, counts, units and missing values. |
| Channel correlations | 260 | 2,707 source–target associations on the stated pairs |
| PCA scores | 451 | 924 exploratory projections. Component count for a predictive model requires training-only selection. |
| Archived evaluations | 15 | 16 reviewed datasets include one without a scored task. |

Counts refer to records out of 1,018 and overlap. A single qualifying source or target suffices for an availability flag. A dash means information is unavailable. The sizes of a profile, a file and an evidence bundle measure different things.

### Record refresh on 30 December 2026

The [coverage page](http://127.0.0.1:18470/#/coverage) exports a record audit CSV. The catalog exports the same fields for the current selection. Each row links to the overview or directly to the unresolved fields. The CSV and local review links belong to the private review.

- All 330 qualified public records have a curve for every source (1,024 sources). [Lyonia](http://127.0.0.1:18470/#/record/zenodo_lyonia_petal_transmission_uvvisnir_wave3/Overview) has a public descriptor with 227 measurements, 3,648 channels and five metadata variables. Its keyed conversion remains unqualified. The view uses the descriptor and links directly to the selected originals.
- Across tiers, 541 records have curves for all sources and 14 for selected sources. Four OSSL records have no finite signal. Three further records contain both an empty source and a usable source. Empty channels break plotted lines. A single observation is labelled explicitly and has no envelope.
- Of 296 aggregate reviews, 213 have no curve. Of those, 116 have disclosure limits, 41 other records have fewer than 20 rows per block, and 56 others lack the source conditions used for curve inclusion. The threshold describes this review edition only. The 245 source records remain distinct from qualified measurements.
- The 44 documentary disagreements on 32 records remain visible. Six concern access or licensing. All six retain provider routes and link to their conflicting statements in Access. The audit does not adjudicate statements from different sources or versions.

For 232 public records, verify the SHA-256 of each canonical source table against the local manifest and the source workstation manifest. For numeric targets, also verify the variables table. Match by source ID and variable name. Use the protocol 7 functions in [qualification metrics](../src/nirs4all_datasets/qualify/metrics.py) on the source workstation. The refresh added 911 `spectral_curve` summaries with at most 250 coordinates, 656 `pca_score_plot` projections with at most 800 rows and 465 `histogram_bins` tables. Only the derived results were transferred. The original qualification timestamps, content identities and earlier numerical results were preserved.

Three additional aggregate reviews gained 13 curves with at most 140 coordinates. For 22 reviews with exact source binding, compatible usage conditions and verified join keys, [the qualification pipeline](../src/nirs4all_datasets/qualify/profile.py) supplied 310 additional channel associations with at least 20 matched units. These reviews contain no individual PCA points. For 66 reviews the canonical metadata established 59 observation keys and seven sample keys for the variables table. The JSON, Markdown and Croissant records use those keys consistently.

## How the overview adapts

Every record uses the same view. The renderer makes its choices from the card, source, variable, review and experiment fields. It contains no switches for particular dataset IDs. It initially selects the first source with PCA scores, otherwise the first with a median curve, otherwise the first source. The initial target comes from those with a histogram if available. Within that set, or among all targets otherwise, the first one with a recorded correlation for the selected source takes priority. These defaults use availability alone, independent of the numerical results. Source menus on the spectral profile, PCA and correlation share the same selection. The distribution and correlation menus share the target. Choosing a combination with no reported correlation keeps both choices and explicitly identifies the gap. A change of source never silently changes the target.

| Inputs | Summary |
| --- | --- |
| Source and native grid | Instrument, axis, sample IDs, total rows, selected source rows, channels, target count and fraction of finite cells |
| Reported median curve | Interactive mean or median, central interval, displayed and original channel counts |
| Multiple sources with matching axis units and no curve | Bounds for up to five sources on the same axis, selected source first |
| Target histogram or five-number summary | Original bin counts when provided, otherwise the reported quartiles with minimum and maximum. Present equals total minus missing. |
| PCA projection | PC1 and PC2 scores with their joint explained variance. The exported points contain x and y coordinates only. Individual points cannot be linked to target values by position. |
| Matching target and channel measurements | Signed Pearson coefficients on a fixed −1 to +1 axis. A vertical line locates the reported absolute peak, even if its exact channel was omitted from the displayed subset. Missing values break the curve. |
| Source profile, review or archived evaluations | Signal checks, design, partitions, direct links to supporting statements and a named archive scenario where available |
| Source-only record | Recorded dimensions or source inventory, access and documentary context. A local cube preview requires an explicit cohort binding. |

In this snapshot 238 records support both PCA and target histograms. They appear side by side for exploration, with independent denominators. The [four-instrument example](http://127.0.0.1:18470/#/record/padua_butter_nir/Overview) illustrates how switching source or target changes the reported association. The four spectral envelopes (250 channels each), four PCA projections and 31 target histograms were added on 30 December 2026 using the protocol 7 qualification functions `spectral_curve` with the full grid, `pca_score_plot` and `histogram_bins` on the canonical tables verified against the [Butter manifest](../datasets/padua_butter_nir/manifest.json). The original qualification timestamp and channel correlations are preserved. The [reference method](http://127.0.0.1:18470/#/record/huelva_citrus_leaf_nitrogen/Sources/variables.reference_method) illustrates a link directly to the statement and its locator.

## Scientific hierarchy

1. **Overview** places the access route, version and license alongside the question being studied. The identity card separates sample IDs, observation rows, channels, bounds with units and targets. Source-only records show actual block and shape counts. Sparklines use independent scales. Compare lists units and grids without overlaying incompatible signals.
2. **Signals** exposes the selected source's reported mean, median, interquartile and 5th–95th percentile envelopes. These describe observations, without implying a confidence interval. A cursor reports displayed coordinates. The horizontal scale increases to the right, and descending native storage is labelled. PCA and channel–target associations retain their source arrays.
3. **Variables** separates loaded targets, metadata and references in other documents. Show distributions, quartiles, missingness, denominator, original name, normalization, aliases and dependencies where supplied. For S0002 the response is N_Dumas. N_MV_NIR is already an instrument prediction. Exclude it from predictors and responses. Keep orchards together when evaluating generalization to unseen farms.
4. **Quality** provides a variance plot and grouped exact values for integrity, amplitude, derivatives, noise proxies, artefacts, repeatability, structure, outliers, reference comparisons and spacing. Expose nulls, units, evidence and interpretation limits. The searchable inventory has 175 rows, including aliases and migration records. It is not a set of 175 independent measurements per source. A diagnostic score is an uncalibrated prompt for verification.
5. **Design** preserves identity, grouping, joins, repetitions, masks, partitions, potential overlap and scientific decisions, including the 16 priority questions across 13 records. The native block inventory is searchable by source, shape and instrument. A reported split and a recommended grouping policy stay distinct.
6. **Results** includes 311 external and 191 internal tasks and 2,776 metric rows from [the postharvest study](https://github.com/dcornet/nirs4all-datasets_pdf/blob/abef652681a98b8e68397723d7f7aa1f276aa77b/parsing/enrichment/food_post_recolte/REPORT.md). Match by record, source, target, task, domain, response, evaluation kind and unit. The archive selected preprocessing and dimension internally. For Perten barley moisture transferred to 2011, training and test contain 73 and 19 units. Selected SNV with 10 components gives RMSE 2.207 percentage points, compared with 1.592 for raw and 7.057 for the baseline. Selecting raw after seeing this test would change the experiment. Other factors can change with year. The bread classification uses balanced accuracy. Scenarios can share observations. The preview displays archived values without refitting.
7. **Sources & notes** distinguishes reported statements, file observations, leads and conflicts. The overview opens the corresponding field directly. This section exposes a searchable grid and loads the original compressed documentary bundle only on that tab. The [December review](https://github.com/dcornet/nirs4all-datasets_pdf/blob/abef652681a98b8e68397723d7f7aa1f276aa77b/integration/passport_review/BILAN.md) adds evidence to 9,922 fields across 985 passports. The preview retains 51,020 review rows, 26,707 ABC evidence rows and 240,445 original or retained assertions. These layers overlap. Original quotations keep their source language. An item can be reported and still await human review.
8. **Access** distinguishes 329 recipe routes, 319 original-file routes, 319 provider pages, 31 requests, 14 embargoes, three duplicate notices, one guestbook, one withdrawal and one project route. Original files can cover only a subset. Project credentials belong in the client. A provider restriction remains in force independently of local possession.

### Registry and implementation gaps

The [v2 registry candidate](https://github.com/dcornet/nirs4all-datasets_pdf/tree/abef652681a98b8e68397723d7f7aa1f276aa77b/registries/field-registry-v2-20261104) preserves 140 identifiers and adds 47. Its 187 keys include 173 scientific fields, 12 envelope keys and two legacy entries. Conditional deposit requirements divide the 173 fields into 54 necessary, 113 useful and six optional. They do not limit extraction. Preserve subject and applicability for metrology, FT settings, field geometry, materials and sampling, reference chemistry, derivatives, domain transfer, governance, imaging, processes and simulation.

Across 176,114 record–field pairs, 28,498 have evidence outside conflicts, 44 are conflicted on 32 records, 2,093 have leads alone, 130,707 have no extracted information, 14,762 follow another workflow and 10 are marked inapplicable. The largest additions concern variables (2,790), identity and links (2,283), source material (1,214), experimental design (1,189), quality (872), validation (667) and acquisition (293). One populated field can describe only one instrument. A single completeness score would misrepresent this evidence.

The Python variable model and the external dataset schema need reconciliation for `semantic_role`, `original_name`, `equivalent_to`, `derived_from`, `missing_values`, `numeric_sentinels`, `decimal_separator` and `thousands_separator`. The prototype preserves the supplied descriptors. It does not amend the published schema.

## Boundaries for implementation

- Keep the landing page and static indexable record URLs, canonical links and Dataset structured data. Map former Studies URLs to the same record or to its source-only view. Preserve keyboard navigation, direct section links and an accessible static summary. The preview uses hash routes and client-side filtering. Production should encode filter and compare state in links.
- Reuse the Datasets brand, `SpectraPlot`, `PcaScatter`, `Histogram`, `ImagePixels` `BinnedDistribution`, `IntervalPlot` and `CorrelationProfile` from nirs4all-ui. Their inputs are supplied by the host. Keep scientific calculations in their existing owners. Datasets resolves source identity, rights, metadata, tabs and routes.
- Require an explicit publication projection before deploying. Exclude private evidence, contact details, local holdings, non-cleared previews, project metadata and private file locations. Review the license and disclosure scope of each derivative. Preserve anonymized boundaries. The local exporter rejects anonymized cross-links. Never publish this output directory.
- S0265 illustrates one verified 64 × 64 × 421 simulated scene among 50 inventory blocks. Fifteen planes from 400 to 2500 nm use one linear 8-bit display range based on those planes. It is a display derivative. Future image, time-series, marker and sequence panels should use IO-provided axes, masks, units, grouping and provenance. No additional reader or execution capability is implied by a modality label.
- A production handoff to IO or Preflight should require an explicit user action, an authorized materialization and a version-matched owner contract. The design preview provides inspection, source links, copyable commands and metadata CSV. It does not start downloads, training, remote execution or login.

## Reproduce the private preview

Use the project Python environment with the Datasets checkout, IO and NumPy, Node 24, and a sibling nirs4all-ui checkout containing commit `1ae937a`. From the Datasets root run the following commands with an authorized local documentary checkout.

```bash
(cd ../nirs4all-ui && npm run build)
(cd prototype && npm ci && npm run build)
python prototype/export.py "$DOCUMENTARY_CHECKOUT" --scene-root "$LOCAL_BANK" --scene S0265 hyperblend_s0265_scene
python prototype/serve.py
```

The optional `--scene STUDY COHORT` binding checks the sample identifier, cube shape, axis bounds and units against the reviewed record. Omit both optional arguments to skip the local inventory and image. The server binds to 127.0.0.1 on port 18470 and refuses other host names. Files in `out/` are ignored. The static preview uses bundled fonts and no third-party scripts.

In a second terminal, use a Python environment with Playwright and its Chromium installation. The optional CHROMIUM environment variable selects a local executable.

```bash
python prototype/check.py --all
```

The snapshot check validates the record, field, evidence, block and result counts, source identity, variable join keys, histogram denominators, quantile ordering and correlation bounds, plus the identity of every assertion and the task join for every metric. Browser checks cover search, CSV, comparison, distributions, keyboard inspection, zoom, source and target selection, evidence, metrics, access, the optional scene and all mobile overviews. They do not contact upstream providers or validate every individual external link.
