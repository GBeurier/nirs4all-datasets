<!-- SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later -->
# Development — Release Process

How each binding of `nirs4all-datasets` is versioned, gated, and published. The
Python wheels + sdist (the optional Python package **with** the embedded native
acquisition core), the Rust crates, the npm WASM package, the Octave/MATLAB zip,
and the source/provenance bundle publish from CI; the R (CRAN / R-universe) leg
attaches a tarball and its registry steps are documented below.

The authoritative Python/C-ABI build workflow is
[`.github/workflows/release-python.yml`](../../.github/workflows/release-python.yml);
the per-surface workflows are `release-crates.yml`, `release-r.yml`,
`release-matlab.yml`, `release-npm.yml`, `release-browser.yml`, and `release-source.yml`. The gates are
`ci.yml`, `version-sync.yml`, `abi-check.yml`, and `docs.yml`.

> **The Rust workspace is the acquisition core's source of truth.** The Python
> package is one binding surface over it: the pyo3 extension
> (`nirs4all_datasets._n4ds`) is built by maturin **into** the
> `nirs4all-datasets` wheel, while the same core also ships as Rust crates, a C
> ABI, a CLI, and other bindings (root [`Cargo.toml`](../../Cargo.toml) +
> [`pyproject.toml`](../../pyproject.toml) `[tool.maturin]`).

> **No macOS deferral (Python / C-ABI).** The acquisition core is **pure-Rust**
> (`serde`/`serde_json`/`sha2`/`hex`/`ureq`/`directories`/`tempfile` — no C system
> library), so it ships **macOS binary wheels** and macOS C-ABI archives alongside
> Linux + Windows with no special handling: their CI build environment
> (cibuildwheel / maturin) has cargo on `PATH`.
>
> **R / CRAN macOS exception.** CRAN's macOS *check* farm runs `R CMD INSTALL`
> with a `PATH` that does **not** include the rustup `~/.cargo/bin`, so the R
> binding's configure / Makevars path **must** search it explicitly or the install
> fails with *"Installation failed"* on every macOS flavor while Linux/Windows
> pass — the cause of the 0.2.0 check failure. This farm-PATH gap is invisible to
> CI (the GitHub Actions macOS runner has cargo on `PATH`); validate the R macOS
> build on `mac-builder.r-project.org` before submitting. See *R → CRAN* below.

## Cross-repository version constraints

nirs4all packages from different repositories accept one tested minor series:
Rust `"0.5"` (`>=0.5.0, <0.6.0`; use `">=1.11, <1.12"` for 1.x), Python
`>=0.5,<0.6` (`>=1.11,<1.12` for 1.x), npm `^0.5.0` (`~1.11.0` for 1.x).
R uses a lower bound with its tested minor series documented. The candidate
train pairs Datasets `0.9.0` with Formats `0.8.0` and IO `0.9.0`. The supported
ranges are declared in the [Rust workspace](../../Cargo.toml), the
[Python extras](../../pyproject.toml) and the
[vendored R manifest](../../bindings/r/nirs4alldatasets/src/rust/Cargo.toml).
The Python IO extra needs cohort support for hyperspectral cubes, marker
matrices and raw text from IO `0.9.0`. The exact source versions selected by
CI and R vendoring are in the [release train](../../release/train-v1.toml).
This repository's crates and bindings stay in lockstep through
[`scripts/bump_version.sh`](../../scripts/bump_version.sh).

In return, a **patch** release of `nirs4all-datasets` is backward compatible and
changes no wire format, byte contract, persisted schema (descriptors, catalog,
manifests), `.n4a` payload semantics, C ABI or shared fixture; any such change
needs at least a **minor** release (for 0.x, every minor is breaking). A
consumer may declare a patch floor when that patch's fix or feature is required. The full policy is
`docs/contracts/release/VERSION_CONSTRAINTS.md` in `nirs4all-ecosystem`.

Enforcement: `scripts/check_release_train.py` refuses a manifest requirement
more precise than the minor of the train and lockfiles that do not resolve the
exact train; `scripts/bump_version.sh --check` keeps internal lockstep; the
C ABI symbol snapshots are checked independently. A guard that fails when a
contract file changes without a minor bump is not automated yet.

## Release integration checkpoint — 6 October 2026

The published `v0.3.10` tag remains at `007d7aaf`, with its original
IO 0.1.12 / Formats 0.2.9 dependency train and source archives. Its R package
already reports 0.3.10; R-universe now follows this immutable tag.

The release commits are integrated into main with the subsequent maintenance
commits. The [release train](../../release/train-v1.toml) describes the source
tree being qualified for the next release. The lockfiles use its declared
owner versions and their resolved registry dependencies. The release build
regenerates the ignored R vendor bundle. Published tags and archives remain
immutable.

## Single source of truth

The canonical version is the **`[workspace.package] version` in the root
[`Cargo.toml`](../../Cargo.toml)** (Cargo SemVer).
`scripts/bump_version.sh` propagates it to every binding manifest, translating the
spelling each ecosystem requires:

| Spelling | Example (`0.3.0`) | Manifests |
|---|---|---|
| Cargo SemVer (verbatim) | `0.3.0` | root `Cargo.toml` `[workspace.package]` + the `[workspace.dependencies]` internal-crate `version`, `bindings/python/Cargo.toml`, `bindings/wasm/Cargo.toml` |
| PEP 440 | `0.3.0` (`alpha.N→aN`, `beta.N→bN`, `rc.N→rcN`; plain `X.Y.Z`→itself) | root `pyproject.toml` `[project] version` |
| R | `0.3.0` (or `X.Y.Z.9000` while developing toward a future release, since CRAN rejects SemVer pre-release suffixes) | `bindings/r/nirs4alldatasets/DESCRIPTION` |

> The npm `bindings/wasm/pkg/package.json` is a **gitignored wasm-pack build
> artifact** (not in version control), so it is **not** a sync target —
> `release-npm.yml` injects the SoT version into the generated package at build
> time.

```bash
scripts/bump_version.sh --check          # exit 1 on any drift (CI gate)
scripts/bump_version.sh --bump X.Y.Z     # rewrite the SoT, then sync
scripts/bump_version.sh                   # sync every manifest to the SoT
```

The C ABI version (`N4DS_ABI_VERSION` in
[`crates/nirs4all-datasets-capi/src/lib.rs`](../../crates/nirs4all-datasets-capi/src/lib.rs),
runtime `n4ds_abi_version()`) bumps **independently** from the
Rust semver, and the `n4ds_` exported-symbol surface is diffed by
`.github/workflows/abi-check.yml`.

## Binding → registry → automation

| Binding | Package | Registry | Automation | Trigger |
|---------|---------|----------|------------|---------|
| Python (analysis + embedded native core) | `nirs4all-datasets` | PyPI | **Automated** — `release-python.yml` (maturin abi3 wheels all-3-OS + sdist) publishes via Trusted Publishing | push tag `v*` (non-pre-release) → PyPI |
| Rust crates | `nirs4all-datasets-core`, `nirs4all-datasets-capi`, `nirs4all-datasets-cli` | crates.io | **Automated** — `release-crates.yml` publishes leaf-first | push tag `v*` (non-pre-release) + `CARGO_REGISTRY_TOKEN` |
| R | `nirs4alldatasets` | **CRAN + R-universe / GitHub Release** | **Build CI-automated** — `release-r.yml` runs `R CMD check --as-cran` across the matrix and attaches the self-contained tarball. R-universe is a one-time registry entry; CRAN submission is the manual web form (see *R → CRAN*). The binding vendors + compiles the Rust core offline (no prebuilt cdylib). | tag push attaches the tarball |
| Octave / MATLAB | `nirs4all-datasets-matlab-octave-<version>.zip` | GitHub Release | **Automated** — `release-matlab.yml` (`git archive HEAD:bindings/matlab`) | push tag `v*` (non-pre-release) |
| JS / WASM | `@nirs4all/datasets-wasm` | npm | **Automated** — `release-npm.yml` (wasm-pack nodejs build, scoped name + provenance, node smoke) publishes via `npm publish` | push tag `v*` (non-pre-release) + `NPM_TOKEN` |
| Browser WASM | `nirs4all-datasets-browser-web-*` + `nirs4all-datasets-browser-web.provenance.json` | GitHub Release | **Automated** — `release-browser.yml` (pinned wasm-pack and Rust toolchain, source-path remapping, receipt of `scripts/stage_browser_release.py`, Node smoke, keyless provenance). A manual run on a tag gives the same files as a workflow artifact and writes no Release | push tag `v*` (non-pre-release) |
| Source + provenance | — | GitHub Release | **Automated** — `release-source.yml` (reproducible git-archive tar.gz + zip, CycloneDX SBOM, `SHA256SUMS`, keyless Sigstore provenance) | push tag `v*` (non-pre-release) |

## Exact release artifacts — what each binding ships, and where to upload it

The **GitHub Release** hosts Python wheels and the sdist, the R source tarball,
the MATLAB/Octave source archive, C ABI archives, the browser bundle and the
source artifacts. Find the npm package and Rust crates in their registries.
The Python wheel includes `catalog/datasets.yaml` for discovery,
`catalog/withheld.yaml` for discovery holds and `catalog/index.json` for
acquisition. The Release asset `index.json` is a copy of that contract and is
listed in `SHA256SUMS`.

| Binding | Registry | Exact file(s) | Upload |
|---|---|---|---|
| Python `nirs4all-datasets` | PyPI | `nirs4all_datasets-<version>-*.whl` (maturin abi3 wheels: Linux + macOS + Windows, the embedded `_n4ds` core + the bundled `catalog/index.json`) + `nirs4all_datasets-<version>.tar.gz` (maturin sdist) | **Automated** — Trusted Publishing, *no manual upload* |
| Rust crates | crates.io | the 3 workspace crates (`nirs4all-datasets-core` / `nirs4all-datasets-capi` / `nirs4all-datasets-cli`) | **Automated** — `cargo publish`, leaf-first |
| R `nirs4alldatasets` | CRAN / R-universe / Release | **`nirs4alldatasets_<version>.tar.gz`** (self-contained source tarball) | **Automated to the Release** (R-universe builds from Git via `.prepare`); **CRAN** is the manual web form — see *R → CRAN* |
| Octave / MATLAB | GitHub Release | `nirs4all-datasets-matlab-octave-<version>.zip` (the `bindings/matlab` subtree) | **Automated** — `release-matlab.yml` |
| JS / WASM `@nirs4all/datasets-wasm` | npm | the staged `pkg-node/` package (via `npm publish`) | **Automated** — `release-npm.yml` (needs `NPM_TOKEN` + the `@nirs4all` scope) |
| C-ABI archive | GitHub Release | `nirs4all-datasets-capi-<os>.tar.gz` (lib + `nirs4all_datasets.h` + LICENSE), Linux/macOS/Windows | **Automated** — `release-python.yml` |
| Browser WASM | GitHub Release | the wasm-pack `web` target as `nirs4all-datasets-browser-web-<file>` (`nirs4all_datasets_wasm.js`, `.d.ts`, `_bg.wasm`, `_bg.wasm.d.ts`; nested paths flattened with `__`) plus the `nirs4all.owner-browser-release.v1` receipt that nirs4all-web pins | **Automated** — `release-browser.yml` |
| Source + provenance | GitHub Release | `nirs4all-datasets-<version>-src.tar.gz` · `…-src.zip` · `nirs4all-datasets-<version>.cdx.json` (SBOM) · `index.json` · `SHA256SUMS` | **Automated** — `release-source.yml` |

## Pre-release gates (release blockers)

Run these before tagging or publishing anything:

0. **Exact V1 dependency train** — the machine-readable contract is
   [`release/train-v1.toml`](../../release/train-v1.toml). The offline check
   `python scripts/check_release_train.py` proves that the root Cargo manifest,
   Python `[io]` extra and vendored R manifest declare the supported minor
   series, and that the Python/WASM lockfiles and root lockfile resolve its
   exact versions. `python scripts/check_release_train.py --release --check-registry`
   also verifies those exact crates and the selected IO facade/core dependency
   closure on crates.io. Run `python scripts/check_pypi_train.py` to require
   non-yanked PyPI distributions of the exact Formats and IO versions used by
   `[io]`. Python publication also requires each runner's wheel smoke to install
   that wheel with `[io]` and the exact train, import `_n4ds` and call `info`
   from outside the checkout. The registry check remains
   **HOLD** until the upstream
   release order has completed; a sibling checkout or path dependency is not
   evidence that a downstream registry artifact can resolve. Every automated
   public-publish/upload path runs this fail-closed gate, while ordinary dry-run
   artifact builds remain usable during staging. On a Datasets release tag,
   `scripts/ensure_rust_deps.sh` (and the R `configure` vendoring) also checks
   out each sibling's exact dependency tag from `release/train-v1.toml` and
   rejects a tag/version mismatch; moving sibling
   default branches are never release inputs. The immutable `v0.3.10` artifacts
   retain their original IO 0.1.12 / Formats 0.2.9 train. A future publication of
   the current dependency train must bump the package version and update the
   contract before these gates; existing registry versions are not replaced.
1. **Version sync** — `scripts/bump_version.sh --check`. The canonical version
   lives in the root `Cargo.toml` `[workspace.package] version`; the script syncs
   it into every tracked binding manifest (the `[workspace.dependencies]`
   internal-crate versions used for crates.io resolution, the two binding Cargo
   manifests, the PEP 440 root `pyproject.toml`, and the R `DESCRIPTION`).
   **Bump with** `bump_version.sh --bump X.Y.Z[-pre]`. Enforced in CI by
   `version-sync.yml`.
2. **Green gate**
   - **Rust** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets
     --all-features -- -D warnings`, and `cargo test --workspace --all-features`.
     Run the Python, R, WASM and Octave binding checks for the release candidate.
     The Linux ABI job and MATLAB/Octave packaging workflow use
     [`bindings/matlab/build_and_test.sh`](../../bindings/matlab/build_and_test.sh)
     to build the C ABI and run the offline MEX smoke with Octave.
   - **Python** `ruff check .`, `mypy --config-file pyproject.toml src`,
     `python catalog/scripts/validate.py` (+ `--check-publish`), and
     `pytest -m "not network"`. The
     [catalog guard](../../catalog/scripts/check_catalog.py) checks regeneration
     of both catalog indexes and the acquisition contracts.
   - **Public Pages** follow the [build and audit commands](../../prototype/README.md#public-pages-build).
     The [Pages workflow](../../.github/workflows/docs.yml) runs the projection,
     frontend build, static audit, literature tests and Chromium smoke on pull
     requests. On `main`, it deploys the same artifact that passed those checks.
3. **C ABI sanity** — the committed
   `crates/nirs4all-datasets-capi/include/nirs4all_datasets.h` matches the current
   surface; the `n4ds_` exported-symbol set matches
   `crates/nirs4all-datasets-capi/abi/expected_symbols_*.txt`
   (`tests/abi_surface.rs` locally, `abi-check.yml` in CI). Bump
   `N4DS_ABI_VERSION` only on an ABI change.

## Tag-to-release flow

1. `scripts/bump_version.sh --bump X.Y.Z` (rewrites the SoT + syncs every
   manifest). Refresh the three Cargo lockfiles before running the version and
   dependency-train checks.

   ```sh
   cargo metadata --format-version 1 --manifest-path Cargo.toml >/dev/null
   cargo metadata --format-version 1 --manifest-path bindings/python/Cargo.toml >/dev/null
   cargo metadata --format-version 1 --manifest-path bindings/wasm/Cargo.toml >/dev/null
   scripts/bump_version.sh --check
   python scripts/check_release_train.py --release --check-registry
   python scripts/check_pypi_train.py
   ```

2. Verify the green gate locally (both halves above) and confirm
   `catalog/index.json` + `catalog/datasets.yaml` are regenerated and committed.
3. Commit, then tag: `git tag vX.Y.Z && git push origin main vX.Y.Z`.
4. CI builds wheels + sdist + C-ABI archives + crates + npm package + R tarball +
   Octave/MATLAB zip + source/SBOM bundle, then — **for a non-pre-release tag** —
   publishes to PyPI / crates.io / npm and cuts the GitHub Release.

**Pre-release tags** (anything containing `-`, e.g. `vX.Y.Z-alpha.N`) are
**excluded from publishing**: every publish job gates on
`!contains(github.ref_name, '-')`, so a pre-release never reaches a registry or
cuts a public Release. To publish a pre-release to PyPI, tag it with the PEP
440 spelling (`vX.Y.ZaN`) — `publish-pypi` validates that the tag minus `v` equals
the built wheel/sdist version, but the production-only auto-publish check
additionally requires a plain `vX.Y.Z`.

`workflow_dispatch` runs build/dry-run jobs only; the PyPI publish also gates on
`github.event_name != 'workflow_dispatch'`, the crates publish dry-runs by default
(`dry_run` input), and the npm publish gates on `inputs.publish == true`.

---

## Gated / maintainer one-time setup

### Python → PyPI (Trusted Publisher)

`release-python.yml`'s `publish-pypi` uses PyPI Trusted Publishing (OIDC,
`id-token: write`) — no API token. One-time maintainer setup at
<https://pypi.org/manage/account/publishing/>:

| Field | Value |
|---|---|
| PyPI Project Name | `nirs4all-datasets` |
| Owner | `GBeurier` |
| Repository name | `nirs4all-datasets` |
| Workflow filename | `release-python.yml` |
| Environment | **`pypi`** |

> The `publish-pypi` job runs in the GitHub `pypi` environment, so the OIDC token
> carries an `environment: pypi` claim — the Trusted Publisher MUST be created with
> **Environment = `pypi`**. A publisher whose Environment field differs (blank or
> anything else) fails with `invalid-publisher`. Because the project does not exist
> on PyPI yet, create this as a **pending publisher** (same form, at the URL
> above). **One convention across the whole ecosystem: Environment = `pypi`**
> (identical to `nirs4all-formats` / `nirs4all-io` / `nirs4all-methods`).

### Rust → crates.io

`release-crates.yml` publishes the three workspace crates leaf-first
(`nirs4all-datasets-core → nirs4all-datasets-capi → nirs4all-datasets-cli`). The
internal crate carries an explicit `version` in the root
`[workspace.dependencies]` (alongside `path`) so each published crate resolves its
in-tree dependency from crates.io; the workflow's `sleep 30` lets the sparse index
catch up between crates. The dispatch dry-run verifies core with `cargo publish
--dry-run` against crates.io, then runs `cargo package --workspace` to assemble
and build all three packages together. Workspace packaging can resolve the new
core from the packages being prepared; it does not prove that the new core is
already available on crates.io or that downstream publish dry-runs would pass.
One-time: generate a crates.io API token with publish-new + publish-update scope
and add it as the GitHub Actions secret `CARGO_REGISTRY_TOKEN`. Validate first
with the `workflow_dispatch` dry-run (`dry_run = true`). The real publish fires
only on a non-pre-release `vX.Y.Z` tag;
crates.io is immutable, so a bad version can only be **yanked**, never replaced.

> The pyo3 binding crate `nirs4all-datasets-py` (`bindings/python`) is **excluded
> from the cargo workspace** and **not** published to crates.io — it is built by
> maturin into the PyPI wheel, not consumed as a crate.

### JS → npm (`@nirs4all/datasets-wasm`)

`release-npm.yml` builds the wasm-pack `nodejs` target, pins the scoped name +
provenance in the generated `package.json`, runs the committed Node smoke
including `n4ds` CLI parity for `resolve`, and publishes via `npm publish`.

One-time: own the `@nirs4all` scope on [npmjs.com](https://www.npmjs.com) (*Add
Organization* → create the free org `nirs4all`), generate a granular
**Automation** token with read+write on the `@nirs4all/datasets-wasm` package, and
add it as the GitHub Actions secret `NPM_TOKEN`. Provenance
(`publishConfig.provenance = true`) needs `id-token: write` (already set) and a
public repo.

> **WASM scope caveat (`migration_ABI_C.md` §4).** The WASM binding is scoped to
> **metadata + small public datasets**: Dataverse emits CORS only when the
> instance is configured to, the S3/CDN serving the bytes needs its own bucket
> CORS, there is no real filesystem (→ OPFS/IndexedDB, bounded), and large
> datasets are impractical in the browser. The npm package is published all the
> same; the README documents the constraint.

### R → R-universe (registration)

R-universe builds binaries (Windows/macOS/Linux) straight from Git — no review, no
submission. Users then
`install.packages("nirs4alldatasets", repos = "https://gbeurier.r-universe.dev")`.

- **Registry repo**: public `GBeurier/GBeurier.r-universe.dev` with a
  `packages.json` entry:
  ```json
  { "package": "nirs4alldatasets", "url": "https://github.com/GBeurier/nirs4all-datasets", "branch": "<exact release commit>", "subdir": "bindings/r/nirs4alldatasets" }
  ```
- The registry pins the package to an exact commit. After each qualified release,
  advance only its `branch` field to that release commit and verify the served
  R-universe package and checks. Preserve unrelated package pins.
- **GitHub App** (one manual browser step): install
  <https://github.com/apps/r-universe> on the `GBeurier` account.
- **Verify**: watch <https://gbeurier.r-universe.dev> (it *shows* the
  `R CMD check` result but, unlike CRAN, does not block on a NOTE/WARNING).

> **R-universe runs the same self-contained build.** The package's `.prepare`
> hook runs `N4DS_R_VENDOR=1 ./configure` before `R CMD build`, so R-universe's
> from-Git build vendors + compiles the Rust core offline exactly like CRAN — it
> needs **no** prebuilt cdylib on its builders. The `subdir` in `packages.json`
> is `bindings/r/nirs4alldatasets` (the package root).

### R → CRAN (submission)

> **The R binding is CRAN-self-contained.** It is a C shim (`src/n4ds.c`) that
> **vendors and compiles** the `nirs4all-datasets` Rust core into a static library
> at install time and links it into `nirs4alldatasets.{so,dll}` — no prebuilt
> `libnirs4all_datasets_capi`, no `N4DS_CAPI_DIR`, no network. `./configure`
> (`N4DS_R_VENDOR=1`) copies the workspace crates into `src/rust/vendored/`,
> `cargo vendor`s the crates.io closure into `src/rust/vendor.tar.xz` (pruning the
> never-linked Windows import-lib blobs), and `src/Makevars(.win)` build it offline
> (`cargo build -p nirs4all-datasets-capi --release --offline`). The source tarball
> is currently about 24.7 MB and requires an explicit CRAN size exception. A
> release candidate is CRAN-ready only after the exact generated tarball passes
> `R CMD check --as-cran` with 0 ERRORs and 0 WARNINGs, including the macOS
> toolchain-discovery path.
> `release-r.yml` runs the full `R CMD check --as-cran` matrix and attaches the
> tarball to the Release.

CRAN submission is a **manual web form** with human review. Get the self-contained
source tarball (from the Release, or `N4DS_R_VENDOR=1 ./configure` then
`R CMD build bindings/r/nirs4alldatasets`), then upload **only**
`nirs4alldatasets_<version>.tar.gz` at <https://cran.r-project.org/submit.html>:

| Field | Value |
|---|---|
| Your name | `Gregory Beurier` |
| Your email | **`gregory.beurier@cirad.fr`** — must match the `Maintainer` (`cre`) in `DESCRIPTION` **exactly** |
| Upload | `nirs4alldatasets_<version>.tar.gz` (the R source tarball only — never a binary, the repo zip, or the Python sdist) |
| Optional comment to CRAN | **paste the block below** |

**Paste-ready CRAN submission comment:** use
`bindings/r/nirs4alldatasets/cran-comments.md` from the exact release commit.
That file is the single reviewer-facing source of truth for the archived-package
update, source-tarball size exception, bundled Rust notices, tested toolchains,
and manual mac-builder / win-builder / R-hub gates.

> **CRAN version note:** CRAN rejects SemVer pre-release suffixes. Submit only a
> plain `X.Y.Z` R package built from the matching `vX.Y.Z` release commit.

---

## Rollback / yank

PyPI wheels and crates.io crates are immutable. **Yank** a bad release (the PyPI
web UI / `cargo yank --version X.Y.Z <crate>`) so it is unavailable to new installs
without breaking existing pins. For npm, `npm deprecate`. For the GitHub Release,
`gh release delete vX.Y.Z` and re-run `release-source.yml` for a corrected tag.

> Canonical file digests in a tagged `catalog/index.json` identify the expected
> bytes and support verification of existing caches. Hosted entries additionally
> carry a version pin. The shipped index has no hosted canonical downloads.
> Correct a dataset at its origin, advance `versions.content` and publish a new
> index when the bytes change.

## Operational notes

- **crates.io requires a valid SPDX expression.** This repo uses
  **`CECILL-2.1 OR AGPL-3.0-or-later`** in `[workspace.package].license`, which
  crates.io accepts verbatim. Every binding manifest carries the same expression;
  the R package spells it `CeCILL-2.1 | AGPL (>= 3)`.
- **crates.io rate-limits NEW crates** (burst ~5, then throttled). Publishing the
  three new names at once can fail with `429 — too many new crates`; wait for the
  stated reset and re-run `release-crates` (already-uploaded crates skip; only the
  pending leaf re-publishes).
- **Verify crates.io with a `User-Agent` header** — the API returns nothing without
  one, so a *successful* publish can look "absent". The `cargo publish` log line
  `Published <crate> at registry crates-io` is the source of truth.
- **Pre-release versions don't auto-publish.** Tags containing a SemVer
  pre-release suffix are gated out of every publish job. Bump to a plain
  `vX.Y.Z` and refresh the lockfiles before releasing.
- **Network tests are gated.** The conformance/parity `fetch` jobs hit the
  RDG/CIRAD sandbox under the `network` pytest marker / a `network`-gated CI leg;
  the default suite injects a fake `HttpSession` and touches no network.
