# SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
"""Public origin recipes shared with the Rust and browser hosts, one source per table."""

from __future__ import annotations

import json
from dataclasses import dataclass
from functools import cache
from pathlib import Path
from tempfile import TemporaryDirectory
from typing import Any
from uuid import uuid4

from nirs4all_datasets import _n4ds

__all__ = ["NativeTable", "catalog", "info", "originals", "get", "export_csv"]


@dataclass(frozen=True)
class NativeTable:
    """A prepared CSV alongside its portable IO declaration and provenance files."""

    dataset_id: str
    csv: Path
    io_spec: Path
    provenance: Path
    lock: Path

    def to_io_spec(self) -> dict[str, Any]:
        """Return a fresh IO DatasetSpec with an absolute input for the current host."""
        spec: dict[str, Any] = json.loads(self.io_spec.read_text(encoding="utf-8"))
        spec["sources"][0]["input"] = str(self.csv)
        return spec


def catalog() -> dict[str, Any]:
    """Read the embedded public catalog offline, including per-source support and reasons."""
    result: dict[str, Any] = json.loads(_n4ds.browser_catalog())
    return result


def info(dataset_id: str) -> dict[str, Any]:
    """Return installed versions, sources, views and partitions without downloading."""
    result: dict[str, Any] = json.loads(_n4ds.dataset_info(dataset_id))
    return result


@cache
def _temporary_root() -> TemporaryDirectory[str]:
    # Keep paths valid even for a spec obtained from get(...).to_io_spec().
    return TemporaryDirectory(prefix="nirs4all-tables-")


def get(
    dataset_id: str,
    *,
    source_id: str | None = None,
    version: str | None = None,
    view: str | None = None,
    partition: str | None = None,
    locked: str | Path | None = None,
    path: str | Path | None = None,
    output_dir: str | Path | None = None,
    cache_dir: str | Path | None = None,
    timeout_secs: int | None = None,
    max_total_bytes: int | None = None,
) -> NativeTable:
    """Prepare a supported public origin table with the shared Rust recipe.

    Args:
        dataset_id: Catalog id from ``catalog()["datasets"]``.
        source_id: Source id, unique name or one-based selector. Defaults to the first declared source.
        version: Installed content version or one-based selector.
        view: A declared IO view, such as measurements or signals.
        partition: A verified partition name or one-based selector. Defaults to no split.
        locked: Replay an exported dataset.lock.json instead of specifying selectors.
        path: Original file with its published filename or a directory containing it.
            Supplying a path disables network access. Otherwise Rust uses the origin cache
            and fetches missing originals from the author's URL.
        output_dir: New directory under an existing parent. If omitted, the prepared
            files live in temporary storage until the Python process exits.
        cache_dir: Optional cache root for downloaded originals.
        timeout_secs: Request timeout in seconds.
        max_total_bytes: Limit on bytes downloaded, independent of local file size.

    Raises:
        KeyError: The dataset is absent from the public origin catalog.
        ValueError: The recipe, original file, source or output directory is invalid.
    """
    if output_dir is None:
        output_dir = Path(_temporary_root().name) / uuid4().hex
    return export_csv(
        dataset_id,
        output_dir,
        source_id=source_id,
        version=version,
        view=view,
        partition=partition,
        locked=locked,
        path=path,
        cache_dir=cache_dir,
        timeout_secs=timeout_secs,
        max_total_bytes=max_total_bytes,
    )


def export_csv(
    dataset_id: str,
    output_dir: str | Path,
    *,
    source_id: str | None = None,
    version: str | None = None,
    view: str | None = None,
    partition: str | None = None,
    locked: str | Path | None = None,
    path: str | Path | None = None,
    cache_dir: str | Path | None = None,
    timeout_secs: int | None = None,
    max_total_bytes: int | None = None,
) -> NativeTable:
    """Write the CSV, IO specification, provenance and lock to a new directory. See :func:`get` for options."""
    opts = _options(path, cache_dir, timeout_secs, max_total_bytes)
    opts.update(
        source_id=source_id,
        version=version,
        view=view,
        partition=partition,
        locked=str(Path(locked).expanduser()) if locked is not None else None,
        output_dir=str(Path(output_dir).expanduser().absolute()),
    )
    files = json.loads(_n4ds.export_table(dataset_id, json.dumps(opts)))
    return NativeTable(files["dataset_id"], Path(files["csv"]), Path(files["io_spec"]), Path(files["provenance"]), Path(files["lock"]))


def _options(path: str | Path | None, cache_dir: str | Path | None, timeout_secs: int | None, max_total_bytes: int | None) -> dict[str, Any]:
    return {
        "path": str(Path(path).expanduser()) if path is not None else None,
        "retrieval": {
            "cache_dir": str(Path(cache_dir).expanduser()) if cache_dir is not None else None,
            "timeout_secs": timeout_secs,
            "max_total_bytes": max_total_bytes,
        },
    }


def originals(
    dataset_id: str,
    *,
    path: str | Path | None = None,
    cache_dir: str | Path | None = None,
    timeout_secs: int | None = None,
    max_total_bytes: int | None = None,
) -> dict[str, Any]:
    """Get original files or inspect a local inventory offline. Check ok and verified separately."""
    opts = _options(path, cache_dir, timeout_secs, max_total_bytes)
    result: dict[str, Any] = json.loads(_n4ds.originals(dataset_id, json.dumps(opts)))
    return result
