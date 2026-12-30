"""Private, explicitly created snapshots of original resources."""
from __future__ import annotations

import hashlib
import json
import shutil
import stat
import tempfile
import zipfile
from collections.abc import Sequence
from pathlib import Path, PurePosixPath
from typing import IO, Any

from nirs4all_datasets.manifest import sha256_file

Inputs = str | Path | Sequence[Path]
_SCHEMA = "nirs4all-datasets.reference.v1"


def _digest(value: Any) -> str:
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def _stream(source: IO[bytes]) -> str:
    digest = hashlib.sha256()
    for block in iter(lambda: source.read(1024 * 1024), b""):
        digest.update(block)
    return digest.hexdigest()


def _entry(path: Path) -> dict[str, Any]:
    item: dict[str, Any] = {"size": path.stat().st_size, "sha256": sha256_file(path)}
    if path.suffix.lower() == ".zip":
        members: dict[str, str] = {}
        with zipfile.ZipFile(path) as archive:
            for info in archive.infolist():
                key = info.filename
                rel = PurePosixPath(key)
                if (not rel.parts or rel.is_absolute() or ".." in rel.parts or "\\" in key or ":" in rel.parts[0]
                        or rel.as_posix() != key.removesuffix("/") or stat.S_ISLNK(info.external_attr >> 16)):
                    raise ValueError(f"Unsafe ZIP entry {key!r}")
                if info.is_dir():
                    continue
                if key in members:
                    raise ValueError(f"Duplicate ZIP entry {key!r}")
                with archive.open(info) as member:
                    members[key] = _stream(member)
        item["members"] = members
    return item


def _inputs(path: Inputs) -> dict[str, Path]:
    files: dict[str, Path] = {}
    paths = [Path(path)] if isinstance(path, (str, Path)) else list(path)
    for root in paths:
        if root.is_symlink():
            raise ValueError("Reference inputs cannot be symbolic links")
        folder = root.is_dir()
        for file in sorted(root.rglob("*")) if folder else [root]:
            if file.is_symlink():
                raise ValueError("Reference inputs cannot be symbolic links")
            if file.is_dir():
                continue
            key = file.relative_to(root).as_posix() if folder else file.name
            if key in files or not file.is_file():
                raise ValueError(f"Duplicate or invalid original file {key!r}")
            files[key] = file
    if not files:
        raise ValueError("No original files to fingerprint")
    return files


def _inventory(files: dict[str, Path]) -> dict[str, Any]:
    entries = {key: _entry(file) for key, file in files.items()}
    content = {key: item.get("members", item["sha256"]) for key, item in entries.items()}
    return {"schema": _SCHEMA, "content_sha256": _digest(content), "snapshot_sha256": _digest(entries), "files": entries}


def fingerprint(path: Inputs) -> dict[str, Any]:
    """Hash original files and ZIP contents without extracting or copying data."""
    return _inventory(_inputs(path))


def snapshot(name: str, path: Inputs, *, store: str | Path) -> Path:
    """Copy originals to a private mounted store. Never replace an existing version."""
    if not name or Path(name).name != name or name in {".", ".."} or "\\" in name:
        raise ValueError("Expected a single dataset id")
    parent = Path(store).resolve() / name
    roots = [Path(path)] if isinstance(path, (str, Path)) else path
    if any(parent.is_relative_to(root.resolve()) for root in roots):
        raise ValueError("Keep the reference store outside the input directory")
    files = _inputs(path)
    parent.mkdir(parents=True, mode=0o700, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=parent) as tmp:
        stage = Path(tmp) / "snapshot"
        stage.mkdir(mode=0o700)
        for key, source in files.items():
            dest = stage / "originals" / key
            dest.parent.mkdir(parents=True, exist_ok=True, mode=0o700)
            shutil.copyfile(source, dest)
        manifest = fingerprint(stage / "originals")
        manifest["dataset_id"] = name
        (stage / "reference.json").write_text(json.dumps(manifest, sort_keys=True, indent=2), encoding="utf-8")
        destination = parent / str(manifest["snapshot_sha256"])
        if destination.exists():
            if (read_reference(destination) != manifest or fingerprint(destination / "originals")["files"] != manifest["files"]):
                raise ValueError("Existing reference has changed")
        else:
            stage.rename(destination)
        return destination


def read_reference(reference: str | Path) -> dict[str, Any]:
    folder = Path(reference)
    data: dict[str, Any] = json.loads((folder / "reference.json").read_text(encoding="utf-8"))
    if data["schema"] != _SCHEMA or _digest(data["files"]) != data["snapshot_sha256"]:
        raise ValueError("Invalid reference manifest")
    return data


def compare_reference(path: Inputs, reference: str | Path) -> dict[str, Any]:
    """Report source drift without accepting or updating any new bytes."""
    before = read_reference(reference)["files"]
    current = fingerprint(path)
    after = current["files"]
    report: dict[str, Any] = {"content_sha256": current["content_sha256"], "added": sorted(after.keys() - before.keys()),
                              "missing": sorted(before.keys() - after.keys()), "changed": [], "repacked": []}
    for key in sorted(before.keys() & after.keys()):
        if before[key]["sha256"] != after[key]["sha256"]:
            same = "members" in before[key] and before[key]["members"] == after[key].get("members")
            report["repacked" if same else "changed"].append(key)
    report["matches"] = not any(report[k] for k in ("added", "missing", "changed"))
    return report


def verify_original(path: Path, name: str, filename: str, sha256: str | None, size: int | None, reference: Path | None, *, inventory: dict[str, Any] | None = None) -> str:
    """Accept repacking only against a verified, pinned archive with identical members."""
    actual = sha256_file(path)
    if reference is not None:
        manifest = inventory if inventory is not None else read_reference(reference)
        prior = manifest["files"].get(filename)
        if manifest["dataset_id"] != name or not prior or (sha256 and prior["sha256"] != sha256) or (size is not None and prior["size"] != size):
            raise ValueError(f"Reference does not match the recipe for {filename}")
        if actual != prior["sha256"]:
            original = reference / "originals" / filename
            if ("members" not in prior or _entry(original) != prior or _entry(path).get("members") != prior["members"]):
                raise ValueError(f"Source content changed for {filename}")
    elif (sha256 and sha256 != actual) or (size is not None and path.stat().st_size != size):
        raise ValueError(f"Original size or SHA-256 mismatch for {filename}")
    return actual
