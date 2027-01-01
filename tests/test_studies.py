"""Public study discovery, access boundaries and static reporting."""

import json
from pathlib import Path
from urllib.parse import urlsplit

import pytest
from typer.testing import CliRunner

from nirs4all_datasets import get, native, studies
from nirs4all_datasets.cli import app
from nirs4all_datasets.public_pull import available
from nirs4all_datasets.retrieval import retrieve
from nirs4all_datasets.site.model import Catalog
from nirs4all_datasets.site.studies import render_studies

ROOT = Path(__file__).resolve().parents[1]


def test_study_routes_and_evidence():
    rows = studies.search()
    keys = {row["id"] for row in rows}
    assert len(keys) == len(rows) == 776
    assert len(studies.search(access="open recipe")) == 236
    assert sum(bool(row["dataset"]) for row in rows) == 532
    assert sum(bool(row.get("raw_count")) for row in rows) == 186
    assert sum(r["reference"] == "Quantitative" for r in rows) == 149
    native_recipes = {d["id"] for d in native.catalog()["datasets"] if any(source["status"] == "supported" for source in d["sources"])}
    assert {"zenodo_ftir_plastics", "potato_manitoba_v3"} <= native_recipes
    for row in rows:
        parsed = urlsplit(row["url"])
        assert parsed.scheme in {"http", "https"} and parsed.hostname and not parsed.username and not parsed.password
        assert row["duplicate_of"] in keys | {""}
        assert row["group"] in keys | {""}
        assert sum(row["axes"].values()) == row["blocks"]
        assert bool(row["dataset"]) == (row["access"] == "Open recipe" or bool(row.get("manifest")))
        if row["dataset"]:
            assert (available(row["dataset"]) or row["dataset"] in native_recipes) == (row["access"] == "Open recipe")
            assert (ROOT / "datasets" / row["dataset"] / "card.json").is_file()
    assert studies.resolve_study("S0688", ROOT) == "lake_sediment_loi"
    assert studies.search("specim huelva", technique="nir")[0]["id"] == "S0002"
    assert any(" + " in row["technique"] for row in studies.search(technique="Raman"))


def test_local_id_and_read_only_lookup(tmp_path):
    row = studies.lookup("s0002")
    row["review"].clear()
    assert studies.lookup("S0002")["review"]
    assert studies.resolve_study("s0002", tmp_path) == "huelva_citrus_leaf_nitrogen"
    descriptor = tmp_path / "catalog/datasets/S0002.yaml"
    descriptor.parent.mkdir(parents=True)
    descriptor.touch()
    assert studies.resolve_study("S0002", tmp_path) == "S0002"
    assert studies.resolve_study("S9999", tmp_path) == "S9999"
    with pytest.raises(KeyError):
        studies.lookup("S9999")


@pytest.mark.parametrize("load", [get, retrieve])
def test_documentary_only_stops_before_download(tmp_path, load):
    with pytest.raises(ValueError, match=r"Embargo .*2027-04-10.*https://dataverse.cirad.fr"):
        load("S0345", root=tmp_path)
    for route in ["Request access", "Withdrawn", "Duplicate"]:
        row = studies.search(access=route)[0]
        with pytest.raises(ValueError, match=route) as exc:
            load(row["id"], root=tmp_path)
        assert row["url"] in str(exc.value)
    assert not list(tmp_path.iterdir())


def test_study_cli():
    runner = CliRunner()
    result = runner.invoke(app, ["study", "S0345"])
    assert result.exit_code == 0 and json.loads(result.stdout)["access"] == "Embargo"
    result = runner.invoke(app, ["study", "--search", "S0002"])
    assert json.loads(result.stdout)[0]["dataset"] == "huelva_citrus_leaf_nitrogen"
    assert runner.invoke(app, ["study", "S9999"]).exit_code == 1


def test_provider_pages_and_unsafe_links(tmp_path):
    row = studies.lookup("S0345")
    assert studies.catalog_entries([], [row])[0]["tier"] == "public_origin"
    row["title"] = "<study>"
    (tmp_path / "catalog").mkdir()
    path = tmp_path / "catalog/studies.json"
    data = {"as_of": "2026-12-25", "fields": 173, "studies": [row], "historical": {}}
    path.write_text(json.dumps(data))
    bank = Catalog(root=tmp_path, schema_version="1", summary={}, datasets=[])
    assert render_studies(bank, tmp_path) == {}
    hub = (tmp_path / "studies.html").read_text()
    assert 'href="study/S0345.html"' in hub and "&lt;study&gt;" in hub
    detail = (tmp_path / "study/S0345.html").read_text()
    assert "2027-04-10" in detail and "dataverse.cirad.fr" in detail and "Evidence review" in detail
    assert "card.json" not in detail and "<study>" not in detail
    row["url"] = "javascript:alert(1)"
    path.write_text(json.dumps(data))
    out = tmp_path / "out"
    out.mkdir()
    with pytest.raises(ValueError, match="Unsafe study locator"):
        render_studies(bank, out)


def test_cards_and_commands(monkeypatch):
    from nirs4all_datasets import card

    assert card("S0345")["access"] == "Embargo"
    assert card("S0004")["study"]["raw_count"]
    assert card("S0265")["modalities"] == ["hyperspectral"]
    opened = []
    monkeypatch.setattr("webbrowser.open", opened.append)
    result = CliRunner().invoke(app, ["access", "S0345", "--open"])
    assert opened == [json.loads(result.stdout)["url"]]
    assert "retrieve S0004 --no-prepare" in CliRunner().invoke(app, ["access", "S0004"]).stdout


@pytest.mark.parametrize("key", ["S0004", "S0696"])
def test_original_files_share_native_verification(monkeypatch, key):
    from nirs4all_datasets import _acquire

    def fake(request, opts):
        assert opts == {"max_total_bytes": 1234}
        assert request["route"]["method"] == "raw_retrieve"
        files = request["route"]["resources"]
        assert all(len(item["sha256"]) == 64 and item["size"] > 0 for item in files)
        return {"ok": True, "resources": files}

    monkeypatch.setattr(_acquire, "retrieve_raw", fake)
    result = retrieve(key, root=ROOT, max_total_bytes=1234, prepare=False, token="unused")
    assert result["kind"] == "raw"
    assert len(result["resources"]) == studies.lookup(key)["raw_count"]
