# Native catalog and qualification audit, 30 December 2026

Scope is the Datasets 0.6.0 candidate at `5948b56a`. The table bridge below is a separate, local experiment. Counts describe the reviewed edition. A recipe declaration, a supported plan, a successful load and a validated model run are four different observations.

## What produces the catalog

The review has 1,017 records, with 999 active and 18 archived. There are 772 structured cards (4,065 sources), and 245 source records without a structured dataset. One historical descriptor is on hold. Counting `qualification_provenance` on all tracked cards gives the following breakdown.

| Assessment mode | Scope | Cards |
| --- | --- | ---: |
| legacy | Protocol 7 | 476 |
| source_review | Full block metrics | 220 |
| source_review | Block inventory and selected summaries | 68 |
| source_review | Column projection | 8 |
| shared | Imported intrinsic assessments | 0 |

The [card producer](../../src/nirs4all_datasets/qualify/profile.py) reads canonical Parquet with pandas. The [registry](../../src/nirs4all_datasets/qualify/registry.py) dispatches Python functions. The [shared assessment reader](../../src/nirs4all_datasets/qualify/assessments.py) already validates producer, version, context and source. Its only qualified projection onto a historical field is Preflight `integrity.missing_cells` protocol 0.1.0. Other metrics can be retained without assuming equivalence. There is no evidence of a complete catalog refresh from nirs4all analysis recipes.

| Output | Structured cards with a value | Including the reviewed display supplements |
| --- | ---: | ---: |
| Spectral curve | 559 | 791 |
| PC1/PC2 plot | 451 | 756 |
| Channel to target association | 260 | 281 |
| Source profile | 602 | 602 |

The last column includes selected blocks from source-only records. A visual does not imply a working acquisition route. The [supplement worker](../../prototype/visuals.py) selects observations, calls Python qualification helpers and reduces the plots for display. It must remain distinct from the versioned identity card. The 243 cards with a PCA variance summary are a separate count from the score plots.

### Numerical ownership

- The current variance summary calls Methods FlexiblePCA. Imputation, row sampling and explained variance aggregation remain in Python. Signal detection calls the Python SDK. XOutlierFilter and SpectralNoiseProxy call Methods. The 1,459 noise producer records include four Methods series or patches (1.3.14, 1.3.19, 1.6.1 and 1.11.0). A current code path alone does not establish historical producer identity.
- In [metrics.py](../../src/nirs4all_datasets/qualify/metrics.py), `pca_score_plot` and `spectral_profile` use `_basic_pca`, a NumPy SVD. The three PCA uses differ in sampling, imputation order and component selection. Preserve those distinctions or explicitly version a changed protocol. Compare subspaces and reconstructed values when signs or bases are ambiguous.
- Quantile envelopes, histograms, correlations, distribution shape, repeatability, similarity to the reference, spectral artefacts, neighborhood statistics and several shifts use NumPy, pandas or SciPy. Isolation Forest uses scikit-learn. The historical field called local outlier factor is a relative mean neighbor distance. Replacing it with true LOF changes its meaning.
- The [175-entry inventory](../../src/nirs4all_datasets/qualify/metric_inventory.json) records 147 legacy Python entries, 14 presentation heuristics, 12 fields backed by Methods, one Preflight entry and one compatibility reader. These are field definitions, including aliases. They do not count distinct kernels or executions. The inventory assigns 61 entries to retained metadata and presentation.

## What a client can use

| Operation | Implemented today | Remaining work |
| --- | --- | --- |
| Resolve, retrieve and cache | Rust index, origin retrieval, streaming, retry, integrity, cache and some ZIP processing | Python still selects many provider resources, handles forms, checks local holdings and compares ZIP contents. Project service and token policy are also in the Python client. Keep denial authoritative on cache hits. |
| Prepare originals | Rust Formats readers and IO tables. Rust ECOSTRESS assembly. The filesystem-free single-table profile resolves 11 plans. | The [Python orchestrator](../../src/nirs4all_datasets/public_pull/__init__.py) selects 330 recipes, with 329 direct routes and one guestbook. The 11 are a subset, counted by running browser_catalog and resolve_browser_plan on every supported source. This does not test live downloads. |
| Map into IO | [Canonical construction](../../src/nirs4all_datasets/canonical.py) and [IO specification construction](../../src/nirs4all_datasets/dataset.py) run in Python. IO materializes a declared dataset. | Move source-specific declarations to Datasets and shared file semantics to Formats and IO. Preserve identity, target typing, masks, axes, native partitions and repeated observations. |
| Export | [Python standard export](../../src/nirs4all_datasets/standard_export.py) writes tabular CSV, image PNG and array NPY where applicable, plus metadata and hashes. The Rust table profile already produces a CSV and IO spec in memory. | Share the versioned export contract in Rust. Keep raw originals available separately. A CSV alone loses column roles and grouping. |
| Use from SDKs | Python accepts a dataset exposing to_io_spec. R accepts files, IO configurations and records. The released R acquisition surface exposes low-level resolve, fetch, retrieve, prepare and verify calls. | Bind catalog get, local preparation, export and capability discovery to the same Rust engine. Core's optional Rust datasets module currently identifies the upstream service. Core's Python extra and WASM peer still target Datasets 0.5. Test the next compatible series explicitly. |

Python recipe resolution by first matching family gives 233 measured, 36 EcoSIS, 21 Dryad, 20 other, 16 Mendeley and one each for Fairdata, Harvard forage, Huelva and sediment. The 233 measured recipes include different file layouts. Port by operation and original file format, with fixture equivalence at each boundary.

## Executed probes

- Python SDK 1.11.0, Core 0.11.0, IO 0.8.0, Methods 1.11.0. A synthetic 24-row canonical dataset object ran directly through a three-fold PLS regression. The card for that same input reported legacy mode. This establishes a working consumer path.
- Linux, R 4.4.3, local R SDK 0.12.0, Core CLI 0.11.2, Methods 1.11.0. A synthetic two-column regression with the same split seed and two PLS components also ran from R. Both regression examples returned zero RMSE on an exact linear construction. This is a wiring check only.
- An experimental local C ABI entry and a temporary R shim exercised the existing Canopy source recipe. Two original-format fixture rows preserved a missing channel, five named wavelengths, two identities and original and mapped class labels. A separate 24-row synthetic fixture went through local file selection, Rust preparation, CSV, relative IO spec, nirs4all_dataset and a three-fold sparse PLS-DA run with out-of-fold scores and refit. Only the five spectral channels were model inputs. A process trace showed Core invocations and zero Python executions. No remote original was downloaded. This shim is absent from the published R package. Multisource inputs, private requests, other platforms and full cross-binding numerical parity remain unverified.

## Migration order

1. Define a versioned acquisition plan and result for each supported route. Expose applicability and explicit refusals per operation. Keep transport in the host for WASM. Share the existing preparation logic across Rust, C, R, Python and WASM.
2. Factor the 330 recipes into reusable operations plus dataset declarations. Exercise original and local paths against the same manifests. Use IO and DMD for alignment and materialization. Check native exports against the existing Python oracle before switching each family.
3. Define descriptive catalog protocols separately from prediction recipes. Methods already exposes PCA, noise, reference and event diagnostics, density and repeatability. Use its C++ kernels through native roles. Core already exposes a subset under diagnostics.preflight_qualification. Check masks, weights, quantile rules and denominators before extending Methods.
4. Use Preflight for intrinsic qualification. Its development-only population differs from an all-observation catalog description. Declare the population in every result. Use Domains for fitted train/test comparisons and DAG-ML for predictive baselines, with grouping, validation and held-out test separation. Keep prediction scores out of generic quality ratings.
5. Produce versioned reports carrying dataset, source and target identity, input hashes, population, recipe, engine, parameters and omissions. Use the same recipes and fixtures across SDKs. Compare roles, ordering, masks, splits and numerical results. Keep rendering and publishing independent of execution. A documentary record without measurements stays documentary.
