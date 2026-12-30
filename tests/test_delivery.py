"""Offline routes, byte boundaries and local reference management."""
from __future__ import annotations

import json
import zipfile
from pathlib import Path
from typing import Any

import pytest
import yaml
from typer.testing import CliRunner

import nirs4all_datasets as bank
from nirs4all_datasets import _acquire
from nirs4all_datasets.cli import app
from nirs4all_datasets.public_pull.common import PullContext
from nirs4all_datasets.references import verify_original


def test_reference_repack_and_drift(tmp_path: Path) -> None:
    path = tmp_path / "source.zip"
    with zipfile.ZipFile(path, "w") as archive:
        archive.writestr("a/data.csv", "foo")
        archive.writestr("b.csv", "bar")
    original = bank.fingerprint(path)
    first = bank.snapshot("example", path, store=tmp_path / "store")
    assert bank.snapshot("example", (path,), store=tmp_path / "store") == first
    with zipfile.ZipFile(path, "w", compression=zipfile.ZIP_DEFLATED) as archive:
        archive.writestr("b.csv", "bar")
        archive.writestr("a/data.csv", "foo")
    current = bank.fingerprint(path)
    assert current["snapshot_sha256"] != original["snapshot_sha256"]
    assert current["content_sha256"] == original["content_sha256"]
    report = bank.compare_reference(path, first)
    assert report["matches"] and report["repacked"] == [path.name]
    before = original["files"][path.name]
    with pytest.raises(ValueError, match="SHA-256"):
        verify_original(path, "example", path.name, before["sha256"], before["size"], None)
    verify_original(path, "example", path.name, before["sha256"], before["size"], first)
    with zipfile.ZipFile(path, "w") as archive:
        archive.writestr("a/data.csv", "different")
    report = bank.compare_reference(path, first)
    assert not report["matches"] and report["changed"] == [path.name]
    with pytest.raises(ValueError, match="content changed"):
        verify_original(path, "example", path.name, before["sha256"], before["size"], first)
    second = bank.snapshot("example", path, store=tmp_path / "store")
    assert first != second and (first / "originals" / path.name).exists()
    assert CliRunner().invoke(app, ["compare-reference", str(path), str(first)]).exit_code == 1


def test_unsafe_reference(tmp_path: Path) -> None:
    with zipfile.ZipFile(tmp_path / "source.zip", "w") as archive:
        archive.writestr("../escape", "bad")
    with pytest.raises(ValueError, match="Unsafe ZIP"):
        bank.fingerprint(tmp_path)
    with pytest.raises(ValueError, match="outside"):
        bank.snapshot("example", tmp_path, store=tmp_path / "nested")


def test_local_guestbook_never_posts_and_requires_all_files(tmp_path: Path, monkeypatch: Any) -> None:
    import requests

    monkeypatch.setattr(requests.Session, "request", lambda *_a, **_kw: pytest.fail("unexpected network"))
    context = PullContext("example", tmp_path / "work", tmp_path / "cache", local_path=tmp_path)
    source = tmp_path / "table.csv"
    source.write_bytes(b"synthetic")
    assert context.dataverse_file(1, source.name, guestbook_id=293) == source
    with pytest.raises(FileNotFoundError, match="missing.csv"):
        context.dataverse_file(2, "missing.csv", guestbook_id=293)
    assert str(tmp_path) not in json.dumps(context.downloads)


def test_import_bundle_offline_and_export(tmp_path: Path, canonical_dataset: Any, monkeypatch: Any) -> None:
    pytest.importorskip("nirs4all_io", minversion="0.8")
    _, desc = canonical_dataset("manual_source", sample_of={"o1": "s1", "o2": "s2"}, targets={"Moisture": "numeric"})
    root = tmp_path / "registry"
    (root / "catalog/datasets").mkdir(parents=True)
    (root / f"catalog/datasets/{desc.id}.yaml").write_text(yaml.safe_dump(desc.model_dump(mode="json")))
    monkeypatch.setattr(_acquire, "fetch", lambda *_a, **_kw: pytest.fail("unexpected fetch"))
    cfg = {"root": root, "cache_dir": tmp_path / "cache"}
    src = tmp_path / "src/manual_source"
    ds = bank.get(desc.id, path=src, **cfg)
    assert ds.y()["Moisture"].tolist() == [1, 1.5]
    assert bank.get(desc.id, **cfg).sample_ids().tolist() == ["s1", "s2"]
    assert bank.get(desc.id, output="io", **cfg).manifest is not None
    dest = bank.get(desc.id, output="standard", out_dir=tmp_path / "standard", **cfg)
    assert json.loads((dest / "index.json").read_text())["id"] == desc.id
    with pytest.raises(FileExistsError):
        bank.get(desc.id, output="standard", out_dir=dest, **cfg)
    with pytest.raises(FileNotFoundError):
        bank.get(desc.id, path=tmp_path / "missing", **cfg)
    with pytest.raises(ValueError, match="local path"):
        bank.get(desc.id, path=src, token="unused", **cfg)


def test_io_spec_binds_only_named_local_inputs(registry: Path) -> None:
    nio = pytest.importorskip("nirs4all_io", minversion="0.8")
    folder = registry / "manual"
    folder.mkdir()
    (folder / "x.csv").write_text("1100,1102\n0.1,0.2\n0.2,0.4\n")
    spec = {"sources": [{"id": "X", "role": "features", "input": "x.csv", "modality": "spectroscopy", "params": {"delimiter": ","}}]}
    package = bank.get("corn", root=registry, path=folder, io_spec=spec, output="io")
    assert isinstance(package, nio.DatasetPackage)
    assert spec["sources"][0]["input"] == "x.csv"
    spec["sources"][0]["input"] = "../catalog/datasets/corn.yaml"
    with pytest.raises(ValueError, match="relative file"):
        bank.get("corn", root=registry, path=folder, io_spec=spec, output="io")


def test_originals_never_prepare_and_warn(tmp_path: Path, monkeypatch: Any) -> None:
    from nirs4all_datasets.public_pull import huelva

    file = tmp_path / "unparsed.zip"
    file.write_bytes(b"never parsed")
    monkeypatch.setattr(huelva, "build", lambda *_a: pytest.fail("unexpected conversion"))
    def download(request: Any, opts: Any) -> dict[str, Any]:
        assert opts["max_total_bytes"] == 10
        assert request["route"]["resources"][0]["sha256"] == huelva._SHA256
        return {"ok": True, "resources": [{"path": str(file), "status": "downloaded", "bytes": 10}]}

    monkeypatch.setattr(_acquire, "retrieve_raw", download)
    assert bank.get("S0002", output="raw", cache_dir=tmp_path, max_total_bytes=10) == (file,)
    status = bank.retrieve("S0002", cache_dir=tmp_path, max_total_bytes=10, prepare=False)
    assert status["resources"][0]["path"] == str(file) and "preparation" not in status
    context = PullContext("demo", tmp_path, tmp_path, max_total_bytes=10)
    with pytest.warns(bank.LargeDownloadWarning, match="1.00 GiB"):
        context.download("https://example.test/large.zip", sha256=huelva._SHA256, size=2**30)


def test_publisher_file_offline_native_recipe_and_inventory(tmp_path: Path, monkeypatch: Any) -> None:
    import pandas as pd
    import requests

    monkeypatch.setattr(requests.Session, "request", lambda *_a, **_kw: pytest.fail("unexpected network"))
    monkeypatch.setattr(_acquire, "retrieve_raw", lambda *_a, **_kw: pytest.fail("unexpected origin"))
    folder = tmp_path / "files"
    folder.mkdir()
    slug = "mendeley_chicken_meat_authenticity_handheld_nir"
    file = folder / "Data-Parastar et al 2020 Food Control v2.csv"
    table = pd.DataFrame({"Sample_number": [42, 43], "Production_system": ["A", "B"], "Scan_type": ["OM", "OM"], "Freshness": ["FR", "NF"],
                          **{f"X{i}": [i, i + 1] for i in range(1000, 1125)}})
    table.to_csv(file, sep=";", index=False)
    reference = bank.snapshot(slug, folder, store=tmp_path / "library")
    cfg = {"root": tmp_path, "cache_dir": tmp_path / "cache", "max_total_bytes": 0}
    assert bank.get(slug, path=folder, output="raw", reference=reference, **cfg) == (file,)
    ds = bank.get(slug, path=folder, reference=reference, **cfg)
    assert ds.x().shape == (2, 125)
    assert bank.get(slug, **cfg).x()[1, 0] == 1001
    file.write_bytes(b"changed")
    with pytest.raises(ValueError, match="content changed"):
        bank.get(slug, path=folder, reference=reference, **cfg)
    assert bank.get(slug, **cfg).x()[1, 0] == 1001
    (folder / "extra.txt").write_text("extra")
    unexpected = bank.snapshot(slug, folder, store=tmp_path / "library")
    with pytest.raises(ValueError, match="inventory"):
        bank.get(slug, path=folder, output="raw", reference=unexpected, **cfg)


def test_required_guestbook_links_to_request_page_without_network(tmp_path: Path, monkeypatch: Any) -> None:
    import requests

    monkeypatch.setattr(requests.Session, "request", lambda *_a, **_kw: pytest.fail("unexpected network"))
    with pytest.raises(ValueError, match=r"https://doi.org/10.7910/DVN/YD34OX.*path="):
        bank.get("harvard_dataverse_malaria_anopheles_gambiae_nir", root=tmp_path, cache_dir=tmp_path)
