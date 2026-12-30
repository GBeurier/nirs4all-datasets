"""Private IO cohorts retain their source geometry and identity."""
import json

import numpy as np
import pytest

import nirs4all_datasets as bank
from nirs4all_datasets.site import build_site

io = pytest.importorskip("nirs4all_io")


def test_catalog_cohort_roundtrip(tmp_path):
    (tmp_path / "catalog").mkdir()
    (tmp_path / "catalog/datasets.yaml").write_text("datasets: []")
    ids = ["private-1", "private-2"]

    def tensor(values, representation, **options):
        return io.TensorSource(values, ids[::-1], representation_id=representation, **options)

    data = io.MultimodalDataset({
        "rgb": tensor(np.zeros((2, 1, 2, 3), dtype="uint8"), "rgb_image", presence_mask=[True, False]),
        "cube": tensor(np.arange(24, dtype="float32").reshape(2, 2, 2, 3), "cube_hwb",
                       axis_coordinates={"band": [820, 795, 760]}, axis_units={"band": "nm"}),
        "temporal": tensor(np.ones((2, 4, 2)), "series_mv", axis_units={"time": "s"}),
        "markers": tensor(np.array([[0, 1], [1, 2]], dtype="int8"), "variant_matrix"),
        "text": tensor(["private-text", "short"], "text_raw"),
    }, sample_ids=ids, groups=["private-group", "other"], y=[1., 2.], partitions=["train", "test"])
    dest = bank.save_multimodal("cohort", data, root=tmp_path)
    restored = bank.get("cohort", root=tmp_path)
    assert restored.to_dict() == data.to_dict()
    assert restored.sources["markers"].values.tolist() == [[1, 2], [0, 1]]
    assert restored.sources["rgb"].presence_mask.tolist() == [False, True]
    card = bank.card("cohort", root=tmp_path)
    assert bank.list(tmp_path, modality="genotype") == [card]
    assert not bank.list(tmp_path, modality="spectroscopy")
    assert "private-" not in json.dumps(card)
    out = build_site(tmp_path, tmp_path / "site")
    assert not (out / "dataset/cohort.html").exists()
    build_site(tmp_path, out, include_local=True)
    html = (out / "dataset/cohort.html").read_text()
    assert "band (nm)" in html and "1 × 2 × 3" in html and "private-" not in html
    assert not list(out.rglob("cohort.json"))
    with pytest.raises(FileExistsError):
        bank.save_multimodal("cohort", data, root=tmp_path)
    with pytest.raises(ValueError):
        bank.save_multimodal("../unsafe", data, root=tmp_path)
    with pytest.raises(ValueError):
        bank.get("cohort", root=tmp_path, source="rgb")
    (dest / "cohort.json").write_text("{}")
    with pytest.raises(ValueError, match="integrity"):
        bank.get("cohort", root=tmp_path)
