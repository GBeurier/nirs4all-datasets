"""User-facing retrieval helper."""
from __future__ import annotations

import json
from pathlib import Path

import pytest

from nirs4all_datasets.retrieval import retrieve


def _write_index(root, entry):
    path = root / "catalog" / "index.json"
    path.parent.mkdir(parents=True)
    path.write_text(
        json.dumps({"schema": "1.0", "n_datasets": 1, "datasets": {"demo": entry}}),
        encoding="utf-8",
    )


def test_retrieve_uses_first_open_raw_route(tmp_path, monkeypatch):
    route = {
        "id": "raw",
        "priority": 100,
        "method": "raw_retrieve",
        "provider": "url",
        "access": "open",
        "locator": "https://example.test/raw.csv",
        "resources": [{"id": "raw", "selector": {"kind": "direct_url", "value": "https://example.test/raw.csv"}}],
    }
    entry = {
        "tier": "public",
        "dataverse": {"instance": "https://dv.example", "doi": None, "dataset_version": None},
        "files": [],
        "origins": [],
        "retrieval": {"status": "raw_reproducible", "routes": [route]},
        "descriptor": {"id": "demo"},
    }
    _write_index(tmp_path, entry)

    from nirs4all_datasets import _acquire

    monkeypatch.setattr(_acquire, "resolve", lambda index, dataset_id: {"id": dataset_id, "doi": None, **index["datasets"][dataset_id]})

    def fake_retrieve_raw(request, opts):
        assert request == {"dataset_id": "demo", "route": route}
        assert opts["cache_dir"] == str(tmp_path / "cache")
        return {"dir": "/cache/demo/raw", "ok": True, "verified": False, "route_id": "raw", "resources": []}

    def fake_prepare_raw(request, opts):
        assert request == {"dataset_id": "demo", "route": route}
        assert opts["cache_dir"] == str(tmp_path / "cache")
        return {"dir": "/cache/demo/raw/prepared", "ok": True, "route_id": "raw", "resources": []}

    monkeypatch.setattr(_acquire, "retrieve_raw", fake_retrieve_raw)
    monkeypatch.setattr(_acquire, "prepare_raw", fake_prepare_raw)
    result = retrieve("demo", root=tmp_path, cache_dir=tmp_path / "cache")

    assert result["dataset_id"] == "demo"
    assert result["kind"] == "raw"
    assert result["ok"] is True
    assert result["preparation"]["ok"] is True


@pytest.mark.parametrize("slug", ["afsis2", "jovic", "lucas", "lucas_woodwell", "neospectra"])
def test_ossl_direct_inventory_uses_one_route_for_all_three_files(tmp_path, monkeypatch, slug):
    from nirs4all_datasets import _acquire, get, index
    from nirs4all_datasets.access import _read_descriptor

    name = f"ossl_{slug}_soil_all_y"
    descriptor = _read_descriptor(Path(__file__).resolve().parents[1], name)
    entry = index.index_entry(tmp_path, descriptor)
    monkeypatch.setattr(index, "load_index", lambda root: {"datasets": {name: entry}})
    monkeypatch.setattr(_acquire, "resolve", lambda *_: entry)
    expected = {origin.locator for origin in descriptor.origin_sources if origin.kind.value == "url"}
    assert len(expected) == 3

    def download(request, opts):
        resources = request["route"]["resources"]
        assert {file["selector"]["value"] for file in resources} == expected
        assert all(file["required"] for file in resources)
        assert len({file["id"] for file in resources}) == len(resources) == 3
        return {"ok": True, "resources": [{"path": str(tmp_path / file["file_name"])} for file in resources]}

    monkeypatch.setattr(_acquire, "retrieve_raw", download)
    result = retrieve(name, root=tmp_path, prepare=False)
    assert result["unselected_routes"] == []
    assert {path.name for path in get(name, root=tmp_path, output="raw")} == {url.rsplit("/", 1)[-1] for url in expected}

    # Changing a known origin into an arbitrary URL must leave independent routes.
    descriptor.origin_sources[0].locator = "https://example.test/alternative.csv"
    assert len(index.index_entry(tmp_path, descriptor)["retrieval"]["routes"]) == 3


def test_cirad_dois_are_separate_and_the_other_route_is_reported(tmp_path, monkeypatch):
    from nirs4all_datasets import _acquire, get, index
    from nirs4all_datasets.access import _read_descriptor

    name = "cirad_madagascar_organic_resources_asd_visnir"
    entry = index.index_entry(tmp_path, _read_descriptor(Path(__file__).resolve().parents[1], name))
    monkeypatch.setattr(index, "load_index", lambda root: {"datasets": {name: entry}})
    monkeypatch.setattr(_acquire, "resolve", lambda *_: entry)
    selected = []

    def download(request, opts):
        selected.append(request["route"]["locator"])
        return {"ok": True, "resources": [{"path": str(tmp_path / "example.csv")}]}

    monkeypatch.setattr(_acquire, "retrieve_raw", download)
    result = retrieve(name, root=tmp_path, prepare=False)
    assert selected == ["10.18167/DVN1/SZSTBD"]
    assert result["unselected_routes"] == [{"id": "origin_002", "provider": "dataverse", "locator": "10.18167/DVN1/YRMQ52"}]
    other = retrieve(name, root=tmp_path, route_id="origin_002", prepare=False)
    assert selected[-1] == "10.18167/DVN1/YRMQ52"
    assert other["unselected_routes"][0]["id"] == "origin_001"
    with pytest.warns(UserWarning, match="origin_002"):
        assert get(name, root=tmp_path, output="raw") == (tmp_path / "example.csv",)


def test_retrieve_token_pending_without_dataverse_doi_is_actionable(tmp_path, monkeypatch):
    entry = {
        "tier": "private",
        "dataverse": {"instance": "https://dv.example", "doi": None, "dataset_version": None},
        "files": [],
        "origins": [],
        "retrieval": {"status": "token_required", "routes": [], "blockers": ["upload pending"]},
        "descriptor": {"id": "demo"},
    }
    _write_index(tmp_path, entry)

    from nirs4all_datasets import _acquire

    monkeypatch.setattr(_acquire, "resolve", lambda index, dataset_id: {"id": dataset_id, "doi": None, **index["datasets"][dataset_id]})

    with pytest.raises(RuntimeError, match="server_url=.*token_file="):
        retrieve("demo", root=tmp_path)


@pytest.mark.parametrize("tier", ["private", "public_origin"])
def test_manual_route_is_never_passed_to_downloader(tmp_path, monkeypatch, tier):
    from nirs4all_datasets import _acquire
    from nirs4all_datasets.access import access_guidance

    page = "https://example.test/request"
    route = {"id": "request", "access": "manual", "method": "manual", "locator": page, "automated_download_allowed": False}
    entry = {"tier": tier, "retrieval": {"status": "manual_only", "routes": [route]}}
    _write_index(tmp_path, entry)
    monkeypatch.setattr(_acquire, "resolve", lambda *_: entry)
    monkeypatch.setattr(_acquire, "retrieve_raw", lambda *_: pytest.fail("manual route cannot download"))
    for route_id in (None, "request"):
        with pytest.raises(ValueError) as error:
            retrieve("demo", root=tmp_path, route_id=route_id)
        assert page in str(error.value)
        assert ("server_url" in str(error.value)) == (tier == "private")
    assert page not in access_guidance("demo", "anonymized", [route], [route])
    assert "secret" not in access_guidance("demo", "private", [{"locator": "https://user:secret@example.test"}], [])


def test_explicit_canonical_route_keeps_dataverse_credential_on_canonical_path(tmp_path, monkeypatch):
    from nirs4all_datasets import _acquire

    route = {"id": "canonical", "method": "canonical_fetch", "access": "token"}
    entry = {"tier": "private", "doi": "10.1234/abc", "retrieval": {"routes": [route]}}
    _write_index(tmp_path, entry)
    monkeypatch.setattr(_acquire, "resolve", lambda *_: entry)
    monkeypatch.setattr(_acquire, "retrieve_raw", lambda *_: pytest.fail("canonical route cannot request raw files"))

    def fetch(contract, opts):
        assert contract == entry and opts["token"] == "dataverse-test"
        return {"ok": True}

    monkeypatch.setattr(_acquire, "fetch", fetch)
    result = retrieve("demo", root=tmp_path, route_id="canonical", token="dataverse-test")
    assert result["kind"] == "canonical"
