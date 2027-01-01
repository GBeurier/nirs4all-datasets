"""Tests for :class:`nirs4all_datasets.dataset.NirsDataset` (schema 2.0, real canonical data)."""

from __future__ import annotations

import json
import sys
import types
from pathlib import Path
from typing import Any

import numpy as np
import pandas as pd
import pytest

from nirs4all_datasets.dataset import NirsDataset
from nirs4all_datasets.schema import Tier, Variable, VariableRole


def _assert_loaded_as_assembled_contract(assembled: Any) -> None:
    if isinstance(assembled, dict):
        block = assembled["blocks"]["train"]
        assert block["x_shapes"] == [[2, 2]]
        assert block["x"][0] == [[0.1, 0.2], [0.1, 0.2]]
        assert block["y_shape"] == [2, 1]
        assert block["y"] == [[1.0], [1.5]]
        assert {"site", "partition"} <= set(block["metadata_columns"])
        return

    block = assembled.blocks["train"]
    np.testing.assert_allclose(block.X[0], [[0.1, 0.2], [0.1, 0.2]], rtol=1e-6)
    np.testing.assert_allclose(block.y, [[1.0], [1.5]], rtol=1e-6)
    assert {"site", "partition"} <= set(block.metadata.columns)


def test_sources_lists_block_ids_in_order(canonical_dataset: Any) -> None:
    dataset_dir, desc = canonical_dataset("corn", blocks=("X1", "X2", "X3"), sample_of={"o1": "s1", "o2": "s2"})
    ds = NirsDataset(dataset_dir, desc)
    assert ds.sources() == ["X1", "X2", "X3"]
    assert ds.id == "corn"


def test_x_single_source_drops_id_columns(canonical_dataset: Any) -> None:
    # The leaf has 2 observations and 2 wavelength columns (1100, 1102) per block.
    dataset_dir, desc = canonical_dataset("corn", blocks=("X1", "X2"), sample_of={"o1": "s1", "o2": "s2"})
    ds = NirsDataset(dataset_dir, desc)
    x1 = ds.x("X1")
    assert isinstance(x1, np.ndarray)
    assert x1.ndim == 2
    assert x1.shape == (2, 2)  # rows = observations, cols = wavelengths (observation_id/sample_id dropped)
    assert x1.dtype == np.float32
    assert ds.wavelengths("X1").tolist() == [1100.0, 1102.0]


def test_x_concat_false_returns_dict_of_arrays(canonical_dataset: Any) -> None:
    dataset_dir, desc = canonical_dataset("corn", blocks=("X1", "X2", "X3"), sample_of={"o1": "s1", "o2": "s2"})
    ds = NirsDataset(dataset_dir, desc)
    out = ds.x(concat=False)
    assert isinstance(out, dict)
    assert set(out) == {"X1", "X2", "X3"}
    for sid, arr in out.items():
        assert isinstance(arr, np.ndarray)
        assert arr.shape == (2, 2)


def test_x_multi_sample_aligned_sources_raises_actionable_error(canonical_dataset: Any) -> None:
    # 3 sample-aligned sources cannot be safely row-concatenated; x() must refuse and guide the user.
    dataset_dir, desc = canonical_dataset("corn", blocks=("X1", "X2", "X3"), sample_of={"o1": "s1", "o2": "s2"})
    ds = NirsDataset(dataset_dir, desc)
    with pytest.raises(ValueError) as excinfo:
        ds.x()
    message = str(excinfo.value)
    assert "source=" in message
    assert "concat=False" in message


def test_x_single_observation_aligned_source_returns_2d_array(canonical_dataset: Any) -> None:
    # A single observation-aligned source (no sample_id mapping) -> x() yields one 2D array.
    dataset_dir, desc = canonical_dataset("mono", blocks=("X",), sample_of=None)
    ds = NirsDataset(dataset_dir, desc)
    x = ds.x()
    assert isinstance(x, np.ndarray)
    assert x.ndim == 2
    assert x.shape == (2, 2)


def test_observation_aligned_matrices_follow_primary_ids(canonical_dataset: Any) -> None:
    root, descriptor = canonical_dataset("paired", blocks=("X1", "X2"))
    path = root / "canonical/sources/X2.parquet"
    frame = pd.read_parquet(path)
    frame["1100"] = [0.5, 0.7]
    frame.iloc[::-1].to_parquet(path, index=False)
    dataset = NirsDataset(root, descriptor)
    np.testing.assert_allclose(dataset.x()[:, 2], [0.5, 0.7])
    assert dataset.to_io_spec()["sources"][1]["join"] == {"to": "X1", "on": "observation_id", "how": "1:1", "coverage": "complete"}
    np.testing.assert_allclose(dataset.x(concat=False)["X2"][:, 0], [0.7, 0.5])
    frame.loc[1, "observation_id"] = "different"
    frame.to_parquet(path, index=False)
    with pytest.raises(ValueError, match="observation_id set differs"):
        dataset.x()


@pytest.mark.parametrize(
    ("key", "values", "message"),
    [
        ("sample_id", ["o2", "o1"], "conflicting sample_id"),
        ("sample_id", ["o1", None], "missing sample_id"),
        ("observation_id", ["o1", " "], "missing observation_id"),
        ("observation_id", ["o1", "o1"], "duplicate observation_id"),
    ],
)
def test_conflicting_or_missing_source_identities_block_alignment(canonical_dataset: Any, key: str, values: list[str | None], message: str) -> None:
    root, descriptor = canonical_dataset("conflict", blocks=("X1", "X2"))
    path = root / "canonical/sources/X2.parquet"
    frame = pd.read_parquet(path)
    frame[key] = values
    frame.to_parquet(path, index=False)
    dataset = NirsDataset(root, descriptor)
    with pytest.raises(ValueError, match=message):
        dataset.to_io_spec()
    with pytest.raises(ValueError, match=message):
        dataset.x()


def test_sources_with_independent_observation_ids_join_only_on_unique_samples(canonical_dataset: Any) -> None:
    root, descriptor = canonical_dataset(
        "independent", blocks=("X1", "X2"), block_obs={"X1": ["o1", "o2"], "X2": ["p1", "p2"]},
        sample_of={"o1": "s1", "o2": "s2", "p1": "s2", "p2": "s1"},
    )
    spec = NirsDataset(root, descriptor).to_io_spec()
    assert spec["sources"][1]["join"] == {"to": "X1", "on": "sample_id", "how": "1:1", "coverage": "complete"}


def test_y_returns_targets_keyed_by_sample(canonical_dataset: Any) -> None:
    dataset_dir, desc = canonical_dataset("corn", blocks=("X1",), sample_of={"o1": "s1", "o2": "s2"}, targets={"Moisture": "numeric", "variety": "categorical"})
    ds = NirsDataset(dataset_dir, desc)
    y = ds.y()
    assert y is not None
    assert "sample_id" in y.columns
    assert {"Moisture", "variety"} <= set(y.columns)
    assert sorted(y["sample_id"].astype(str)) == ["s1", "s2"]

    one = ds.y("Moisture")
    assert one is not None
    assert list(one.columns) == ["sample_id", "Moisture"]


def test_metadata_returns_only_metadata_role_columns(canonical_dataset: Any) -> None:
    dataset_dir, desc = canonical_dataset("corn", blocks=("X1",), sample_of={"o1": "s1", "o2": "s2"}, extra_meta=("site",))
    ds = NirsDataset(dataset_dir, desc)
    meta_names = {v.name for v in desc.variables if v.role is VariableRole.METADATA}
    assert "site" in meta_names

    meta = ds.metadata()
    assert meta is not None
    assert "sample_id" in meta.columns
    # only role==metadata columns are exposed, never the targets.
    target_names = {v.name for v in desc.variables if v.role is VariableRole.TARGET}
    assert set(meta.columns) - {"sample_id"} <= meta_names
    assert not (set(meta.columns) & target_names)


def test_split_returns_labels_when_native_split_exists(canonical_dataset: Any) -> None:
    dataset_dir, desc = canonical_dataset("mono", blocks=("X",), sample_of=None, split={"o1": "cal", "o2": "val"})
    ds = NirsDataset(dataset_dir, desc)
    split = ds.split("original")
    assert split is not None
    assert "partition" in split.columns
    assert sorted(split["partition"].astype(str)) == ["cal", "val"]


def test_split_absent_returns_none(canonical_dataset: Any) -> None:
    dataset_dir, desc = canonical_dataset("mono", blocks=("X",), sample_of=None)
    ds = NirsDataset(dataset_dir, desc)
    assert ds.split("original") is None
    assert ds.split("does_not_exist") is None


def test_tier_and_variables_and_card(canonical_dataset: Any) -> None:
    dataset_dir, desc = canonical_dataset("mono", blocks=("X",), sample_of=None)
    ds = NirsDataset(dataset_dir, desc)
    assert ds.tier is Tier.PRIVATE  # synthetic non-public leaf -> private tier
    variables = ds.variables()
    assert variables and all(isinstance(v, Variable) for v in variables)
    assert ds.card() is None  # no card.json built by the canonical_dataset fixture


def test_public_leaf_has_public_tier(canonical_dataset: Any) -> None:
    dataset_dir, desc = canonical_dataset("pub", blocks=("X",), sample_of=None, public=True)
    ds = NirsDataset(dataset_dir, desc)
    assert ds.tier is Tier.PUBLIC


def test_observation_and_sample_ids(canonical_dataset: Any) -> None:
    dataset_dir, desc = canonical_dataset("corn", blocks=("X1",), sample_of={"o1": "s1", "o2": "s2"})
    ds = NirsDataset(dataset_dir, desc)
    assert ds.observation_ids("X1").tolist() == ["o1", "o2"]
    assert sorted(ds.sample_ids().tolist()) == ["s1", "s2"]


def test_to_nirs4all_builds_a_spectrodataset(canonical_dataset: Any) -> None:
    pytest.importorskip("nirs4all")  # the nirs4all constructor is environment-dependent
    dataset_dir, desc = canonical_dataset("mono", blocks=("X",), sample_of=None)
    ds = NirsDataset(dataset_dir, desc)
    spectro = ds.to_nirs4all()
    assert spectro is not None
    assert spectro.num_samples == 2


def test_to_nirs4all_accepts_metadata_with_an_empty_cell(canonical_dataset: Any) -> None:
    pytest.importorskip("nirs4all")
    dataset_dir, desc = canonical_dataset("mono", blocks=("X",), sample_of=None, extra_meta=("site",))
    variables = next(dataset_dir.rglob("variables.parquet"))
    table = pd.read_parquet(variables)
    table["site"] = ["north", None]
    table.to_parquet(variables, index=False)
    spectro = NirsDataset(dataset_dir, desc).to_nirs4all()
    assert spectro.metadata_column("site").tolist()[0] == "north"
    assert pd.isna(spectro.metadata_column("site").tolist()[1])


def test_to_nirs4all_keeps_names_repetitions_and_a_missing_value(canonical_dataset: Any) -> None:
    pytest.importorskip("nirs4all")
    observations = {"o1": "s1", "o2": "s1", "o3": "s2", "o4": "s2"}
    dataset_dir, desc = canonical_dataset("scans", block_obs={"X": list(observations)}, sample_of=observations, targets={"Moisture": "numeric"})
    source = dataset_dir / "canonical" / "sources" / "X.parquet"
    table = pd.read_parquet(source)
    table.loc[1, "1102"] = np.nan
    table.to_parquet(source, index=False)

    spectro = NirsDataset(dataset_dir, desc).to_nirs4all()

    assert (spectro.name, spectro.repetition) == ("scans", "sample_id")
    assert spectro.metadata_column("sample_id").tolist() == ["s1", "s1", "s2", "s2"]
    np.testing.assert_allclose(spectro.x({"partition": "train"}), [[0.1, 0.2], [0.1, np.nan], [0.1, 0.2], [0.1, 0.2]], rtol=1e-6)


def test_to_nirs4all_joins_sources_by_sample_and_not_by_position(canonical_dataset: Any) -> None:
    pytest.importorskip("nirs4all")
    dataset_dir, desc = canonical_dataset("pair", blocks=("X1", "X2"), sample_of={"o1": "s1", "o2": "s2"}, targets={"Moisture": "numeric"})
    source = dataset_dir / "canonical" / "sources" / "X2.parquet"
    table = pd.read_parquet(source)
    table["1100"] = [0.5, 0.7]
    table.iloc[::-1].to_parquet(source, index=False)

    first, second = NirsDataset(dataset_dir, desc).to_nirs4all().x({"partition": "train"}, concat_source=False)

    np.testing.assert_allclose(first, [[0.1, 0.2], [0.1, 0.2]], rtol=1e-6)
    np.testing.assert_allclose(second[:, 0], [0.5, 0.7], rtol=1e-6)


def test_a_native_split_is_applied_on_request_only(canonical_dataset: Any) -> None:
    pytest.importorskip("nirs4all")
    observations = {f"o{i}": f"s{i}" for i in range(4)}
    dataset_dir, desc = canonical_dataset(
        "parts", block_obs={"X": list(observations)}, sample_of=observations, targets={"Moisture": "numeric"},
        split={"o0": "cal", "o1": "cal", "o2": "val", "o3": "cal"},
    )
    ds = NirsDataset(dataset_dir, desc)

    assert "partitions" not in ds.to_io_spec()
    assert len(ds.to_nirs4all().x({"partition": "train"})) == 4
    applied = ds.to_nirs4all(apply_split=True)
    assert (len(applied.x({"partition": "train"})), len(applied.x({"partition": "test"}))) == (3, 1)
    assert applied.y({"partition": "test"}).ravel().tolist() == [2.0]
    with pytest.raises(ValueError, match="no training and test part"):
        ds.to_nirs4all(split="other", apply_split=True)


def test_an_anonymized_dataset_reaches_nirs4all_masked(canonical_dataset: Any) -> None:
    pytest.importorskip("nirs4all")
    observations = {f"o{i}": f"s{i}" for i in range(9)}
    dataset_dir, desc = canonical_dataset("secret", block_obs={"X": list(observations)}, sample_of=observations, targets={"Moisture": "numeric"}, extra_meta=("site",))
    ds = NirsDataset(dataset_dir, desc.model_copy(update={"tier": Tier.ANONYMIZED}))

    spectro = ds.to_nirs4all()

    assert "site" not in spectro.metadata_columns
    np.testing.assert_allclose(spectro.y({"partition": "train"}).ravel(), ds.y().iloc[:, 1], rtol=1e-6)
    with pytest.raises(RuntimeError, match="unmasked canonical variables"):
        ds.to_io_spec()


@pytest.mark.parametrize("page", ["README.md", "docs/index.md"])
def test_the_first_example_of_a_page_runs(page: str, canonical_dataset: Any, monkeypatch: Any, capsys: Any) -> None:
    pytest.importorskip("nirs4all")
    observations = {f"o{i:02d}": f"s{i // 2:02d}" for i in range(60)}
    dataset_dir, desc = canonical_dataset("walnut", block_obs={"X": list(observations)}, sample_of=observations, targets={"Moisture": "numeric"})
    values = pd.read_parquet(dataset_dir / "canonical" / "variables.parquet").set_index("sample_id")["Moisture"]
    rows = pd.DataFrame(list(observations.items()), columns=["observation_id", "sample_id"])
    axis, draw = np.arange(1100, 1300, 4), np.random.default_rng(3)
    amount = values.reindex(rows["sample_id"]).to_numpy()[:, None]
    spectra = 1 + 0.02 * amount * np.exp(-(((axis - 1150) / 20) ** 2)) + np.exp(-(((axis - 1250) / 20) ** 2)) + draw.normal(0, 0.001, (60, 50))
    pd.concat([rows, pd.DataFrame(spectra, columns=axis.astype(str))], axis=1).to_parquet(dataset_dir / "canonical" / "sources" / "X.parquet", index=False)
    monkeypatch.setattr("nirs4all_datasets.get", lambda name: NirsDataset(dataset_dir, desc))
    monkeypatch.chdir(dataset_dir)

    example = (Path(__file__).resolve().parents[1] / page).read_text(encoding="utf-8").split("```python\n")[1].split("```")[0]
    exec(compile(example, page, "exec"), {})

    assert float(capsys.readouterr().out.split()[-1]) < 0.5 * values.std()


def test_to_io_spec_exposes_canonical_parquet_bridge(canonical_dataset: Any) -> None:
    dataset_dir, desc = canonical_dataset(
        "bridge",
        blocks=("X",),
        sample_of={"o1": "s1", "o2": "s2"},
        targets={"Moisture": "numeric"},
        extra_meta=("site",),
        split={"o1": "cal", "o2": "val"},
    )
    ds = NirsDataset(dataset_dir, desc)

    spec = ds.to_io_spec()

    assert spec["name"] == "bridge"
    assert spec["sample_index"] == {"by": "id", "key": "sample_id", "observation_id": "observation_id"}
    by_id = {source["id"]: source for source in spec["sources"]}
    assert set(by_id) == {"X", "variables", "split_original"}
    assert by_id["X"]["input"].endswith("canonical/sources/X.parquet")
    assert by_id["X"]["columns"] == [
        {"role": "ignore", "select": ["observation_id", "sample_id"]},
        {"role": "features", "select": ["1100", "1102"]},
    ]
    assert by_id["variables"]["join"] == {"to": "X", "on": "sample_id", "how": "m:1", "coverage": "warn"}
    assert {"role": "targets", "select": ["Moisture"]} in by_id["variables"]["columns"]
    assert {"role": "metadata", "select": ["site"]} in by_id["variables"]["columns"]
    assert by_id["split_original"]["columns"] == [{"role": "metadata", "select": ["partition"]}]


def test_io_spec_unknown_dataset_exits_cleanly(tmp_path: Path) -> None:
    from typer.testing import CliRunner

    from nirs4all_datasets.cli import app

    out = tmp_path / "spec.json"
    result = CliRunner().invoke(app, ["io-spec", "absent_dataset", "--root", str(tmp_path), "--out", str(out)])
    assert result.exit_code == 1
    assert "unknown dataset 'absent_dataset'" in result.output
    assert not out.exists()


def test_io_spec_command_writes_what_core_reads(canonical_dataset: Any, monkeypatch: Any, tmp_path: Path) -> None:
    from typer.testing import CliRunner

    from nirs4all_datasets.cli import app

    dataset_dir, desc = canonical_dataset("disk", sample_of={"o1": "s1", "o2": "s2"}, targets={"Moisture": "numeric"})
    monkeypatch.setattr("nirs4all_datasets.access.get", lambda name, **options: NirsDataset(dataset_dir, desc))
    out = tmp_path / "disk.json"

    assert CliRunner().invoke(app, ["io-spec", "disk", "--out", str(out)]).exit_code == 0
    assert json.loads(out.read_text(encoding="utf-8")) == NirsDataset(dataset_dir, desc).to_io_spec()
    refused = CliRunner().invoke(app, ["io-spec", "disk", "--out", str(out), "--source", "X9"])
    assert refused.exit_code == 1

    sdk = pytest.importorskip("nirs4all")
    record = sdk.command("dataset", record={"input": str(out)})["dataset"]["dataset"]
    assert (record["sample_ids"], record["y"]["values"]) == (["o1", "o2"], [1.0, 1.5])


def test_to_dataset_package_delegates_to_nirs4all_io(canonical_dataset: Any) -> None:
    pytest.importorskip("nirs4all_io")
    dataset_dir, desc = canonical_dataset(
        "bridge_pkg",
        blocks=("X",),
        sample_of={"o1": "s1", "o2": "s2"},
        targets={"Moisture": "numeric"},
        extra_meta=("site",),
    )
    ds = NirsDataset(dataset_dir, desc)

    package = ds.to_dataset_package()

    assert package.name == "bridge_pkg"
    block = package.to_assembled().blocks["train"]
    np.testing.assert_allclose(block.X[0], [[0.1, 0.2], [0.1, 0.2]], rtol=1e-6)
    np.testing.assert_allclose(block.y, [[1.0], [1.5]], rtol=1e-6)
    assert "site" in block.metadata.columns


def test_to_dataset_package_rejects_io_without_package_helper(canonical_dataset: Any, monkeypatch: Any) -> None:
    dataset_dir, desc = canonical_dataset("bridge_pkg_guard", blocks=("X",), sample_of={"o1": "s1", "o2": "s2"})
    ds = NirsDataset(dataset_dir, desc)
    monkeypatch.setitem(sys.modules, "nirs4all_io", types.SimpleNamespace(load=lambda *args, **kwargs: None, to_spec=lambda *args, **kwargs: None))

    with pytest.raises(RuntimeError, match="DatasetPackage support"):
        ds.to_dataset_package()


def test_nirs4all_io_load_accepts_real_reference_dataset(canonical_dataset: Any) -> None:
    nirs4all_io = pytest.importorskip("nirs4all_io")
    dataset_dir, desc = canonical_dataset(
        "bridge_load",
        blocks=("X",),
        sample_of={"o1": "s1", "o2": "s2"},
        targets={"Moisture": "numeric"},
        extra_meta=("site",),
    )
    ds = NirsDataset(dataset_dir, desc)

    package = nirs4all_io.load(ds, target="dataset_package")

    assert package.name == "bridge_load"
    block = package.to_assembled().blocks["train"]
    np.testing.assert_allclose(block.X[0], [[0.1, 0.2], [0.1, 0.2]], rtol=1e-6)
    np.testing.assert_allclose(block.y, [[1.0], [1.5]], rtol=1e-6)
    assert block.metadata["site"].tolist() == ["meta", "meta"]


def test_nirs4all_io_load_accepts_to_io_spec_as_assembled(canonical_dataset: Any) -> None:
    nirs4all_io = pytest.importorskip("nirs4all_io")
    dataset_dir, desc = canonical_dataset(
        "bridge_assembled",
        blocks=("X",),
        sample_of={"o1": "s1", "o2": "s2"},
        targets={"Moisture": "numeric"},
        extra_meta=("site",),
        split={"o1": "cal", "o2": "val"},
    )
    ds = NirsDataset(dataset_dir, desc)

    _assert_loaded_as_assembled_contract(nirs4all_io.load(ds.to_io_spec(), target="assembled"))
    _assert_loaded_as_assembled_contract(nirs4all_io.load(ds, target="assembled"))


def test_to_io_spec_refuses_ambiguous_multisource_repetitions(canonical_dataset: Any) -> None:
    dataset_dir, desc = canonical_dataset(
        "asym",
        blocks=("X1", "X2"),
        block_obs={"X1": ["o1", "o2", "o3"], "X2": ["p1", "p2"]},
        sample_of={"o1": "s1", "o2": "s1", "o3": "s2", "p1": "s1", "p2": "s2"},
    )
    ds = NirsDataset(dataset_dir, desc)

    with pytest.raises(ValueError, match="many-to-many join"):
        ds.to_io_spec()

    one = ds.to_io_spec(source="X1")
    assert [source["id"] for source in one["sources"] if source["id"].startswith("X")] == ["X1"]


def test_archived_precision_requires_manifest_keys_and_matching_projection(canonical_dataset: Any) -> None:
    import pyarrow as pa
    import pyarrow.parquet as pq

    from nirs4all_datasets.manifest import build_manifest, write_manifest

    folder, descriptor = canonical_dataset("precision", blocks=("X",), sample_of={"o1": "s1", "o2": "s2"})
    ds = NirsDataset(folder, descriptor)
    stored = ds.x("X")
    np.testing.assert_array_equal(ds.archived_x("X"), stored)
    precise = stored.astype(np.float64) + 1e-12
    path = folder / "canonical/precision/X_f64.parquet"
    path.parent.mkdir()

    def save(ids, values):
        table = pa.table({"observation_id": ids, "original": pa.FixedSizeListArray.from_arrays(values.ravel(), values.shape[1])})
        pq.write_table(table, path)
        manifest = build_manifest(descriptor, dataset_dir=folder, converter_name="test", converter_version="1", converter_config={}, row_counts={})
        write_manifest(manifest, folder / "manifest.json")

    keys = ds.observation_ids("X").tolist()
    save(keys, precise)
    np.testing.assert_array_equal(ds.archived_x("X"), precise)
    path.write_bytes(b"corrupt")
    with pytest.raises(ValueError, match="unverified"):
        ds.archived_x("X")
    save(keys[::-1], precise)
    with pytest.raises(ValueError, match="order"):
        ds.archived_x("X")
    save(keys, precise + 1)
    with pytest.raises(ValueError, match="projection"):
        ds.archived_x("X")
