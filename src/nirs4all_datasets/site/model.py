"""Tier-aware view models: load ``catalog/datasets.yaml`` + per-dataset cards (pure reads).

This is the load-bearing tier-gating layer. It reads the already-generated artifacts and decides,
per dataset, *which* card to serve and *what* may be shown:

* ``public``  -> the full ``card.json``; per-source/per-variable plots, value stats, and byte-free
  metadata downloads (``card.json`` / ``croissant.json``) are exposed.
* ``public_origin`` and ``private`` -> the full ``card.json`` (it holds no bytes), plots, and stats — but **no** byte
  download, and no card/croissant download buttons that imply open bytes.
* ``anonymized`` -> ``card.json`` (the qualify stage writes it already anonymized: masked ``var_NNN``
  names, normalized Y). Per-variable PNG assets are **never** served (their filenames embed real names)
  and the description/keywords/contributor are never printed; only structure + normalized stats.

No tier ever serves the dataset bytes — the site links to origins/DOI. The catalog index summary
covers the discoverable entries after applying any catalog holds.
"""
from __future__ import annotations

import json
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

import yaml

from nirs4all_datasets.catalog import bank_summary, withheld_ids

PUBLIC, PUBLIC_ORIGIN, PRIVATE, ANONYMIZED = "public", "public_origin", "private", "anonymized"
TIER_LABELS = {PUBLIC: "Open redistribution", PUBLIC_ORIGIN: "Public · provider terms", PRIVATE: "Private", ANONYMIZED: "Anonymized"}


def family_label(value: str) -> str:
    """Display an unspecified technique without changing its stable catalog identifier."""
    return "Unknown technique" if value == "other" else value


@dataclass
class DatasetView:
    """A tier-resolved view of one dataset: the index entry + the card the tier permits + flags."""

    entry: dict[str, Any]
    tier: str
    card: dict[str, Any] | None  # the card chosen for this tier (anon for anonymized), or None if cardless
    has_card: bool
    # tier-gated affordances
    show_value_stats: bool
    show_variable_plots: bool
    show_byte_download: bool  # always False — bytes never served
    show_metadata_downloads: bool  # card.json / croissant.json links (public only)
    asset_dataset_id: str  # which datasets/<id>/assets to copy from (empty => copy none)
    declared_sources: list[dict[str, Any]] = field(default_factory=list)

    @property
    def id(self) -> str:
        return str(self.entry["id"])

    @property
    def name(self) -> str:
        if self.card and self.card.get("identity", {}).get("name"):
            return str(self.card["identity"]["name"])
        return str(self.entry.get("name") or self.entry["id"])

    @property
    def is_stale(self) -> bool:
        return bool(self.entry.get("is_stale"))

    @property
    def has_open_retrieval(self) -> bool:
        """Original-source availability is independent of redistribution tier."""
        if self.tier == ANONYMIZED:
            return False
        declared = self.entry.get("retrieval_public_retrievable")
        if isinstance(declared, bool):
            return declared
        status = self.entry.get("retrieval_status")
        return status == "raw_reproducible" or (self.tier == PUBLIC and status == "canonical_verified")

    @property
    def description(self) -> str:
        """Description, gated: anonymized never prints the original description."""
        if self.tier == ANONYMIZED:
            return ""
        if self.card is None:
            if (self.entry.get("qualification") or {}).get("status") == "reviewed_historical":
                return "The available qualification describes an earlier edition of this dataset."
            return ""
        return str(self.card.get("identity", {}).get("description") or "")

    @property
    def keywords(self) -> list[str]:
        if self.tier == ANONYMIZED or not self.card:
            return []
        return list(self.card.get("identity", {}).get("keywords") or [])


@dataclass
class Catalog:
    """The whole-bank view model: the verbatim index summary + a tier-resolved view per dataset."""

    root: Path
    schema_version: str
    summary: dict[str, Any]
    datasets: list[DatasetView] = field(default_factory=list)


def _read_json(path: Path) -> dict[str, Any] | None:
    if not path.exists():
        return None
    try:
        data: dict[str, Any] = json.loads(path.read_text(encoding="utf-8"))
    except (json.JSONDecodeError, OSError):
        return None
    return data


def _dataset_view(root: Path, entry: dict[str, Any], index: dict[str, Any] | None = None) -> DatasetView:
    """Resolve one catalog entry into its tier-gated view (card.json is already anon for anonymized)."""
    dataset_id = str(entry["id"])
    tier = str(entry.get("tier") or PUBLIC)
    dataset_dir = root / "datasets" / dataset_id

    # A reviewed historical card supports the catalog's retained sample count.
    # Only a current card can supply plots, variable summaries or downloads.
    historical = (entry.get("qualification") or {}).get("status") == "reviewed_historical"
    fresh_card = bool(entry.get("has_card")) and not entry.get("is_stale") and not historical

    # card.json is the single public-safe artifact: the qualify stage writes it already-anonymized
    # (masked var_NNN names, normalized Y, no identifying text) for the anonymized tier, so every tier
    # reads the same file. Anonymized still serves NO per-variable PNGs (their filenames embed real names).
    card: dict[str, Any] | None = None
    asset_id = ""
    if fresh_card:
        card = _read_json(dataset_dir / "card.json")
        if card is not None:
            from nirs4all_datasets.card_tasks import card_task_kinds, project_card_tasks

            if tier in (PUBLIC_ORIGIN, ANONYMIZED):
                # Previously qualified cards may still carry public origin links.
                from nirs4all_datasets.qualify.anonymize import public_card
                from nirs4all_datasets.schema import Tier

                card = public_card(card, Tier(tier))
            if tier != ANONYMIZED:
                card = project_card_tasks(card)
            tasks = card_task_kinds(card, entry.get("targets") or [])
            if tasks is not None:
                entry = {**entry, "task": "+".join(sorted(tasks)) or None}
        asset_id = dataset_id if (card is not None and tier != ANONYMIZED) else ""

    # A numerical estimate cannot establish the acquisition mode. Keep the
    # estimate on the card and use reviewed declarations for the site badges.
    declared_sources: list[dict[str, Any]] = []
    if card is not None and tier != ANONYMIZED and index:
        descriptor_data = index.get(dataset_id, {}).get("descriptor") or {}
        declared_sources = descriptor_data.get("sources") or []
        declared = {s["source_id"]: s["signal_type"] for s in declared_sources if s.get("signal_type") not in (None, "auto")}
        if declared:
            signals = set(declared.values())
            for source in card.get("sources") or []:
                if source.get("source_id") not in declared and source.get("signal_type") and (source.get("signal_type_confidence") or 0) >= 0.5:
                    signals.add(source["signal_type"])
            entry = {**entry, "signal_types": sorted(signals)}
    descriptor_path = root / "catalog/datasets" / f"{dataset_id}.yaml"
    if card is None and descriptor_path.is_file():
        from nirs4all_datasets.qualify.anonymize import public_descriptor
        from nirs4all_datasets.schema import DatasetDescriptor

        descriptor = public_descriptor(DatasetDescriptor(**yaml.safe_load(descriptor_path.read_text(encoding="utf-8"))))
        declared_sources = [source.model_dump(mode="json") for source in descriptor.sources]

    return DatasetView(
        entry=entry,
        tier=tier,
        card=card,
        has_card=card is not None,
        show_value_stats=(tier != ANONYMIZED),
        show_variable_plots=(tier != ANONYMIZED),
        show_byte_download=False,
        show_metadata_downloads=(tier == PUBLIC),
        asset_dataset_id=asset_id,
        declared_sources=declared_sources,
    )


def load_catalog(root: str | Path) -> Catalog:
    """Load the catalog index + resolve a tier-aware view per dataset (pure reads; no recomputation)."""
    root = Path(root)
    raw = yaml.safe_load((root / "catalog" / "datasets.yaml").read_text(encoding="utf-8")) if (root / "catalog" / "datasets.yaml").exists() else {}
    raw = raw or {}
    entries: list[dict[str, Any]] = raw.get("datasets") or []
    held = withheld_ids(root)
    visible = [entry for entry in entries if entry["id"] not in held]
    index = (_read_json(root / "catalog/index.json") or {}).get("datasets") or {}
    views = [_dataset_view(root, e, index) for e in visible]
    return Catalog(
        root=root,
        schema_version=str(raw.get("schema_version") or "2.0"),
        summary=bank_summary(visible) if len(visible) != len(entries) else raw.get("summary") or {},
        datasets=views,
    )
