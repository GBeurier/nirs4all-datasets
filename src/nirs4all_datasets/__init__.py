"""nirs4all-datasets — store, qualify, and serve curated RAW NIRS reference datasets.

Data bytes live at each dataset's origin (a data Dataverse / Zenodo / vendor archive); descriptors and
generated metadata live in git; datasets are fetched on demand and cached locally (pooch-style). This
package reuses ``nirs4all`` (optional ``[nirs4all]`` extra) for the card metrics + the ``to_nirs4all``
bridge, and never re-implements NIRS or IO logic; the catalog, ``get()``/``NirsDataset`` readers and the
site work without it.

The consumer entry point is :func:`get`, which resolves a dataset (local-first, else fetch by DOI or
open origin) and returns a :class:`~nirs4all_datasets.dataset.NirsDataset` wrapping the local canonical
form. Heavy dependencies (numpy / pyarrow / nirs4all) are imported lazily, so ``import
nirs4all_datasets`` stays cheap.
"""
from __future__ import annotations

from collections.abc import Sequence
from importlib import import_module
from importlib.metadata import PackageNotFoundError, version
from pathlib import Path
from typing import TYPE_CHECKING, Any, Literal, TypedDict, Unpack, overload

from nirs4all_datasets.config import Settings, get_settings
from nirs4all_datasets.local import register_local
from nirs4all_datasets.multimodal import save_multimodal
from nirs4all_datasets.references import compare_reference, fingerprint, snapshot
from nirs4all_datasets.volume import LargeDownloadWarning

if TYPE_CHECKING:  # type hints only; runtime resolves these lazily to keep import light
    from nirs4all_io import Dataset, MultimodalDataset

    from nirs4all_datasets.dataset import NirsDataset
    from nirs4all_datasets.project_client import MaterializedDataset
    from nirs4all_datasets.public_client import PublicMaterializedDataset

class _DeliveryOptions(TypedDict, total=False):
    root: str | Path
    source: str | None
    split: str | None
    token: str | None
    instance: str | None
    cache_dir: str | Path | None
    concat: bool
    reproduce: bool
    guestbook_response: dict[str, Any] | None
    server_url: str | None
    token_file: str | Path | None
    version: str | None
    record_id: str | None
    content_sha256: str | None
    timeout: float
    ca_file: str | Path | None
    path: str | Path | None
    io_spec: dict[str, Any] | None
    max_total_bytes: int | None
    reference: str | Path | None


try:
    __version__ = version("nirs4all-datasets")
except PackageNotFoundError:  # running from a source checkout without install
    __version__ = "0.1.0.dev0"


@overload
def get(
    name: str, *, root: str | Path = ".", source: str | None = None, split: str | None = None, token: str | None = None,
    instance: str | None = None, cache_dir: str | Path | None = None, concat: bool = True, reproduce: bool = False,
    guestbook_response: dict[str, Any] | None = None, server_url: None = None, path: str | Path | None = None,
    reference: str | Path | None = None, max_total_bytes: int | None = None, output: Literal["dataset"] = "dataset",
) -> NirsDataset | MultimodalDataset: ...


@overload
def get(
    name: str, *, server_url: str, token: str | None = None, token_file: str | Path | None = None, cache_dir: str | Path | None = None,
    version: str | None = None, record_id: str | None = None, content_sha256: str | None = None, timeout: float = 30.0, ca_file: str | Path | None = None,
    max_total_bytes: int | None = None, output: Literal["dataset"] = "dataset",
) -> MaterializedDataset: ...


@overload
def get(name: str, *, output: Literal["raw"], **kwargs: Unpack[_DeliveryOptions]) -> tuple[Path, ...]: ...


@overload
def get(name: str, *, output: Literal["standard"], out_dir: str | Path, **kwargs: Unpack[_DeliveryOptions]) -> Path: ...


@overload
def get(name: str, *, output: str, out_dir: str | Path | None = None, **kwargs: Unpack[_DeliveryOptions]) -> Any: ...


def get(
    name: str,
    *,
    root: str | Path = ".",
    source: str | None = None,
    split: str | None = None,
    token: str | None = None,
    instance: str | None = None,
    cache_dir: str | Path | None = None,
    concat: bool = True,
    reproduce: bool = False,
    guestbook_response: dict[str, Any] | None = None,
    server_url: str | None = None,
    token_file: str | Path | None = None,
    version: str | None = None,
    record_id: str | None = None,
    content_sha256: str | None = None,
    timeout: float = 30.0,
    ca_file: str | Path | None = None,
    path: str | Path | None = None,
    output: str = "dataset",
    out_dir: str | Path | None = None,
    io_spec: dict[str, Any] | None = None,
    max_total_bytes: int | None = None,
    reference: str | Path | None = None,
) -> Any:
    """Resolve a catalog dataset and return it as a :class:`NirsDataset` (local-first, else fetch).

    Local cohorts created with save_multimodal() return IO's MultimodalDataset, preserving source shapes.
    The bundled catalog works without a checkout. Current local canonical data are reused;
    packaged public recipes otherwise download and assemble original resources. Protected Dataverse records
    require a Dataverse token. Manual origins provide access instructions. The optional ``guestbook_response`` supplies a profile
    only when an origin requires one. With
    ``reproduce=True``, an un-fetchable dataset is re-ingested from an OPEN origin via nirs4all-io (a
    reproduction; needs the ``[io]`` extra). See :func:`nirs4all_datasets.access.get`.

    Supply ``path`` to apply the recipe offline to original files or a standardized bundle.
    ``output="raw"`` returns paths without preparation, ``"standard"`` writes an interchange
    directory at ``out_dir``, ``"io"`` and ``"nirs4all"`` delegate to the corresponding owner.
    An explicit ``io_spec`` binds source inputs to relative filenames. ``reference`` pins
    local recipe inputs against a private snapshot. ``max_total_bytes`` bounds downloads.

    With explicit ``server_url``, resolve an authenticated project record at
    ``<server_url>/api/datasets`` and return ``MaterializedDataset``. ``token``
    then means the project credential, separate from Dataverse; ``token_file``
    precedes the project-token environment. Optional ``version`` selects the
    exact asserted content version; ``record_id``/``content_sha256`` pin immutable
    owner content. No denied/missing project lookup falls back to local/public.
    The verified files are opaque until the result's explicit ``load()`` call.
    """
    if output not in ("dataset", "raw", "standard", "io", "nirs4all"):
        raise ValueError("Expected output='dataset', 'raw', 'standard', 'io' or 'nirs4all'")
    if (output == "standard") != (out_dir is not None):
        raise ValueError("Use out_dir with output='standard'")
    if out_dir is not None and (Path(out_dir).exists() or Path(out_dir).is_symlink()):
        raise FileExistsError(out_dir)
    if max_total_bytes is not None and (type(max_total_bytes) is not int or max_total_bytes < 0):
        raise ValueError("max_total_bytes must be a non-negative integer")
    if reference is not None and (path is None or io_spec is not None):
        raise ValueError("reference requires local recipe originals via path")
    if server_url is not None:
        from nirs4all_datasets.project_client import ProjectClient, ProjectClientError, platform_service_url

        if path is not None or io_spec is not None or source is not None or split is not None or instance is not None or reproduce or guestbook_response is not None or concat is not True:
            raise ProjectClientError("unsupported_project_options")
        materialized = ProjectClient(platform_service_url(server_url), token=token, token_file=token_file, timeout=timeout, ca_file=ca_file).get(
            name, version=version, record_id=record_id, content_sha256=content_sha256, cache_dir=cache_dir, max_total_bytes=max_total_bytes,
        )
        if output == "raw":
            return tuple(materialized.directory / f["path"] for f in materialized.record["files"])
        if output == "dataset":
            return materialized
        payload = materialized.load()
        if out_dir is not None:
            return export_standard(payload, out_dir)
        return payload
    if any(option is not None for option in (token_file, version, record_id, content_sha256, ca_file)):
        raise ValueError("Project options require an explicit server_url.")

    from nirs4all_datasets.access import get as _get
    from nirs4all_datasets.multimodal import load_multimodal, local_card

    if path is not None and (reproduce or token is not None or instance is not None or guestbook_response is not None):
        raise ValueError("A local path cannot be combined with origin access options")
    if reproduce and (output != "dataset" or max_total_bytes is not None or io_spec is not None):
        raise ValueError("Reproduction uses a separate origin policy and output")
    if output in ("raw", "standard") and (source is not None or split is not None):
        raise ValueError("Raw and standard outputs include all sources and partitions")
    if io_spec is not None:
        from nirs4all_datasets.delivery import from_spec

        if output not in ("io", "nirs4all") or any(v is not None for v in (source, split, token, instance)):
            raise ValueError("Explicit io_spec requires output='io' or 'nirs4all' without other selection or credentials")
        return from_spec(name, io_spec, root=root, path=path, output=output, cache_dir=cache_dir, max_total_bytes=max_total_bytes, guestbook_response=guestbook_response)
    if output == "raw":
        from nirs4all_datasets.delivery import raw_files

        if token is not None or instance is not None:
            raise ValueError("Origin recipes do not accept Dataverse credentials")
        return raw_files(name, root=root, path=path, reference=reference, cache_dir=cache_dir, max_total_bytes=max_total_bytes, guestbook_response=guestbook_response)

    local = local_card(root, name) if path is None else None
    if local is not None:
        if source is not None or split is not None or not concat or reproduce or guestbook_response is not None or token is not None or instance is not None:
            raise ValueError("Spectral selection and retrieval options do not apply to a local multimodal cohort.")
        cohort = load_multimodal(root, name, local)
        return export_standard(cohort, out_dir) if out_dir is not None else cohort
    dataset = _get(name, root=root, source=source, split=split, token=token, instance=instance, cache_dir=cache_dir, concat=concat, reproduce=reproduce,
                   guestbook_response=guestbook_response, path=path, reference=reference, max_total_bytes=max_total_bytes)
    if out_dir is not None:
        return export_standard(dataset, out_dir)
    if output == "io":
        return dataset.to_dataset_package(source=source, split=split or "original")
    if output == "nirs4all":
        return dataset.to_nirs4all(source=source, split=split or "original", apply_split=split is not None)
    return dataset


def export_standard(dataset: NirsDataset | MultimodalDataset | Dataset, out_dir: str | Path) -> Path:
    """Write a versioned interchange directory for a prepared dataset."""
    from nirs4all_datasets.standard_export import export_standard as export

    return export(dataset, out_dir)


def export_signals(files: Sequence[str | Path], out_dir: str | Path) -> Path:
    """Write a CSV per native one-dimensional signal using nirs4all-formats."""
    from nirs4all_datasets.standard_export import export_signals as export

    return export(files, out_dir)


fetch = get


def get_public(
    name: str,
    *,
    server_url: str,
    version: str | None = None,
    record_id: str | None = None,
    content_sha256: str | None = None,
    cache_dir: str | Path | None = None,
    timeout: float = 30.0,
    ca_file: str | Path | None = None,
) -> PublicMaterializedDataset:
    """Fetch every verified file of an explicitly hosted anonymous public release.

    The selected server's public service is authoritative, including withdrawal
    and ambiguous versions. No private credential, catalog or origin is used.
    Call the returned result's explicit ``load()`` for its declared IO profile.
    """
    from nirs4all_datasets.public_client import PublicClient, platform_public_service_url

    return PublicClient(platform_public_service_url(server_url), timeout=timeout, ca_file=ca_file).get(
        name, version=version, record_id=record_id, content_sha256=content_sha256, cache_dir=cache_dir,
    )


def fetch_public(name: str, *, server_url: str, **kwargs: Any) -> PublicMaterializedDataset:
    """Acquire an explicitly hosted anonymous release through :func:`get_public`."""
    return get_public(name, server_url=server_url, **kwargs)


def list(root: str | Path = ".", **filters: Any) -> Sequence[dict[str, Any]]:
    """List catalog datasets, forwarding any keyword filters to :func:`nirs4all_datasets.catalog.search`."""
    from nirs4all_datasets.catalog import search

    return search(root, **filters)


def card(name: str, root: str | Path = ".") -> dict[str, Any] | None:
    """Return the identity card and its qualification status, or ``None`` if absent."""
    from nirs4all_datasets.catalog import get_card

    return get_card(root, name)


def retrieve(
    name: str,
    *,
    root: str | Path = ".",
    route_id: str | None = None,
    cache_dir: str | Path | None = None,
    token: str | None = None,
    instance: str | None = None,
    timeout_secs: int | None = None,
    max_total_bytes: int | None = None,
    prepare: bool = True,
    guestbook_response: dict[str, Any] | None = None,
) -> dict[str, Any]:
    """Retrieve available raw/canonical bytes by dataset id and return a status dict."""
    from nirs4all_datasets.retrieval import retrieve as _retrieve

    return _retrieve(
        name,
        root=root,
        route_id=route_id,
        cache_dir=cache_dir,
        token=token,
        instance=instance,
        timeout_secs=timeout_secs,
        max_total_bytes=max_total_bytes,
        prepare=prepare,
        guestbook_response=guestbook_response,
    )


def __getattr__(name: str) -> Any:
    """Lazily expose ``NirsDataset`` and the ``metrics`` namespace without importing them eagerly."""
    if name == "NirsDataset":
        return import_module("nirs4all_datasets.dataset").NirsDataset
    if name == "metrics":
        return import_module("nirs4all_datasets.qualify.metrics")
    raise AttributeError(f"module {__name__!r} has no attribute {name!r}")


__all__ = ["LargeDownloadWarning", "compare_reference", "export_signals", "export_standard", "fingerprint", "snapshot", "register_local", "save_multimodal", "Settings", "get_settings", "get", "fetch", "get_public", "fetch_public", "retrieve", "NirsDataset", "list", "card", "metrics", "__version__"]
