"""Resolve originals and explicit local IO recipes without inferring scientific roles."""
from __future__ import annotations

import warnings
from copy import deepcopy
from pathlib import Path
from typing import Any

from nirs4all_datasets.schema import Tier


def raw_files(name: str, *, root: str | Path, path: str | Path | None, cache_dir: str | Path | None, max_total_bytes: int | None,
              guestbook_response: dict[str, Any] | None, reference: str | Path | None) -> tuple[Path, ...]:
    from nirs4all_datasets.access import _read_descriptor
    from nirs4all_datasets.public_pull import available, originals
    from nirs4all_datasets.retrieval import retrieve
    from nirs4all_datasets.studies import match, resolve_study

    record = match(name, root)
    if not record or record["dataset"]:
        slug = resolve_study(name, root)
        if available(slug):
            descriptor = _read_descriptor(Path(root), slug)
            if descriptor.tier in {Tier.PUBLIC, Tier.PUBLIC_ORIGIN}:
                return originals(descriptor, cache_dir=cache_dir, guestbook_response=guestbook_response, max_total_bytes=max_total_bytes,
                                 local_path=Path(path).resolve(strict=True) if path is not None else None, reference=Path(reference) if reference else None)
    if path is not None:
        raise ValueError("No packaged recipe selects local originals for this record. Use io_spec with output='io'.")
    result = retrieve(name, root=root, cache_dir=cache_dir, max_total_bytes=max_total_bytes, prepare=False, raw_only=True, guestbook_response=guestbook_response)
    files = result.get("resources", [])
    paths = tuple(Path(file["path"]) for file in files if file.get("path"))
    if result["kind"] != "raw" or not result.get("ok") or not paths:
        raise ValueError(f"{name!r} could not retrieve its original resources. Use retrieve(..., prepare=False) for the resource report.")
    if result.get("unselected_routes"):
        skipped = ", ".join(route["id"] for route in result["unselected_routes"])
        warnings.warn(f"{name!r} has other raw routes ({skipped}). Use retrieve(..., route_id=..., prepare=False) to select one.", stacklevel=2)
    return paths


def from_spec(name: str, spec: dict[str, Any], *, root: str | Path, path: str | Path | None, output: str,
              cache_dir: str | Path | None, max_total_bytes: int | None, guestbook_response: dict[str, Any] | None) -> Any:
    """Bind explicitly named file inputs to a local folder or selected publisher files."""
    import nirs4all_io as nio

    from nirs4all_datasets.access import _read_descriptor
    from nirs4all_datasets.studies import match, resolve_study

    study = match(name, root)
    if study and not study["dataset"]:
        slug = study["id"]
    else:
        slug = resolve_study(name, root)
        if _read_descriptor(Path(root), slug).tier is Tier.ANONYMIZED:
            raise ValueError("Anonymized records have no local source recipe.")
    config = deepcopy(spec)
    sources = config.get("sources")
    if not isinstance(sources, list) or not sources or not all(isinstance(s, dict) and isinstance(s.get("input"), str) for s in sources):
        raise ValueError("io_spec needs a sources list with one relative file input per source")
    for item in sources:
        rel = Path(item["input"])
        if rel.is_absolute() or ".." in rel.parts or not rel.parts or "://" in item["input"]:
            raise ValueError("Each IO input must be a relative file inside the selected originals")
    folder = Path(path).resolve(strict=True) if path is not None else None
    if folder is not None and not folder.is_dir():
        raise ValueError("io_spec requires a directory as path")
    files = () if folder else raw_files(name, root=root, path=None, cache_dir=cache_dir, max_total_bytes=max_total_bytes,
                                        guestbook_response=guestbook_response, reference=None)
    for item in sources:
        if folder:
            file = (folder / item["input"]).resolve(strict=True)
            if not file.is_relative_to(folder) or not file.is_file():
                raise ValueError("Each IO input must be a file inside the selected folder")
        else:
            matches = [f for f in files if f.name == item["input"]]
            if len(matches) != 1:
                raise ValueError(f"Expected one original file named {item['input']!r}")
            file = matches[0]
        item["input"] = str(file)
    if output == "io":
        return nio.to_dataset_package(config, name=slug)
    return nio.load(config, target="spectrodataset", name=slug)
