"""Offline access to a private, versioned ABC documentary export.

The export remains external to the packaged registry. Its block and target tables
describe the source workstation and never authorize acquisition or overwrite Y.
"""
from __future__ import annotations

import csv
import re
from collections import defaultdict
from pathlib import Path
from typing import Any


def _rows(path: Path) -> list[dict[str, str]]:
    with path.open(encoding="utf-8-sig", newline="") as stream:
        return list(csv.DictReader(stream, delimiter=";"))


def _unique(path: Path) -> dict[str, dict[str, str]]:
    rows = _rows(path)
    entries = {row["dataset_id"]: row for row in rows}
    if "" in entries or len(entries) != len(rows):
        raise ValueError(f"Missing or duplicate dataset ID in {path.name}")
    return entries


class PassportCatalog:
    """Read reviewed passports and their matching ABC registry from an explicit checkout.

    Args:
        root: Documentary repository containing integration/abc and integration/passport_review.
    """

    def __init__(self, root: str | Path) -> None:
        integration = Path(root) / "integration"
        abc = integration / "abc"
        self._registry = _unique(abc / "registry.csv")
        self._review_root = integration / "passport_review"
        self._reviews = _unique(self._review_root / "passports.csv")
        if self._registry.keys() != self._reviews.keys():
            raise ValueError("Passport and registry inventories differ")
        self._aliases: dict[str, str] = {}
        self._blocks: dict[str, list[dict[str, str]]] = defaultdict(list)
        self._targets: dict[str, list[dict[str, str]]] = defaultdict(list)
        by_id: dict[str, str] = {}
        for slug, entry in self._registry.items():
            review = self._reviews[slug]
            if any(review[field] != entry[field] for field in ("ID", "version", "status", "review_status")):
                raise ValueError(f"Passport edition mismatch for {slug}")
            for alias in (slug, entry["ID"], entry["catalog_id"], *entry.get("alias", "").split("|")):
                if alias and self._aliases.setdefault(alias.casefold(), slug) != slug:
                    raise ValueError(f"Ambiguous passport identifier {alias!r}")
            if entry["ID"]:
                by_id[entry["ID"]] = slug
        for row in _rows(abc / "blocks.csv"):
            self._blocks[by_id[row["ID"]]].append(row)
        for row in _rows(abc / "targets.csv"):
            self._targets[by_id[row["ID"]]].append(row)
        for slug, entry in self._registry.items():
            if len(self._blocks[slug]) != int(entry["blocks"] or 0):
                raise ValueError(f"Block inventory mismatch for {slug}")

    def search(self, query: str = "") -> list[dict[str, str]]:
        """Find source names, technical codes or documentary IDs without reading any measurements."""
        term = query.casefold()
        return [row.copy() for row in self._registry.values() if any(term in row.get(key, "").casefold() for key in ("ID", "name", "catalog_id", "dataset_id", "alias", "technique", "doi"))]

    def _resolve(self, identifier: str) -> str:
        try:
            return self._aliases[identifier.casefold()]
        except KeyError:
            raise KeyError(f"Unknown passport {identifier!r}") from None

    def markdown(self, identifier: str) -> str:
        """Read the selected documentary passage verbatim without following its links."""
        review = self._reviews[self._resolve(identifier)]
        book, anchor = review["book"], review["anchor"]
        if not re.fullmatch(r"books/volume_[0-9]+\.md", book) or not re.fullmatch(r"p[0-9]+", anchor):
            raise ValueError("Invalid passport book or anchor")
        path = self._review_root / book
        if not path.resolve().is_relative_to(self._review_root.resolve()):
            raise ValueError("Passport book outside the review directory")
        sections = re.split(r"(?m)(?=^## p[0-9]+$)", path.read_text(encoding="utf-8-sig"))
        selected = [part for part in sections if part.startswith(f"## {anchor}\n")]
        if len(selected) != 1:
            raise ValueError(f"Missing or duplicate passport section {anchor}")
        return selected[0]

    def lookup(self, identifier: str) -> dict[str, Any]:
        """Resolve a documentary ID, S number or catalog slug to one versioned passport."""
        slug = self._resolve(identifier)
        return {
            "registry": self._registry[slug].copy(),
            "review": self._reviews[slug].copy(),
            "blocks": [row.copy() for row in self._blocks[slug]],
            "references": [row.copy() for row in self._targets[slug]],
        }
