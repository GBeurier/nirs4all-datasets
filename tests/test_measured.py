"""Recipe invariants and optional end-to-end cold and offline validation."""

import hashlib
import json
from pathlib import Path
from unittest.mock import patch

import numpy as np
import pandas as pd
import pytest
import yaml

from nirs4all_datasets import get
from nirs4all_datasets.public_pull import available, measured
from nirs4all_datasets.schema import DatasetDescriptor


def test_invalid_join():
    frame = pd.DataFrame({"id": ["a", "b"]})
    for other in (["x", "b"], ["a", "a", "b"]):
        with pytest.raises(ValueError):
            measured.key_join(frame, pd.DataFrame({"id": other}), ["id"])


def test_conflicting_keys():
    data = pd.DataFrame({"observation_id": ["1"], "a": ["x"]})
    t = ("demo", np.ones((1, 3)), np.arange(3))
    with pytest.raises(ValueError):
        measured.combine([(*t, data), (*t, data.assign(a="y"))])


def test_table_grids():
    with pytest.raises(ValueError):
        measured.spectrum(pd.DataFrame([[2, 3, 4]], columns=["10", "12", "11"]), 0)


def test_formula_label_dictionary():
    labels = [f"{brand}-{stage}-{channel} LINE" for brand in "ABNQ" for stage in range(1, 4) for channel in ("OFF", "ON")]
    dictionary = "\n".join(f"{label} {key}" for key, label in enumerate(labels))
    codes = measured._formula_labels(dictionary)
    assert codes["0"] == ("A-1-OFF LINE", "A", "1", "offline")
    assert codes["23"] == ("Q-3-ON LINE", "Q", "3", "online")
    with pytest.raises(ValueError, match="label dictionary"):
        measured._formula_labels(dictionary.replace("Q-3-ON LINE 23", "Q-3-ON LINE 22"))
    with pytest.raises(ValueError, match="label dictionary"):
        measured._formula_labels(dictionary.replace("Q-3-ON LINE", "Q-3-OFF LINE"))


def test_recipe_contract():
    root = Path(__file__).resolve().parents[1]
    seen = set()
    for slug, spec in measured.recipes().items():
        assert available(slug)
        path = root / "catalog/datasets" / (slug + ".yaml")
        d = DatasetDescriptor(**yaml.safe_load(path.read_text(encoding="utf-8")))
        assert not d.publication_blockers()
        assert all(not split.applied for split in d.splits)
        assert [o.locator for o in d.origin_sources] == [f["url"] for f in spec["files"]]
        hashes = {f["sha256"] for f in spec["files"]}
        assert hashes and not hashes & seen
        seen.update(hashes)
        assert hashes == set(d.provenance.raw_sha256)
        d.provenance.raw_sha256 = []
        with pytest.raises(ValueError, match="version"):
            measured.build(d, None)


def replay(root, cache, slug):
    """Use a descriptor-only checkout and compare the manifest with the live reader."""
    assert not (root / "datasets" / slug / "canonical").exists()
    manifest = json.loads((root / "datasets" / slug / "manifest.json").read_bytes())
    original = get(slug, root=root, cache_dir=cache)
    with patch.object(measured.PullContext, "download", side_effect=AssertionError("network in replay")):
        offline = get(slug, root=root, cache_dir=cache)
        if original.y() is not None:
            pd.testing.assert_frame_equal(original.y(), offline.y(), check_exact=True)
        else:
            assert offline.y() is None
        for s in original.sources():
            np.testing.assert_array_equal(original.x(s), offline.x(s))
            np.testing.assert_array_equal(original.wavelengths(s), offline.wavelengths(s))
            np.testing.assert_array_equal(original.observation_ids(s), offline.observation_ids(s))
            np.testing.assert_array_equal(original.sample_ids(s), offline.sample_ids(s))
    marker = max((cache / "public" / slug).glob("*/origin-pull.json"), key=lambda p: p.stat().st_mtime_ns)
    info = json.loads(marker.read_bytes())
    assets = {f["path"]: f["sha256"] for f in manifest["files"] if f["role"] == "canonical"}
    assert assets and assets == info["files"], sorted(k for k in set(assets) | set(info["files"]) if assets.get(k) != info["files"].get(k))
    assert {f["sha256"] for f in info["downloads"]} == set(original.descriptor.provenance.raw_sha256)
    print(slug, len(assets), hashlib.sha256(marker.read_bytes()).hexdigest(), flush=True)


if __name__ == "__main__":
    import argparse

    parser = argparse.ArgumentParser()
    parser.add_argument("cache", type=Path)
    parser.add_argument("slugs", nargs="*")
    args = parser.parse_args()
    for name in args.slugs or measured.recipes():
        replay(Path(__file__).resolve().parents[1], args.cache, name)
