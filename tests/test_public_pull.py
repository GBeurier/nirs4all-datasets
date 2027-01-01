"""Fresh-install public-origin access, integrity-aware caching, and staging safety."""
from __future__ import annotations

import json
import types
import zipfile
from pathlib import Path
from typing import Any

import pandas as pd
import pytest

from nirs4all_datasets import access, catalog, public_pull
from nirs4all_datasets.public_pull.common import PullContext
from nirs4all_datasets.schema import DatasetDescriptor, Tier


def _descriptor() -> DatasetDescriptor:
    return DatasetDescriptor(id="origin_demo", name="Origin demo", description="An original public table.", tier="public",
                             sources=[{"source_id": "X", "axis_unit": "nm"}], variables=[{"name": "protein", "role": "target", "type": "numeric"}],
                             provenance={"contributor": "Origin"}, governance={"license": "CC-BY-4.0"},
                             origin_sources=[{"kind": "url", "mode": "raw", "access": "open", "locator": "https://origin.example/data.csv"}])


@pytest.mark.parametrize("tier", [Tier.PUBLIC, Tier.PUBLIC_ORIGIN])
def test_get_from_bundled_descriptor_downloads_origin_and_reuses_verified_cache(tmp_path: Path, monkeypatch: Any, tier: Tier) -> None:
    from nirs4all_datasets import _acquire, index

    original = tmp_path / "original.csv"
    original.write_text("observation_id,1100,1200,protein,site\na,0.1,0.2,4.5,field\nb,0.3,0.4,6.5,glasshouse\n")
    desc = _descriptor().model_copy(update={"tier": tier})
    calls = []

    def retrieve(request: dict[str, Any], opts: dict[str, Any]) -> dict[str, Any]:
        calls.append(request)
        assert request["route"]["resources"][0]["selector"]["value"] == "https://origin.example/data.csv"
        return {"ok": True, "resources": [{"path": str(original), "status": "downloaded", "sha256": None, "bytes": original.stat().st_size}]}

    def build(descriptor: DatasetDescriptor, context: PullContext) -> Path:
        frame = pd.read_csv(context.download("https://origin.example/data.csv"))
        return context.write_tables({"X": frame[["observation_id", "1100", "1200"]]}, frame[["observation_id", "protein"]], frame[["observation_id", "site"]])

    monkeypatch.setattr(_acquire, "retrieve_raw", retrieve)
    monkeypatch.setattr(public_pull, "_recipe", lambda _: types.SimpleNamespace(build=build))
    monkeypatch.setattr(index, "load_index", lambda _: {"datasets": {desc.id: {"descriptor": desc.model_dump(mode="json"), "tier": tier.value}}})
    fresh = tmp_path / "no-registry"
    first = access.get(desc.id, root=fresh, cache_dir=tmp_path / "cache")
    assert first.tier is tier
    assert first.x().shape == (2, 2)
    assert first.y()["protein"].tolist() == [4.5, 6.5]
    assert first.metadata()["site"].tolist() == ["field", "glasshouse"]
    second = access.get(desc.id, root=fresh, cache_dir=tmp_path / "cache")
    assert second.x().shape == (2, 2)
    assert len(calls) == 1
    # Corrupted local outputs must trigger reconstruction, never stale-data success.
    source = next((tmp_path / "cache" / "public").rglob("X.parquet"))
    source.write_bytes(b"corrupt")
    assert access.get(desc.id, root=fresh, cache_dir=tmp_path / "cache").x().shape == (2, 2)
    assert len(calls) == 2


@pytest.mark.parametrize("from_checkout", [True, False])
@pytest.mark.parametrize("tier", [Tier.PUBLIC, Tier.PUBLIC_ORIGIN])
def test_original_import_and_registration_work_across_registry_roots(tmp_path: Path, monkeypatch: Any, from_checkout: bool, tier: Tier) -> None:
    import yaml

    from nirs4all_datasets import index
    from nirs4all_datasets.local import register_local
    from nirs4all_datasets.schema import Variable

    desc = _descriptor().model_copy(update={"tier": tier})
    desc.id = "fertigation_dso"  # Real packaged delegate, synthetic tables.
    # Explicit defaults are directives and must survive the bundled index.
    desc.variables = [Variable(name="protein", role="target", type="numeric", decimal_separator=",", thousands_separator=None, missing_values=[], numeric_sentinels=[])]
    checkout, installed = tmp_path / "source", tmp_path / "empty"
    path = checkout / "catalog/datasets" / f"{desc.id}.yaml"
    path.parent.mkdir(parents=True)
    path.write_text(yaml.safe_dump(desc.model_dump(mode="json")))
    bundled = index.index_entry(checkout, desc)
    assert bundled["retrieval"]["routes"][0]["id"] == "public_origin_recipe"
    monkeypatch.setattr(index, "load_index", lambda _: {"datasets": {desc.id: bundled}})
    original = tmp_path / "original.csv"
    original.write_text("observation_id,1100,protein\na,0.1,4.5\nb,0.2,5.5\n")
    cache = tmp_path / "cache"
    calls = []

    def build(descriptor: DatasetDescriptor, context: PullContext) -> Path:
        calls.append(descriptor.id)
        frame = pd.read_csv(context.download("https://origin.example/original.csv"))
        return context.write_tables({"X": frame[["observation_id", "1100"]]}, frame[["observation_id", "protein"]])

    monkeypatch.setattr(public_pull, "_recipe", lambda _: types.SimpleNamespace(build=build))
    start, end = (checkout, installed) if from_checkout else (installed, checkout)
    imported = access.get(desc.id, path=original, root=start, cache_dir=cache)
    assert access.get(desc.id, root=end, cache_dir=cache)._dir == imported._dir
    register_local(desc.id, imported._dir, root=end, cache_dir=cache)
    assert access.get(desc.id, root=start, cache_dir=cache)._dir == imported._dir
    assert calls == [desc.id]


def test_projected_recipe_keeps_derivations_through_absent_intermediates(tmp_path: Path, monkeypatch: Any) -> None:
    from nirs4all_datasets.dataset import NirsDataset
    from nirs4all_datasets.schema import Variable

    desc = _descriptor()
    desc.variables.extend([
        Variable(name="intermediate", derived_from=["protein"]),
        Variable(name="calculation", derived_from=["intermediate"]),
        Variable(name="absent_code", semantic_role="target_copy"),
        Variable(name="decoded", derived_from=["absent_code"]),
        Variable(name="label", semantic_role="target_copy"),
        Variable(name="temperature"),
        Variable(name="scaled_temperature", derived_from=["temperature"]),
        Variable(name="heat_index", derived_from=["scaled_temperature"]),
    ])

    def build(descriptor: DatasetDescriptor, context: PullContext) -> Path:
        frame = pd.DataFrame({"observation_id": ["o1", "o2"], "1100": [0.1, 0.2], "protein": [2, 4], "calculation": [8, 64], "decoded": [1, 2], "label": [2, 4],
                              "temperature": [20, 30], "heat_index": [5, 9]})
        return context.write_tables({"X": frame[["observation_id", "1100"]]}, frame[["observation_id", "protein"]],
                                    frame[["observation_id", "calculation", "decoded", "label", "temperature", "heat_index"]])

    monkeypatch.setattr(public_pull, "_recipe", lambda _: types.SimpleNamespace(build=build))
    directory, runtime = public_pull.pull(desc, cache_dir=tmp_path)
    data = NirsDataset(directory, runtime)
    roles = {v.name: v.semantic_role for v in runtime.variables}
    assert roles["calculation"] == roles["decoded"] == "derived"
    assert roles["label"] == "target_copy"
    assert "intermediate" not in roles and "absent_code" not in roles
    assert desc.variables[2].semantic_role is None
    assert set(data.consumer_views()["passport"]) >= {"calculation", "decoded", "label"}
    assert {"calculation", "decoded", "label"}.isdisjoint(data.curated_metadata())
    # Ordinary context stays usable, but never predicts the variable it derives from.
    assert roles["heat_index"] is None
    assert set(data.consumer_views()["M"]) >= {"temperature", "heat_index"}
    selected = data.consumer_views(targets=["temperature"])
    assert "temperature" in selected["Y"] and "heat_index" not in selected["M"]
    assert "heat_index" in selected["passport"]
    variables = next(source for source in data.to_io_spec()["sources"] if source["id"] == "variables")
    ignored = next(group["select"] for group in variables["columns"] if group["role"] == "ignore")
    assert set(ignored) >= {"calculation", "decoded", "label"}


def test_public_pull_refuses_private_before_download(tmp_path: Path) -> None:
    desc = _descriptor().model_copy(update={"tier": Tier.PRIVATE})
    with pytest.raises(ValueError, match="restricted to public"):
        public_pull.pull(desc, cache_dir=tmp_path)


def test_registered_originals_refuse_old_recipe_until_reimport(tmp_path: Path, monkeypatch: Any) -> None:
    desc = _descriptor()
    monkeypatch.setattr(access, "_read_descriptor", lambda _root, _name: desc)
    original = tmp_path / "original.csv"
    original.write_text("observation_id,1100,protein\na,0.1,4.5\n")
    cache = tmp_path / "cache"
    recipe = tmp_path / "example_recipe.py"

    def build(descriptor: DatasetDescriptor, context: PullContext) -> Path:
        frame = pd.read_csv(context.download("https://origin.example/original.csv"))
        return context.write_tables({"X": frame[["observation_id", "1100"]]}, frame[["observation_id", "protein"]])

    monkeypatch.setattr(public_pull, "_recipe", lambda _: types.SimpleNamespace(build=build, __file__=str(recipe)))
    recipe.write_text("# First revision\n")
    first = access.get(desc.id, root=tmp_path, cache_dir=cache, path=original)
    assert access.get(desc.id, root=tmp_path, cache_dir=cache)._dir == first._dir
    recipe.write_text("# Revised reader\n")
    with pytest.raises(ValueError, match="origin recipe.*changed"):
        access.get(desc.id, root=tmp_path, cache_dir=cache)
    revised = access.get(desc.id, root=tmp_path, cache_dir=cache, path=original)
    assert revised._dir != first._dir
    assert access.get(desc.id, root=tmp_path, cache_dir=cache)._dir == revised._dir


@pytest.mark.parametrize("damaged", ["canonical/sources/X.parquet", "canonical/dataset.json", "manifest.json", "origin-pull.json"])
def test_importing_originals_again_repairs_a_damaged_copy(tmp_path: Path, monkeypatch: Any, damaged: str) -> None:
    desc = _descriptor()
    monkeypatch.setattr(access, "_read_descriptor", lambda _root, _name: desc)
    original = tmp_path / "original.csv"
    original.write_text("observation_id,1100,protein\na,0.1,4.5\n")
    cfg = {"root": tmp_path, "cache_dir": tmp_path / "cache"}

    def build(descriptor: DatasetDescriptor, context: PullContext) -> Path:
        frame = pd.read_csv(context.download("https://origin.example/original.csv"))
        return context.write_tables({"X": frame[["observation_id", "1100"]]}, frame[["observation_id", "protein"]])

    monkeypatch.setattr(public_pull, "_recipe", lambda _: types.SimpleNamespace(build=build))
    first = access.get(desc.id, path=original, **cfg)
    manifest = (first._dir / "manifest.json").read_bytes()
    assert access.get(desc.id, path=original, **cfg)._dir == first._dir
    assert (first._dir / "manifest.json").read_bytes() == manifest  # An intact import is reused.
    (first._dir / damaged).write_bytes(b"broken")
    with pytest.raises(ValueError, match="import the originals again"):
        access.get(desc.id, **cfg)
    repaired = access.get(desc.id, path=original, **cfg)
    assert repaired._dir == first._dir
    assert access.get(desc.id, **cfg).y()["protein"].tolist() == [4.5]


def test_public_recipe_missing_target_cannot_publish_cache(tmp_path: Path, monkeypatch: Any) -> None:
    def build(descriptor: DatasetDescriptor, context: PullContext) -> Path:
        return context.write_tables({"X": pd.DataFrame({"observation_id": ["a"], "1100": [0.1]})})

    monkeypatch.setattr(public_pull, "_recipe", lambda _: types.SimpleNamespace(build=build))
    with pytest.raises(ValueError, match="missing target"):
        public_pull.pull(_descriptor(), cache_dir=tmp_path)
    assert not list(tmp_path.rglob("origin-pull.json"))


def test_archive_cannot_escape_staging(tmp_path: Path) -> None:
    archive = tmp_path / "unsafe.zip"
    with zipfile.ZipFile(archive, "w") as output:
        output.writestr("../../outside.csv", "no")
    context = PullContext("demo", tmp_path / "work", tmp_path / "cache")
    try:
        with pytest.raises(ValueError, match="unsafe archive"):
            context.extract(archive)
    finally:
        context.session.close()
    assert not (tmp_path / "outside.csv").exists()


def test_listing_without_catalog_snapshot_uses_packaged_index(tmp_path: Path, monkeypatch: Any) -> None:
    from nirs4all_datasets import index

    desc = _descriptor()
    monkeypatch.setattr(catalog, "_bundled_catalog_file", lambda name: tmp_path / "package" / name)
    monkeypatch.setattr(index, "load_index", lambda _: {"datasets": {desc.id: {"descriptor": desc.model_dump(mode="json"), "tier": "public"}}})
    assert [x["id"] for x in catalog.search(tmp_path)] == [desc.id]


@pytest.mark.parametrize("damage", ["invalid_json", "empty_files", "omitted_source"])
def test_corrupt_cache_marker_rebuilds(tmp_path: Path, monkeypatch: Any, damage: str) -> None:
    calls = []

    def build(descriptor: DatasetDescriptor, context: PullContext) -> Path:
        calls.append(descriptor.id)
        return context.write_tables(
            {"X": pd.DataFrame({"observation_id": ["a"], "1100": [0.5]})},
            pd.DataFrame({"observation_id": ["a"], "protein": [2.0]}),
        )

    monkeypatch.setattr(public_pull, "_recipe", lambda _: types.SimpleNamespace(build=build))
    dest, _ = public_pull.pull(_descriptor(), cache_dir=tmp_path)
    marker = dest / "origin-pull.json"
    saved = json.loads(marker.read_text())
    if damage == "invalid_json":
        marker.write_text("{")
    else:
        if damage == "empty_files":
            saved["files"] = {}
        else:
            saved["files"].pop("canonical/sources/X.parquet")
        marker.write_text(json.dumps(saved))
    rebuilt, _ = public_pull.pull(_descriptor(), cache_dir=tmp_path)
    assert rebuilt == dest
    assert len(calls) == 2
    assert "canonical/sources/X.parquet" in json.loads(marker.read_text())["files"]


def test_download_budget_counts_new_bytes_across_resources(tmp_path: Path, monkeypatch: Any) -> None:
    from nirs4all_datasets import _acquire

    context = PullContext("demo", tmp_path / "stage", tmp_path / "cache", max_total_bytes=10)
    data = tmp_path / "result.csv"
    data.write_bytes(b"abcd")
    budgets = []

    def retrieve(request, opts):
        budgets.append(opts["max_total_bytes"])
        return {"ok": True, "resources": [{"path": str(data), "status": "downloaded", "bytes": 4}]}

    monkeypatch.setattr(_acquire, "retrieve_raw", retrieve)
    context.download("https://example.org/a.csv")
    context.download("https://example.org/b.csv")
    assert budgets == [10, 6]
    assert context.downloaded_bytes == 8
    class Response:
        def iter_content(self, size):
            return iter([b"x", b"yz"])
    iterator = context.iter_bytes(Response())
    assert next(iterator) == b"x"
    with pytest.raises(ValueError, match="max_total_bytes"):
        next(iterator)
    context.session.close()


def test_guestbook_profile_and_signed_url_do_not_enter_provenance(tmp_path: Path, monkeypatch: Any) -> None:
    from nirs4all_datasets import _acquire

    profile = {"name": "Test Person", "email": "person@example.test", "answers": [{"id": 8, "value": "Research"}]}
    context = PullContext("demo", tmp_path / "stage", tmp_path / "cache", guestbook_response=profile)
    monkeypatch.setattr(context, "get_json", lambda *_a, **_k: {"data": {"nameRequired": True, "emailRequired": True, "customQuestions": [{"id": 8, "question": "purpose", "required": True}]}})
    signed = "https://store.example/data?X-Amz-Credential=secret-credential&X-Amz-Security-Token=secret-token&X-Amz-Signature=secret-signature"

    class Response:
        def raise_for_status(self):
            pass
        def json(self):
            return {"data": {"signedUrl": signed}}

    def post(url, *, params, json, timeout):
        assert json == {"guestbookResponse": profile}
        return Response()

    original = tmp_path / "original.csv"
    original.write_text("data")
    monkeypatch.setattr(context.session, "post", post)
    monkeypatch.setattr(_acquire, "retrieve_raw", lambda *_a, **_k: {"ok": True, "resources": [{"path": str(original), "status": "downloaded", "bytes": 4}]})
    assert context.dataverse_file(42, "original.csv", guestbook_id=7) == original
    provenance = json.dumps(context.downloads)
    assert "person@example.test" not in provenance
    assert "secret-credential" not in provenance and "secret-token" not in provenance and "secret-signature" not in provenance
    assert context.downloads[0]["url"] == "https://dataverse.harvard.edu/api/access/datafile/42?format=original"
    context.session.close()


def test_download_error_removes_url_credentials_and_signed_query(tmp_path: Path, monkeypatch: Any) -> None:
    from nirs4all_datasets import _acquire

    context = PullContext("demo", tmp_path / "stage", tmp_path / "cache")
    signed = "https://user:secretpass@example.org/file?X-Amz-Credential=key123&X-Amz-Security-Token=token123&X-Amz-Signature=sig123#fragment"
    monkeypatch.setattr(_acquire, "retrieve_raw", lambda *_a, **_k: {"ok": False, "resources": [{"status": "failed", "reason": f"request failed for {signed}"}]})
    with pytest.raises(RuntimeError) as error:
        context.download(signed)
    message = str(error.value)
    for secret in ("secretpass", "key123", "token123", "sig123", "fragment"):
        assert secret not in message
    context.session.close()


def test_downloads_of_same_origin_are_serialized(tmp_path: Path, monkeypatch: Any) -> None:
    import concurrent.futures
    import threading
    import time

    from nirs4all_datasets import _acquire

    data = tmp_path / "file.csv"
    data.write_bytes(b"a")
    lock = threading.Lock()
    active = 0
    peak = 0

    def retrieve(request, opts):
        nonlocal active, peak
        with lock:
            active += 1
            peak = max(peak, active)
        time.sleep(0.05)
        with lock:
            active -= 1
        return {"ok": True, "resources": [{"path": str(data), "status": "cached_unverified", "bytes": 1}]}

    monkeypatch.setattr(_acquire, "retrieve_raw", retrieve)
    contexts = [PullContext("demo", tmp_path / f"stage-{i}", tmp_path / "cache") for i in range(2)]
    try:
        with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
            paths = list(pool.map(lambda ctx: ctx.download("https://example.test/data.csv"), contexts))
        assert paths == [data, data]
        assert peak == 1
    finally:
        for context in contexts:
            context.session.close()


def test_concurrent_pulls_share_one_build(tmp_path: Path, monkeypatch: Any) -> None:
    import concurrent.futures
    import time

    builds = []

    def build(descriptor: DatasetDescriptor, context: PullContext) -> Path:
        builds.append(descriptor.id)
        time.sleep(0.05)
        return context.write_tables(
            {"X": pd.DataFrame({"observation_id": ["a"], "1100": [0.5]})},
            pd.DataFrame({"observation_id": ["a"], "protein": [2.0]}),
        )

    monkeypatch.setattr(public_pull, "_recipe", lambda _: types.SimpleNamespace(build=build))
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        results = list(pool.map(lambda _: public_pull.pull(_descriptor(), cache_dir=tmp_path), range(2)))
    assert len(builds) == 1
    assert results[0][0] == results[1][0]


def _local_canonical(root: Path, descriptor: DatasetDescriptor, *, spectrum: float, target: float, with_manifest: bool = True, stale: bool = False) -> Path:
    from nirs4all_datasets.canonical import build_canonical
    from nirs4all_datasets.manifest import processing_hash, write_manifest
    from nirs4all_datasets.schema import Manifest

    leaf = root / "fixture-leaf"
    leaf.mkdir(parents=True, exist_ok=True)
    pd.DataFrame({"observation_id": ["sample-1"], "1100": [spectrum]}).to_csv(leaf / "X.csv", sep=";", index=False)
    pd.DataFrame({"observation_id": ["sample-1"], "protein": [target]}).to_csv(leaf / "Y.csv", sep=";", index=False)
    directory = root / "datasets" / descriptor.id
    result = build_canonical(leaf, descriptor, directory)
    assert result.config["variables"]["path"] == "canonical/variables.parquet"
    if with_manifest:
        manifest = Manifest(dataset_id=descriptor.id, processing_hash="0" * 64 if stale else processing_hash(descriptor), converter_name="test", converter_version="1")
        write_manifest(manifest, directory / "manifest.json")
    return directory


def test_public_local_current_manifest_and_targets_load_without_recipe(tmp_path: Path, monkeypatch: Any) -> None:
    desc = _descriptor()
    directory = _local_canonical(tmp_path, desc, spectrum=0.25, target=4.5)
    monkeypatch.setattr(access, "_read_descriptor", lambda _root, _name: desc)
    monkeypatch.setattr(public_pull, "available", lambda _id: True)
    monkeypatch.setattr(public_pull, "pull", lambda *_a, **_k: (_ for _ in ()).throw(AssertionError("unexpected public origin pull")))
    dataset = access.get(desc.id, root=tmp_path, cache_dir=tmp_path / "cache")
    assert dataset._dir == directory
    assert dataset.x()[0, 0] == pytest.approx(0.25)
    assert dataset.y()["protein"].tolist() == [4.5]


@pytest.mark.parametrize("invalid", ["manifest_missing", "manifest_stale", "target_missing", "variables_missing", "manifest_and_variables_missing", "source_missing", "manifest_invalid", "variables_corrupt"])
def test_public_local_invalid_cache_uses_recipe(tmp_path: Path, monkeypatch: Any, invalid: str) -> None:
    desc = _descriptor()
    local = _local_canonical(tmp_path, desc, spectrum=0.25, target=4.5, with_manifest=invalid not in {"manifest_missing", "manifest_and_variables_missing"}, stale=invalid == "manifest_stale")
    if invalid == "target_missing":
        variables = local / "canonical" / "variables.parquet"
        frame = pd.read_parquet(variables).drop(columns="protein")
        frame.to_parquet(variables)
    if invalid == "manifest_invalid":
        (local / "manifest.json").write_text("{")
    if invalid == "variables_corrupt":
        (local / "canonical" / "variables.parquet").write_bytes(b"broken")
    if invalid in {"variables_missing", "manifest_and_variables_missing"}:
        (local / "canonical" / "variables.parquet").unlink()
    if invalid == "source_missing":
        (local / "canonical" / "sources" / "X.parquet").unlink()
    remote = _local_canonical(tmp_path / "prepared", desc, spectrum=0.75, target=8.5, with_manifest=False)
    calls = []

    def pull(descriptor: DatasetDescriptor, **kwargs: Any) -> tuple[Path, DatasetDescriptor]:
        calls.append(descriptor.id)
        return remote, descriptor

    monkeypatch.setattr(access, "_read_descriptor", lambda _root, _name: desc)
    monkeypatch.setattr(public_pull, "available", lambda _id: True)
    monkeypatch.setattr(public_pull, "pull", pull)
    dataset = access.get(desc.id, root=tmp_path, cache_dir=tmp_path / "cache")
    assert calls == [desc.id]
    assert dataset._dir == remote
    assert dataset.x()[0, 0] == pytest.approx(0.75)
    assert dataset.y()["protein"].tolist() == [8.5]


def test_study_and_installed_recipe_share_cache_key(tmp_path: Path, monkeypatch: Any) -> None:
    from nirs4all_datasets import index

    root = Path(__file__).resolve().parents[1]
    name = "fertigation_dso"
    bundled = index.load_index(root)["datasets"][name]
    monkeypatch.setattr(index, "load_index", lambda _: {"datasets": {name: bundled}})
    requests = []

    def capture(descriptor: DatasetDescriptor, **kwargs: Any) -> None:
        requests.append(descriptor.model_dump_json())
        raise RuntimeError("before acquisition")

    monkeypatch.setattr(public_pull, "pull", capture)
    for source in (root, tmp_path):
        with pytest.raises(RuntimeError, match="before acquisition"):
            access.get(name, root=source)
    assert requests[0] == requests[1]
    assert requests[0].count('"id":"public_origin_recipe"') == 1
