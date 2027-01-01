# Getting started

This page walks through the two ways to use the catalog: the **Python API** and the **`n4a-datasets`
CLI**. Install the package and run from any directory. The bundled catalog includes
public entries with original-source loading recipes. See the [catalog overview](https://github.com/GBeurier/nirs4all-datasets#quickstart) for coverage.
`get()` uses current local data when available, otherwise downloads and assembles
public origin resources into its cache. Hosted canonical resources retain their
manifest checksum verification. See {doc}`installation` and
{doc}`PUBLIC_ORIGIN_LOADING` for provider requirements and representation details.

## Python API

The consumer surface is three module-level functions — `list`, `card`, and `get` — plus the
`NirsDataset` object that `get` returns.

```python
import nirs4all_datasets as n4ad

n4ad.list()                              # the catalog index (list of dicts), supports keyword filters
n4ad.card("dryad_walnut_moisture_nir_manual")   # generated card if present locally (otherwise None)

ds = n4ad.get("dryad_walnut_moisture_nir_manual")   # -> NirsDataset (fetched from origin, cached)
```

`list()` forwards keyword filters to the catalog search, e.g.:

```python
n4ad.list(tier="public")
n4ad.list(domain="ecosis", spectro_family="NIR")  # domain: the source of the data (ecosis, dryad, ...)
```

The `spectro_family` filter respects a specific declared technique. For a broad
or unspecified technique, the catalog uses optical coverage. The coverage chart
also evaluates each source axis, keeping Raman shifts separate.

At the 2,500 nm NIR/MIR boundary, the last channel of a sampled grid can fall
just across the boundary. When only one side extends beyond one mean grid
interval, the catalog assigns that source to the longer side. It estimates the
interval from the native span divided by the number of channel gaps, or uses
the declared resolution when the channel count is unavailable. At 4,000 cm⁻¹
the local scale is 0.625 nm per cm⁻¹. A 10 nm cap limits the effect of coarse
grids and supplies the margin when spacing is unknown. A narrow range entirely
within this margin that crosses the boundary still counts as mixed. These rules
affect labels only. Measured wavelengths and reported endpoints remain intact.

### Working with a `NirsDataset`

Sources are kept **separate** and are aligned by **sample identity**, never by row position:

```python
ds.sources()                  # ['X'] for this dataset; other datasets have multiple instruments
ds.x("X")                    # one source's spectra as a 2D numpy array
ds.x(concat=False)            # {source_id: array} for every source (sample-aligned)
ds.wavelengths("X")          # the wavelength axis of a source
ds.sample_ids()               # the sample identities
ds.observation_ids("X")      # the per-observation identities of a source

ds.variables()                # the declared variables (targets + metadata)
ds.y()                        # all declared targets, per sample (DataFrame or None)
ds.metadata()                 # the metadata columns (each a potential target)
ds.split("original")          # the native split labels, if the origin defined one (never auto-applied)

ds.card()                     # the generated identity card (dict) for this dataset, or None
ds.tier                       # the dataset tier (public | public_origin | private | anonymized)
```

Give the dataset to nirs4all (needs the `[nirs4all]` extra, see {doc}`installation`):

```python
result = nirs4all.run(recipe, ds)           # every row trains, the scans of a sample stay in one fold
sd = ds.to_nirs4all()                       # the same rows as a SpectroDataset
sd = ds.to_nirs4all(apply_split=True)       # with the native split as training and test rows
sd = ds.to_nirs4all(source="X1")            # one source, when the sources cannot be aligned
```

`apply_split` reads `train`, `calibration` or `cal` as training, `test` as test, and `validation` or `val`
as validation, or as test when the split has no test. It refuses a split with other labels. A native
split is never applied without it. An anonymized dataset with variables goes through `to_nirs4all()`,
which masks them.

Hand the same reference dataset to nirs4all-io for pipeline-ready assembly (needs the `[io]` extra):

```python
spec = ds.to_io_spec()        # -> a nirs4all-io DatasetSpec dict over canonical Parquet files
pkg = ds.to_dataset_package() # -> nirs4all_io.DatasetPackage
```

`to_io_spec()` keeps native split labels as metadata, unless you ask for `apply_split=True`. For
multi-source datasets with asymmetric repetitions, bridge one source at a time (`source="X1"`) unless
the sources are uniquely alignable by observation or sample id.

### In R, Octave, JavaScript and Rust

The native bindings prepare supported original sources using the shared Rust
core. Python also provides dataset-specific assembly recipes. To use an already
prepared Python dataset from an IO consumer, write its configuration once:

```bash
n4a-datasets io-spec dryad_walnut_moisture_nir_manual --out walnut.json
```

Each language reads this file:

```r
result <- nirs4all_run(recipe, "walnut.json")
```

```javascript
const result = await run(recipe, 'walnut.json');
```

Octave writes `nirs4all.run(recipe, 'walnut.json')`. From Rust or a shell, the program of Core reads it.
`request.json` holds `{"input": "walnut.json"}`, and the answer has the `dataset` of a run:

```bash
nirs4all-core-archive dataset --input request.json --output dataset.json
```

The configuration names files of this machine: write it again elsewhere.

### Provider access and Dataverse tokens

Each current entry has a publicly listed access path. Provider terms can require a manual
download, credentials or an access request. For the malaria database, supply your own guestbook
answers or the files you obtained from Harvard. See {doc}`PUBLIC_ORIGIN_LOADING`.

For a configured protected Dataverse DOI, pass the token inline or let the package resolve it
from the environment or config file.

```python
ds = n4ad.get("some_private_dataset", token="xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx")
```

`get()` also accepts `root`, `source`, `split`, `instance`, `cache_dir`, `concat`, `guestbook_response`, and `reproduce`
keyword arguments; see its docstring for the full signature.

## CLI (`n4a-datasets`)

The CLI mirrors the dataset lifecycle. Run `n4a-datasets <command> --help` for every flag.

### Inspect and load

```bash
n4a-datasets list                          # list catalog datasets
n4a-datasets list --tier public            # filter by tier / --domain / --spectro-family
n4a-datasets card <id>                      # print one identity card (JSON)
n4a-datasets get <id>                       # load (local-first, else fetch) and print a one-line summary
n4a-datasets get <id> --source X1           # a single source instead of all sources
n4a-datasets get <id> --token <tok>         # access a configured protected Dataverse DOI
n4a-datasets status                         # the dataset-status overview
```

### Author and build the catalog (maintainers)

```bash
n4a-datasets bootstrap <source_tree> [--prune] [--force]   # author one descriptor per v2.0 leaf
n4a-datasets add <raw_source> <id>                          # one raw source -> canonical + card + index
n4a-datasets build-all --source-tree <tree> [--site]        # parallel organize + qualify, then index
n4a-datasets qualify <id> [--anonymize]                     # (re)build one card.json
n4a-datasets catalog                                        # regenerate catalog/datasets.yaml
n4a-datasets index                                          # regenerate the catalog index
n4a-datasets health-check                                   # probe open origins -> catalog/health.json
n4a-datasets site [--out site]                              # render the static catalog site
```

### Publishing protected data (future)

```bash
n4a-datasets publish <id> --collection <alias> --contact-email <addr>
n4a-datasets restrict <id> [--off]
n4a-datasets grant <id> --to "@user"      # quote &group aliases: --to "&group"
n4a-datasets revoke <id> --to "@user"
```

```{admonition} Public data is never re-hosted
:class: warning
Publishing is a **future** capability reserved for **protected** (private / anonymized) datasets on a
personal Dataverse. Public datasets are only ever *linked to their origin* and fetched from there. See
{doc}`PUBLISHING`.
```

## Next steps

- Browse what is available in the {doc}`catalog`.
- Read the {doc}`DESIGN` rationale and the {doc}`ARCHITECTURE` reference.
