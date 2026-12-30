"""Private catalog display summaries use qualified inputs and preserve measurement scope."""

from __future__ import annotations

import hashlib
import json
from pathlib import Path

import numpy as np
import pandas as pd
import pytest


@pytest.fixture(autouse=True)
def preview_path(monkeypatch: pytest.MonkeyPatch) -> None:
    """Load the standalone preview from the checkout, outside the installed library."""
    monkeypatch.syspath_prepend(str(Path(__file__).resolve().parents[1]))


def test_single_observation_is_a_relative_outline() -> None:
    from prototype.visuals import preview

    result = preview(np.array([[300.0, 600.0, np.nan, 900.0]]), np.arange(4))
    assert result == {"curve": {"axis": [0, 1, 2, 3], "median": [0, 50, None, 100], "relative": True}}
    assert not preview(np.full((6, 4), np.nan), np.arange(4))


def test_cube_mask_preserves_pixel_scope_and_cell_counts() -> None:
    from prototype.visuals import preview_block

    cube = np.arange(36).reshape(3, 4, 3)
    mask = np.array([[True, False, True, False]] * 3)
    block = preview_block(cube, np.array([400, 500, 600]), role="native cube", mask=mask)
    assert block["unit"] == "pixels" and block["shape"] == [6, 3]
    assert block["curve"]["median"] == [15, 16, 17]
    plot = block["score_plot"]
    assert sum(cell["count"] for cell in plot["points"]) == plot["projected"] == 6
    assert all(set(cell) == {"x", "y", "count"} for cell in plot["points"])
    with pytest.raises(ValueError, match="Mask geometry"):
        preview_block(cube, np.arange(3), role="native cube", mask=np.ones(4))


def test_canonical_review_is_keyed_and_bound_to_the_manifest(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    from prototype.export import attach_visuals
    from prototype.visuals import summarize

    monkeypatch.chdir(tmp_path)
    root = tmp_path / "source"
    (root / "canonical").mkdir(parents=True)
    (root / "canonical/dataset.json").write_text(
        json.dumps(
            {
                "sources": [{"source_id": "A", "path": "signals.parquet"}],
                "variables": {"path": "vars.parquet", "join_key": "sample_id"},
            }
        )
    )
    ids = list("abcdef")
    pd.DataFrame({"sample_id": ids, "400": range(6), "500": [1, 4, 3, 7, 5, 8]}).to_parquet(root / "signals.parquet", index=False)
    pd.DataFrame({"sample_id": ids[::-1], "y": range(6)}).to_parquet(root / "vars.parquet", index=False)
    files = [{"path": str(f.relative_to(root)), "sha256": hashlib.sha256(f.read_bytes()).hexdigest()} for f in root.rglob("*") if f.is_file()]
    manifest = json.dumps({"files": files}).encode()
    (root / "manifest.json").write_bytes(manifest)
    job = {"id": "demo", "folder": "source", "manifest": hashlib.sha256(manifest).hexdigest(), "protected": False, "key": "sample_id", "samples": True, "targets": ["y"]}
    data = summarize(job)
    assert data["sources"]["A"]["xy"][0]["curve"]["corr"][0] == pytest.approx(-1)
    assert sum(data["targets"]["y"]["counts"]) == 6
    protected = summarize({**job, "protected": True})
    assert not protected["targets"] and "xy" not in protected["sources"]["A"]
    assert protected["sources"]["A"]["curve"]["relative"]
    card = {"sources": [{"source_id": "A"}]}
    with pytest.raises(ValueError, match="manifest mismatch"):
        attach_visuals("demo", data, card, {"registry": {"manifest": "wrong"}})
    (root / "signals.parquet").write_bytes(b"changed")
    with pytest.raises(ValueError, match="Source hash mismatch"):
        summarize(job)
