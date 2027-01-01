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
    """Map a study code to a structured dataset, preserving exact local dataset identifiers."""
    if not re.fullmatch(r"[sS][0-9]{4}", name) or (Path(root) / "catalog/datasets" / f"{name}.yaml").is_file():
        return name
    row = _records().get(name.upper())
    if not row:
        return name
    if row["dataset"]:
        return str(row["dataset"])
    if row.get("raw_count"):
        raise ValueError(f"{name} has original files only. Run {access_command(row)} or visit {row['url']}")
    note = row["access"]
    if row["duplicate_of"]:
        note += f" of {row['duplicate_of']}"
    if row["embargo"]:
        note += f" (reported until {row['embargo']})"
    raise ValueError(f"{row['id']} has no automatic recipe. {note}. Visit {row['url']} to check the provider terms.")


def match(name: str, root: str | Path) -> dict[str, Any] | None:
    """Find the record associated with a dataset slug or unshadowed source ID."""
    if re.fullmatch(r"[sS][0-9]{4}", name):
        if not (Path(root) / "catalog/datasets" / f"{name}.yaml").is_file():
            return _records().get(name.upper())
    elif name:
        return next((r for r in _records().values() if r["dataset"] == name), None)
    return None


def catalog_entries(entries: list[dict[str, Any]], records: list[dict[str, Any]]) -> list[dict[str, Any]]:
    """Join canonical cards and source inventories without counting a dataset twice."""
    by_id = {entry["id"]: entry for entry in entries}
    for row in records:
        if row["dataset"]:
            entry = by_id.get(row["dataset"])
            if entry is None or entry["tier"] == "anonymized":
                continue
        else:
            if row["id"] in by_id:
                continue
            entry = {"id": row["id"], "name": row["title"], "tier": "public_origin", "source_only": True,
                     "domain": row["domain"], "spectro_family": row["technique"], "n_sources": row["blocks"] or None,
                     "retrieval_public_retrievable": bool(row.get("raw_count")),
                     "retrieval_status": "missing_delegate" if row.get("raw_count") else "manual_only"}
            by_id[row["id"]] = entry
        entry.update(study_id=row["id"], access=row["access"], access_url=row["url"], modalities=row["modalities"])
    return list(by_id.values())


def access_command(row: dict[str, Any]) -> str:
    """Show the strongest available public action for this record."""
    if row["access"] == "Open recipe":
        return f'n4a-datasets get {row["id"]}'
    if row.get("raw_count"):
        return f'n4a-datasets retrieve {row["id"]} --no-prepare'
    return f'n4a-datasets access {row["id"]} --open'
