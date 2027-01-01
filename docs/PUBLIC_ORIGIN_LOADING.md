# Loading public datasets from their origins

Install `nirs4all-datasets` and call `get()` from any directory. The wheel contains
the catalog and 330 public-origin recipes. A repository checkout,
the CIRAD source bundle, and historical `convert_*.py` files are unnecessary.

```bash
pip install 'nirs4all-datasets[nirs4all]'
```

```python
import nirs4all_datasets as bank

dataset = bank.get("dryad_walnut_moisture_nir_manual")
X = dataset.x()
y = dataset.y()
model_data = dataset.to_nirs4all()
```

`get()` downloads original resources from the recorded providers, reads them
with the existing native readers or table libraries, joins their identifiers,
and writes local canonical Parquet. The cache retains original resources and
an `origin-pull.json` record with stable origin URLs, runtime layout, warnings,
and output checksums. Cached canonical files are checked before reuse.
Original sample identifiers and native partitions are retained where available.
No dataset bytes are hosted by this project.

There are 329 recipes without a personal-profile requirement, and one Harvard
malaria recipe requiring explicit guestbook responses. Provider availability,
terms, and rate limits still apply. HTTP 429 is retried with backoff; if the
provider continues refusing requests, the exception is reported to the caller.
The ChEMBL recipe selects `Raman-ChEMBL-part1.db` from
[Figshare version 3](https://doi.org/10.6084/m9.figshare.28593698.v3).
It checks the original file's 4,998,307,840 bytes and pinned SHA-256 on both
local import and download.

## Choose a representation

The catalog lists both the open `public` tier and the `public_origin` tier. Each dataset has its own
provider access path. Where a recipe supports retrieval, the Python library can contact the provider.
For other entries, follow the provider link and supply an accepted local copy when available.
The provider's terms govern use and access. Listing a `public_origin` dataset grants no rights
to redistribute its assembled copy. A private content service is a separate, explicitly selected source.

| Python call | Result |
| --- | --- |
| `bank.get(key)` | A prepared spectral dataset, or the original IO cohort for a local multimodal dataset |
| `bank.get(key, output="raw")` | Tuple of original file paths in the cache, before preparation |
| `bank.get(key, output="io")` | An IO DatasetPackage for canonical spectra, or the local IO multimodal cohort |
| `bank.get(key, output="nirs4all")` | A SpectroDataset for canonical spectra, or the local IO multimodal cohort |
| `bank.get(key, output="standard", out_dir="export")` | A new directory of interoperable files with a versioned index and SHA-256 per file |

Install the `[io]` extra for explicit IO specifications and the `[nirs4all]` extra for SDK use. Some recipes require both. The raw route selects the resources used by the recipe. A record with only an original-file route may provide a subset, an auxiliary table or an archive requiring additional preparation. Inspect the resource list with `bank.retrieve(key, prepare=False)`. A downloaded file alone establishes neither the target definition nor the sample joins.

For OSSL v1.2 direct-file inventories, a single route includes the spectra,
soil laboratory results and site table. Separate provider records retain their
individual routes. For example, `bank.retrieve("cirad_madagascar_organic_resources_asd_visnir", prepare=False)`
selects the first DOI and lists the second DOI under `unselected_routes`.
Pass `route_id="origin_002"` to retrieve that record. For this selection
`get(..., output="raw")` warns about the other available route.

The standard export keeps a table per spectral source with native observation and sample keys. It records variables and declared splits separately. For IO cohorts, read `samples.csv` for alignment and source presence. Missing labels have blank cells and a separate target mask. Time series retain their time coordinates or step indices. Markers use CSV. Compatible grayscale and RGB images use lossless PNG. Cubes and arrays that would lose information in PNG use NPY with pickle disabled. `index.json` identifies the representation, axes, units, shapes and file hashes under `nirs4all.datasets.standard` version 1. Treat this directory as a local export subject to the source terms.

## Use files obtained from a provider

Run `n4a-datasets access S0002 --open` to visit the provider in your browser. For an origin with a packaged recipe, keep the original filenames in a dedicated directory. One file can also be supplied directly for a single-file recipe. No web request, form submission or automatic download occurs when `path` is set.

```python
import nirs4all_datasets as bank

key = "huelva_citrus_leaf_nitrogen"
dataset = bank.get(key, path="downloads/reproducibility_package.zip")
folder = bank.export_standard(dataset, "citrus-export")
```

The same origin reader runs for local and downloaded inputs. After a successful import the library registers the verified canonical copy in the chosen cache. A subsequent call without a path first checks the registry root's own canonical dataset, then the registered copy. An explicit path takes precedence over both. A structured record can also accept a matching standardized v2 bundle with `dataset_card.json`, X tables and the associated variables. No source scripts are executed.

On reuse, the library checks the registered manifest and canonical file sizes and SHA-256 hashes. Within one process it can reuse a digest while the file identity, size and timestamps match. For imported original files it also compares the recipe fingerprint in the pinned manifest with the current descriptor, package version and recipe sources. The checkout and installed index use the same normalized retrieval plan, so a matching descriptor and recipe can share a registered copy across registry roots. If the recipe changed, repeat `get(key, path=...)` with the originals. If the registered directory was moved or deleted, restore it, register its new location with `register_local()`, or remove the receipt named in the error to resume normal lookup.

For other layouts, give IO an explicit specification. Each source input is a relative file inside the selected directory. Without a local path, inputs must match unique filenames among the selected original resources. The following example describes a file that contains only wavelength columns with comma delimiters. Adapt the roles and identifiers to the actual files.

```python
spec = {"sources": [{
    "id": "X", "role": "features", "modality": "spectroscopy",
    "input": "spectra.csv", "params": {"delimiter": ",", "header_unit": "nm"},
}]}
package = bank.get(key, path="authorized-files", io_spec=spec, output="io")
```

Prefer the instrument originals when present. Recipes use the native nirs4all-formats readers for supported vendor files such as OPUS and SPC. For individual instrument files, `bank.export_signals(["scan.0"], "signals")` writes one coordinate/value CSV per one-dimensional signal. The index preserves per-signal grids, units, record metadata, quality flags and reader provenance. This operation does not assemble a cohort or infer labels.

## Budget and verify downloads

Known volumes of at least 1 GiB emit `LargeDownloadWarning`. Unknown sizes can still be large. Set `max_total_bytes` for a transfer budget. Extraction, intermediate tables, the canonical cache and optional copies require additional disk space. The Rust client streams to temporary files, verifies declared hashes and sizes, and resumes interrupted transfers with a strong ETag or an expected SHA-256. A server that ignores a range causes a full restart. A login page cannot stand in for a binary file. HTTP 401 and 403 do not trigger credential changes.

```bash
n4a-datasets get S0002 --output raw --max-total-bytes 10000000
n4a-datasets get S0002 --path downloads/reproducibility_package.zip --output standard --out-dir export
```

For a private service, use `server_url` with a project credential. The default result is a verified MaterializedDataset. Raw output returns the service record's files, which may themselves be prepared. IO, SDK and standard outputs require the declared IO Dataset payload profile. The IO and SDK routes preserve that Dataset. A denied or missing record stops the request, including with a warm cache. See [project service](PROJECT_SERVICE.md).

## Maintain private references

Use a private filesystem or mounted directory with enough space. Snapshot creation copies files explicitly. The site and ordinary downloads never create a reference automatically. Supply the catalog slug and the selected files, not a general download directory.

```python
files = bank.get(key, output="raw")
version = bank.snapshot(key, files, store="/mnt/private/references")
report = bank.compare_reference("fresh-download", version)
print(report)
if report["matches"]:
    dataset = bank.get(key, path="fresh-download", reference=version)
```

`bank.fingerprint(files)` computes the same manifest without copying. A v1 reference contains `originals/` and `reference.json`. Its snapshot SHA-256 identifies the exact inventory, including archive bytes. Its content SHA-256 compares sorted paths and file digests, including the uncompressed members of ZIP files. Recompression and member ordering may change the snapshot without changing the content. A pinned ZIP can be replaced during local preparation only when the trusted reference matches the recipe pin and the original and new member inventories agree.

Obtain a fresh authorized copy separately for each check. Reusing the ordinary download cache can hide upstream changes. Compare with `n4a-datasets compare-reference NEW_DIRECTORY SNAPSHOT_DIRECTORY`. The report lists additions, missing files, changes and repacked archives. Changed content exits with code 1. Review the differences and any recipe or content-version changes manually before creating a new version with `n4a-datasets snapshot DATASET_ID DIRECTORY --store STORE`. Earlier versions remain in place. Creating a reference never changes the pins in a released recipe.

## Preparing cached ZIP files

For raw retrieval routes, `retrieve_raw` stages a fresh extraction before replacing
the previous one. Allow enough disk space for both copies during an update.
`prepare_raw` checks the pinned SHA-256 when provided. It selects the requested
members from the current ZIP directory and checks the length and CRC32 of
each extracted file. This detects a stale extraction even if the filename
stayed the same. A required mismatch stops preparation. A failed optional
archive contributes no files. Retrieve the archive again to refresh the cache.

## December study sources

Use [study discovery](STUDIES.md) to check the source page before downloading.
For recipes using vendor files or SISpec NetCDF tables, install
`nirs4all-datasets[io]`. The coffee RAR5 reader requires a system installation
of libarchive with RAR5 support. Provider files and temporary extraction space
can greatly exceed the size of the processed dataset.

## Optional Harvard guestbook profile

For the malaria database, pass your own answers using `guestbook_response`.
Without them, the package gives the guestbook link and the filenames for offline preparation. It never invents an identity or prompts interactively inside
the Python API. Other datasets do not require this argument.

Create a local JSON file containing the Harvard `guestbookResponse` object:

```json
{
  "name": "YOUR NAME",
  "email": "YOUR EMAIL",
  "institution": "YOUR INSTITUTION",
  "position": "YOUR POSITION",
  "answers": [
    {"id": 231, "value": "YOUR INITIALS"},
    {"id": 510, "value": "Other"},
    {"id": 509, "value": "YOUR INTENDED USE"}
  ]
}
```

Check the original [guestbook schema](https://dataverse.harvard.edu/api/guestbooks/293)
for current choices and requirements. These responses are sent to Harvard only
when you explicitly request the corresponding download; they are not written
to the provenance record. Keep your profile file outside version control.

```python
import json
from pathlib import Path

profile = json.loads(Path("my-guestbook.json").read_text())
dataset = bank.get("harvard_dataverse_malaria_anopheles_gambiae_nir", guestbook_response=profile)
```

The CLI accepts the same object with `--guestbook-response my-guestbook.json`.
The Harvard forage archive has an optional-only guestbook and accepts empty
answers without personal information.

## Representation and scientific corrections

Fresh assembly preserves the original tables and is not promised to reproduce
the bytes of old standardized exports. Historical canonical checksums are not
used to certify a newly assembled representation.

- ChEMBL provides frequencies and IR/Raman peak intensities, without a
  trustworthy broadening parameter. The recipe exposes padded native peak lists
  for 50,000 molecules, with mode index as the source axis and exact frequencies
  in metadata. It does not generate an assumed broadened 512-point spectrum.
  Five inherited annotation fields absent from the SQLite resource remain null:
  compound name, molecular formula, InChI, InChIKey, and compound class.
- PMMA measurements describe 50 and 73 micrometre film thicknesses. The target is
  `film_thickness_um`; the original files do not provide sample temperatures.
- The Fairdata cartilage recipe joins zero-padded sample IDs to their targets;
  targets are not silently replaced with missing values.
- Original additional or unlabeled observations are retained: tree tissue
  1,270, tree girdling 2,737, sea cucumber 62, and coffee drying 76. Gastropod
  spectra retain the union of 2,482 original wavelengths with missing values
  where an observation did not measure a wavelength; no interpolation is added.

The packaged recipes assemble datasets in Python. Rust, C, R, and WASM clients
can inspect the same catalog and use native acquisition contracts; these clients
do not execute the Python dataset recipes.
