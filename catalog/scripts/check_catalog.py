"""Rebuild both indexes in memory from tracked metadata and reject stale publication rows."""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

import yaml

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "src"))

from nirs4all_datasets.catalog import build_catalog  # noqa: E402
from nirs4all_datasets.index import build_index  # noqa: E402


def main() -> None:
    """Check exact regeneration. Only the optional YAML write changes the checkout."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="Update catalog/datasets.yaml only before checking both indexes.")
    args = parser.parse_args()
    bank = build_catalog(REPO, write=False)
    stale = [row["id"] for row in bank["datasets"] if row["is_stale"]]
    if stale:
        raise SystemExit(f"Review or requalify stale datasets before publication: {', '.join(stale)}")
    output = REPO / "catalog" / "datasets.yaml"
    expected = yaml.safe_dump(bank, sort_keys=False, allow_unicode=True)
    if args.write:
        output.write_text(expected, encoding="utf-8")
    if output.read_text(encoding="utf-8") != expected:
        raise SystemExit("Regenerate catalog/datasets.yaml with python catalog/scripts/check_catalog.py --write")
    index = build_index(REPO, write=False)
    encoded = json.dumps(index, indent=2, sort_keys=True, ensure_ascii=False) + "\n"
    if (REPO / "catalog" / "index.json").read_text(encoding="utf-8") != encoded:
        raise SystemExit("Regenerate catalog/index.json with python -m nirs4all_datasets.cli index --root .")
    print(f"Both indexes match the {bank['n_datasets']} descriptors and their qualification evidence.")


if __name__ == "__main__":
    main()
