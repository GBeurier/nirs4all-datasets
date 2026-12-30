"""Standard interchange uses synthetic canonical data and the IO owner's real cohorts."""

from __future__ import annotations

import csv
import json
from pathlib import Path
from typing import Any

import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq
import pytest

from nirs4all_datasets.dataset import NirsDataset
from nirs4all_datasets.manifest import build_manifest, sha256_file, write_manifest
from nirs4all_datasets.schema import Tier
from nirs4all_datasets.standard_export import export_standard


def _rows(file: Path) -> list[dict[str, str]]:
    with file.open(encoding="utf-8", newline="") as stream:
        return list(csv.DictReader(stream))


def _index(root: Path) -> dict[str, Any]:
    index: dict[str, Any] = json.loads((root / "index.json").read_text(encoding="utf-8"))
    assert index["schema"] == "nirs4all.datasets.standard" and index["schema_version"] == 1
    assert index["sha256"] == {p.relative_to(root).as_posix(): sha256_file(p) for p in root.rglob("*") if p.is_file() and p.name != "index.json"}
    return index


def test_canonical_keeps_asymmetric_acquisitions_and_native_split(tmp_path: Path, canonical_dataset: Any) -> None:
    source, descriptor = canonical_dataset(
        "asymmetric", blocks=("X1", "X2"), block_obs={"X1": ["o1", "o2"], "X2": ["o3"]},
        sample_of={"o1": "s1", "o2": "s1", "o3": "s2"}, targets={"Moisture": "numeric"},
        extra_meta=("site",), split={"o1": "cal", "o2": "cal", "o3": "val"},
    )
    ds = NirsDataset(source, descriptor)
    destination = tmp_path / "export"
    assert export_standard(ds, destination) == destination
    index = _index(destination)
    assert index["versions"]["content"] == descriptor.versions.content
    assert index["provenance"]["processing_hash"]
    first, second = index["sources"]
    assert first["axis_unit"] == "nm" and first["axis_coordinates"] == ["1100", "1102"]
    assert first["shape"] == [2, 2] and second["shape"] == [1, 2]
    rows = _rows(destination / first["path"])
    assert [(row["observation_id"], row["sample_id"]) for row in rows] == [("o1", "s1"), ("o2", "s1")]
    assert float(rows[0]["1102"]) == pytest.approx(0.2)
    assert _rows(destination / second["path"])[0]["sample_id"] == "s2"
    assert {"Moisture": "target", "site": "metadata"}.items() <= {v["name"]: v["role"] for v in index["variables"]}.items()
    tables = {table["role"]: table for table in index["tables"]}
    assert tables["variables"]["join_key"] == "observation_id"
    variables = _rows(destination / tables["variables"]["path"])
    assert {row["observation_id"]: float(row["Moisture"]) for row in variables} == {"o1": 1.0, "o2": 1.5, "o3": 2.0}
    assert {row["partition"] for row in _rows(destination / tables["split"]["path"])} == {"cal", "val"}
    with pytest.raises(FileExistsError):
        export_standard(ds, destination)
    assert _index(destination) == index


def test_anonymized_export_exposes_only_public_variables(tmp_path: Path, canonical_dataset: Any) -> None:
    source, descriptor = canonical_dataset("opaque", blocks=("X",), targets={"SecretTrait": "numeric"}, extra_meta=("SecretSite",))
    ds = NirsDataset(source, descriptor.model_copy(update={"tier": Tier.ANONYMIZED}))
    root = export_standard(ds, tmp_path / "export")
    assert [v["name"] for v in _index(root)["variables"]] == [v.name for v in ds.variables()]
    assert all("Secret" not in file.read_text(encoding="utf-8") for file in root.iterdir())


def test_export_verifies_and_uses_archived_precision(tmp_path: Path, canonical_dataset: Any) -> None:
    source, descriptor = canonical_dataset("precision", blocks=("X",))
    ds = NirsDataset(source, descriptor)
    precise = ds.x("X").astype(np.float64) + 1e-12
    path = source / "canonical/precision/X_f64.parquet"
    path.parent.mkdir()
    pq.write_table(pa.table({"observation_id": ds.observation_ids("X").tolist(), "original": pa.FixedSizeListArray.from_arrays(precise.ravel(), 2)}), path)
    manifest = build_manifest(descriptor, dataset_dir=source, converter_name="test", converter_version="1", converter_config={}, row_counts={})
    write_manifest(manifest, source / "manifest.json")
    root = export_standard(ds, tmp_path / "precise")
    entry = _index(root)["sources"][0]
    assert entry["dtype"] == "float64"
    assert float(_rows(root / entry["path"])[0]["1100"]) == precise[0, 0]
    path.unlink()
    with pytest.raises(ValueError, match="unverified"):
        export_standard(ds, tmp_path / "incomplete")
    assert not (tmp_path / "incomplete").exists()


def test_io_cohort_keeps_alignment_masks_and_unmodified_pixels(tmp_path: Path) -> None:
    io = pytest.importorskip("nirs4all_io", minversion="0.8")
    from PIL import Image

    ids = ("p1", "p2")
    cube = np.arange(24, dtype=np.float32).reshape(2, 2, 2, 3)
    rgb = np.arange(12, dtype=np.uint8).reshape(1, 2, 2, 3)
    cohort = io.MultimodalDataset(
        {
            "scene": io.TensorSource(cube, ids[::-1], representation_id="cube_hwb", axis_coordinates={"band": [840, 810, 790]}, axis_units={"band": "nm"}),
            "photo": io.TensorSource(rgb, ["p2"], representation_id="rgb_image"),
            "float": io.TensorSource(cube[..., 0], ids, representation_id="gray_image"),
            "calls": io.TensorSource(np.array([[0, 1], [1, 2]], dtype=np.int8), ids, representation_id="variant_matrix", axis_coordinates={"variant": ["v1", "v2"]}),
        },
        sample_ids=ids, source_alignment="left", groups=["g1", "g2"], partitions=["train", "test"],
        metadata={"site": ["north", "south"]}, y=[[1.0, 2.0], [3.0, 4.0]], target_names=["one", "two"], target_mask=[[True, False], [True, True]],
    )
    root = export_standard(cohort, tmp_path / "export")
    index = _index(root)
    sources = {item["source_id"]: item for item in index["sources"]}
    samples = _rows(root / index["samples"])
    assert [(row["sample_id"], row["partition"], row["group"]) for row in samples] == [("p1", "train", "g1"), ("p2", "test", "g2")]
    assert [row[sources["photo"]["presence_column"]] for row in samples] == ["False", "True"]
    assert _rows(root / index["targets"])[0] == {"sample_id": "p1", "one": "1.0", "two": ""}
    assert _rows(root / index["target_mask"])[0]["two"] == "False"
    assert _rows(root / index["metadata"])[1]["site"] == "south"
    assert _rows(root / sources["calls"]["path"])[1] == {"sample_id": "p2", "v1": "1", "v2": "2"}
    assert sources["scene"]["axis_coordinates"]["band"] == [840, 810, 790]
    assert sources["scene"]["axis_units"]["band"] == "nm"
    sample = _rows(root / sources["scene"]["path"])[0]
    assert sample["sample_id"] == "p1"
    np.testing.assert_array_equal(np.load(root / sample["path"], allow_pickle=False), cube[1])
    gray = _rows(root / sources["float"]["path"])[0]
    np.testing.assert_array_equal(np.load(root / gray["path"], allow_pickle=False), cube[0, ..., 0])
    (photo,) = _rows(root / sources["photo"]["path"])
    assert photo["sample_id"] == "p2" and photo["path"].endswith(".png")
    with Image.open(root / photo["path"]) as image:
        np.testing.assert_array_equal(np.asarray(image), rgb[0])


def test_io_mixed_cells_and_colliding_headers(tmp_path: Path) -> None:
    io = pytest.importorskip("nirs4all_io", minversion="0.8")
    ids = ["a", "b"]
    table = io.TensorSource([["1"], [1]], ids, representation_id="tabular_mixed", feature_names=["sample_id"])
    cohort = io.MultimodalDataset({"mixed": table}, sample_ids=ids, y=["1", 1], metadata={"site": ["1", 1]})
    root = export_standard(cohort, tmp_path / "mixed")
    index = _index(root)
    source = index["sources"][0]
    assert source["cell_encoding"] == index["target_cell_encoding"] == index["metadata_encodings"][0] == "json"
    for path, key in [(source["path"], "value_0"), (index["targets"], "y"), (index["metadata"], "site")]:
        rows = _rows(root / path)
        assert [row["sample_id"] for row in rows] == ids
        assert [json.loads(row[key]) for row in rows] == ["1", 1]


def test_series_keep_declared_time_and_variable_lengths(tmp_path: Path) -> None:
    io = pytest.importorskip("nirs4all_io", minversion="0.8")
    ids = ["s1", "s2"]
    cohort = io.MultimodalDataset(
        {
            "dense": io.TensorSource(np.arange(4.0).reshape(2, 2, 1), ids, representation_id="series_mv", axis_coordinates={"time": [2, 7]}),
            "ragged": io.RaggedSeriesSource(np.array([[0.1], [0.2], [0.3]]), [0, 2, 3], ids, time_coordinates=[1, 4, 10], channel_names=["temp"], time_unit="s"),
        }, sample_ids=ids,
    )
    root = export_standard(cohort, tmp_path / "series")
    index = _index(root)
    assert "targets" not in index
    dense, ragged = index["sources"]
    assert [float(row["time"]) for row in _rows(root / dense["path"])] == [2, 7, 2, 7]
    assert [(row["sample_id"], float(row["time"]), float(row["temp"])) for row in _rows(root / ragged["path"])] == [("s1", 1, 0.1), ("s1", 4, 0.2), ("s2", 10, 0.3)]
