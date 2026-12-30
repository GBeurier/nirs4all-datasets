"""Private, local storage of IO cohorts with value-free catalog summaries."""
from __future__ import annotations

import json
import re
from collections.abc import Iterator
from pathlib import Path
from tempfile import TemporaryDirectory
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    from nirs4all_io import MultimodalDataset


def _valid(name: str) -> bool:
    return bool(re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9_-]*", name))


def local_card(root: str | Path, name: str) -> dict[str, Any] | None:
    """Read only a local summary, without loading IO or array values."""
    path = Path(root) / "multimodal" / name / "card.json"
    if not _valid(name) or not path.is_file():
        return None
    data: dict[str, Any] = json.loads(path.read_text(encoding="utf-8"))
    if data["id"] != name or data["tier"] != "private":
        raise ValueError("Invalid local cohort card.")
    return data


def local_cards(root: str | Path) -> Iterator[dict[str, Any]]:
    """List local summaries in stable order."""
    for path in sorted((Path(root) / "multimodal").glob("*/card.json")):
        card = local_card(root, path.parent.name)
        if card is not None:
            yield card


def save_multimodal(name: str, dataset: MultimodalDataset, *, root: str | Path = ".") -> Path:
    """Save an in-memory IO cohort under a new ID, preserving its declared axes, masks and identities."""
    from nirs4all_io import MultimodalDataset

    from nirs4all_datasets.manifest import sha256_file

    if not _valid(name) or re.fullmatch(r"[sS][0-9]{4}", name):
        raise ValueError("Choose a local dataset ID using letters, digits, underscores or hyphens outside the study namespace.")
    if not isinstance(dataset, MultimodalDataset):
        raise TypeError("Expected an IO MultimodalDataset.")
    base = Path(root)
    dest = base / "multimodal" / name
    if dest.exists() or (base / "datasets" / name).exists() or (base / "catalog/datasets" / f"{name}.yaml").exists():
        raise FileExistsError(name)
    if not (base / "catalog").exists():
        from nirs4all_datasets.index import load_index

        if name in load_index(base)["datasets"]:
            raise FileExistsError(name)
    sources = []
    for desc in dataset.descriptors():
        item = {key: desc.get(key) for key in ("source_id", "modality", "representation_id", "shape", "axes", "axis_units", "dtype")}
        source = dataset.sources[desc["source_id"]]
        item["present"] = sum(bool(v) for v in source.presence_mask)
        sources.append(item)
    dest.parent.mkdir(parents=True, exist_ok=True, mode=0o700)
    with TemporaryDirectory(dir=dest.parent) as tmp:
        payload = Path(tmp) / "cohort.json"
        with payload.open("w", encoding="utf-8") as stream:
            json.dump(dataset.to_dict(), stream, allow_nan=False, separators=(",", ":"))
        card = {
            "id": name, "name": name, "tier": "private", "sources": sources, "n_samples": len(dataset),
            "n_sources": len(sources), "n_targets": len(dataset.target_names), "task": dataset.task_type,
            "modalities": sorted({source["modality"] for source in sources}), "access": "Local cohort",
            "source_alignment": dataset.source_alignment, "sha256": sha256_file(payload),
        }
        (Path(tmp) / "card.json").write_text(json.dumps(card, indent=2, allow_nan=False), encoding="utf-8")
        Path(tmp).rename(dest)
    return dest


def load_multimodal(root: str | Path, name: str, card: dict[str, Any]) -> MultimodalDataset:
    """Check integrity and let IO validate and reconstruct the complete cohort."""
    from nirs4all_io import MultimodalDataset

    from nirs4all_datasets.manifest import sha256_file

    path = Path(root) / "multimodal" / name / "cohort.json"
    if sha256_file(path) != card["sha256"]:
        raise ValueError(f"Local cohort {name} failed its integrity check.")
    with path.open(encoding="utf-8") as stream:
        return MultimodalDataset.from_dict(json.load(stream))
