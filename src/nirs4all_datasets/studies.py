"""Public study records, kept separate from downloadable dataset contracts."""
from __future__ import annotations

import json
import re
from copy import deepcopy
from functools import cache
from pathlib import Path
from typing import Any


@cache
def _records() -> dict[str, dict[str, Any]]:
    path = Path(__file__).resolve().parents[2] / "catalog" / "studies.json"
    if not path.is_file():
        from importlib.metadata import distribution

        path = Path(str(distribution("nirs4all-datasets").locate_file("catalog/studies.json")))
    records = json.loads(path.read_text(encoding="utf-8"))["studies"]
    return {entry["id"]: entry for entry in records}


def lookup(identifier: str) -> dict[str, Any]:
    """Return one documentary record. A reference in a study may be absent from the open recipe."""
    try:
        return deepcopy(_records()[identifier.upper()])
    except KeyError:
        raise KeyError(f"Unknown study {identifier!r}") from None


def search(query: str = "", *, access: str | None = None, technique: str | None = None) -> list[dict[str, Any]]:
    """Search IDs, dataset codes, titles, providers, domains and instruments without fetching files."""
    terms = query.casefold().split()
    results = []
    for row in _records().values():
        if access and row["access"].casefold() != access.casefold():
            continue
        if technique and technique.upper() not in row["technique"].upper().split(" + "):
            continue
        text = " ".join([row["id"], row["dataset"], row["title"], row["domain"], row["url"], row["technique"], *row["devices"]]).casefold()
        if all(term in text for term in terms):
            results.append(deepcopy(row))
    return results


def resolve_study(name: str, root: str | Path) -> str:
    """Map a study code to an open recipe, preserving exact local dataset identifiers."""
    if not re.fullmatch(r"[sS][0-9]{4}", name) or (Path(root) / "catalog/datasets" / f"{name}.yaml").is_file():
        return name
    row = _records().get(name.upper())
    if not row:
        return name
    if row["dataset"]:
        return str(row["dataset"])
    note = row["access"]
    if row["duplicate_of"]:
        note += f" of {row['duplicate_of']}"
    if row["embargo"]:
        note += f" (reported until {row['embargo']})"
    raise ValueError(f"{row['id']} has no automatic recipe. {note}. Visit {row['url']} to check the provider terms.")
