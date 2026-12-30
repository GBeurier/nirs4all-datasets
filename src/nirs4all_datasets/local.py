"""Local references to verified canonical copies stored outside the registry."""
from __future__ import annotations

import json
import os
from pathlib import Path
from tempfile import NamedTemporaryFile

from nirs4all_datasets.manifest import processing_hash, read_manifest, sha256_file
from nirs4all_datasets.schema import DatasetDescriptor


def _receipt(descriptor: DatasetDescriptor, cache_dir: str | Path | None) -> Path:
    base = Path(cache_dir) if cache_dir is not None else Path(os.environ.get("XDG_CACHE_HOME", Path.home() / ".cache")) / "nirs4all-datasets"
    return base / "registered" / descriptor.id / (processing_hash(descriptor) + ".json")


def register_local(name: str, directory: str | Path, *, root: str | Path = ".", cache_dir: str | Path | None = None) -> Path:
    """Bind a trusted external dataset directory after verifying its canonical manifest and files."""
    from nirs4all_datasets.access import _read_descriptor
    from nirs4all_datasets.studies import resolve_study

    slug = resolve_study(name, root)
    descriptor = _read_descriptor(Path(root), slug)
    folder = Path(directory).resolve(strict=True)
    manifest = folder / "manifest.json"
    data = read_manifest(manifest)
    if data.dataset_id != slug or descriptor.id != slug or data.processing_hash != processing_hash(descriptor):
        raise ValueError("The manifest does not match the catalog dataset and processing version.")
    paths = set()
    for entry in data.files:
        if entry.role.value != "canonical":
            continue
        path = folder / entry.path
        if entry.path in paths or not entry.path.startswith("canonical/") or not path.resolve().is_relative_to(folder):
            raise ValueError("Invalid canonical file set.")
        if path.stat().st_size != entry.size or sha256_file(path) != entry.sha256:
            raise ValueError(f"Unverified canonical file {entry.path}")
        paths.add(entry.path)
    if "canonical/dataset.json" not in paths:
        raise ValueError("Missing canonical configuration.")
    config = folder / "canonical/dataset.json"
    cfg = json.loads(config.read_text(encoding="utf-8"))
    references = [*cfg["sources"], *cfg.get("splits", [])]
    if cfg.get("variables"):
        references.append(cfg["variables"])
    if any(v["path"] not in paths for v in references) or sorted(v["source_id"] for v in cfg["sources"]) != sorted(v.source_id for v in descriptor.sources):
        raise ValueError("The canonical configuration disagrees with the manifest or source inventory.")
    receipt = _receipt(descriptor, cache_dir)
    receipt.parent.mkdir(parents=True, exist_ok=True, mode=0o700)
    with NamedTemporaryFile(mode="w", encoding="utf-8", dir=receipt.parent, delete=False) as tmp:
        json.dump({"directory": str(folder), "manifest": sha256_file(manifest), "config": sha256_file(config)}, tmp)
    Path(tmp.name).replace(receipt)
    return receipt


def registered(descriptor: DatasetDescriptor, cache_dir: str | Path | None) -> Path | None:
    """Validate the pinned metadata on reuse without rehashing large buffers."""
    receipt = _receipt(descriptor, cache_dir)
    if not receipt.is_file():
        return None
    data = json.loads(receipt.read_text(encoding="utf-8"))
    folder = Path(data["directory"])
    if sha256_file(folder / "manifest.json") != data["manifest"] or sha256_file(folder / "canonical/dataset.json") != data["config"]:
        raise ValueError(f"Registered copy of {descriptor.id} changed. Verify it again with register_local().")
    return folder
