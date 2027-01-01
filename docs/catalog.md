# Dataset catalog

The catalog is the heart of nirs4all-datasets: a git-tracked set of descriptors and machine-generated
identity cards, one per curated dataset. Every entry is **version-pinned** and **provenance-rich**, and
its heavy bytes are downloaded on demand from the dataset's **origin** — never re-hosted here.

## How a dataset is described

Each dataset carries:

- **Sources (X), `1..n`** — one spectral block per instrument, kept separate, with its own axis unit
  and range. Multi-instrument datasets keep each block as its own source; sources are aligned by
  **sample identity**, never by row position.
- **Variables (Y + metadata), `0..n`** — every column is a *potential* target. A target is flagged
  only when the origin declares one; X-only / metadata-only datasets are valid, and no target is ever
  invented.
- **Splits** — native train/test/fold partitions are recorded so you can reproduce a paper's split,
  but they are **documented, never auto-applied**.
- **Tier** — `public` meets open publication requirements. `public_origin` identifies a publicly
  listed dataset whose provider controls access and reuse. Catalog listing grants no redistribution
  rights for the assembled copy. `private` is reserved for records without a public access path.
  `anonymized` masks variable names and normalizes numeric targets.
- **Versions** — a **content** version (bumps when the bytes change) and a **metric-protocol** version
  (lets cards be re-qualified under a new protocol without rebuilding the data).

Each generated card bundles descriptive statistics, per-source / per-variable dataviz, an MLCommons
**Croissant** JSON-LD record, and a **Datasheet** (`card.md`).

## Browse what is available

The current, generated overview of every catalogued dataset — its state, whether it is materialized,
its origin, distribution, and human-validation status — lives in the **{doc}`DATASET_STATUS`** page.
The catalog shows access independently of tier. A direct route has a supported recipe. An external
route takes you to the provider for its ordinary download or preparation steps. A gated route
requires credentials, restricted access, an access request or a guestbook response. Archive notices
identify historical resources. Consult the provider for current availability and terms.

The installed package lists the catalog snapshot shipped with that release, including sample counts
and card availability recorded when it was assembled. A registry selected with `--root` or the
Python `root` argument supplies its own catalog. A registry with only a download index provides
descriptor-derived summaries and any locally available card metadata.

The public catalog, Python `list()` and CLI `list` omit entries placed on hold by that catalog's
`catalog/withheld.yaml`. The catalog assembly and download index keep the historical records
for maintenance. Locally registered cohorts remain discoverable.

List and inspect the catalog with:

```bash
n4a-datasets list                 # discoverable catalog entries
n4a-datasets list --tier public   # filter by tier / domain / spectro-family
n4a-datasets card <id>            # one dataset's identity card
```

or from Python:

```python
import nirs4all_datasets as n4ad

n4ad.list(tier="public")
n4ad.card("corn_eigenvector_nir")
```

See {doc}`getting_started` for downloading and loading a dataset.
