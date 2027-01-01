"""End-to-end enforcement of the anonymized tier: no original name/text leaks through any public path.

Guards the fix for the Codex NO-GO — anonymization is TIER-DRIVEN (automatic), not an opt-in flag, so an
anonymized dataset cannot leak through the tracked card artifacts, the catalog index, or the plugin API.
"""
from __future__ import annotations

import json
from pathlib import Path
from typing import Any

import pytest

from nirs4all_datasets import schema as s

_T = "MoistureSecret"  # a numeric target name that must never appear in any public artifact
_M = "ProvenanceSecret"  # a metadata name that must never leak
_NAME = "SecretGrassDataset"
_DESC = "Top secret grass description that must not leak."
_DOMAIN = "SecretDomainX"  # the domain reveals what the dataset is -> must be masked too
_SECRETS = (_T, _M, _NAME, _DESC, _DOMAIN, "secretword")


def _anon_dataset(canonical_dataset: Any) -> tuple[Path, s.DatasetDescriptor]:
    dataset_dir, descriptor = canonical_dataset("ds_secret", targets={_T: "numeric"}, extra_meta=(_M,), sample_of={"o1": "s1", "o2": "s2"})
    anon = descriptor.model_copy(update={"tier": s.Tier.ANONYMIZED, "name": _NAME, "description": _DESC, "keywords": ["secretword"], "domain": _DOMAIN})
    return dataset_dir, anon


def test_qualify_writes_anonymized_tracked_artifacts(tmp_path: Path, canonical_dataset: Any) -> None:
    pytest.importorskip("pyarrow")
    from nirs4all_datasets.qualify.profile import qualify

    dataset_dir, anon = _anon_dataset(canonical_dataset)
    card = qualify(dataset_dir, anon)
    blob = json.dumps(card)
    for path in ("card.json", "card.md", "croissant.json"):
        blob += (dataset_dir / path).read_text(encoding="utf-8")
    for secret in _SECRETS:
        assert secret not in blob, f"{secret!r} leaked into a tracked artifact"
    assert all(v["name"].startswith("var_") for v in card["variables"])  # masked names


def test_catalog_entry_masks_anonymized(tmp_path: Path, canonical_dataset: Any) -> None:
    pytest.importorskip("pyarrow")
    from nirs4all_datasets.catalog import catalog_entry
    from nirs4all_datasets.qualify.profile import qualify

    dataset_dir, anon = _anon_dataset(canonical_dataset)
    qualify(dataset_dir, anon)
    entry = catalog_entry(tmp_path, anon)
    assert _T not in entry["targets"] and all(t.startswith("var_") for t in entry["targets"])
    assert entry["name"] != _NAME and _NAME not in json.dumps(entry)
    assert entry["n_targets"] == 1  # the count is preserved, only the name is masked


def test_anonymized_outputs_hide_origin_links_and_source_details(tmp_path: Path, canonical_dataset: Any) -> None:
    from nirs4all_datasets.catalog import catalog_entry
    from nirs4all_datasets.dataset import NirsDataset
    from nirs4all_datasets.index import index_entry
    from nirs4all_datasets.qualify.profile import qualify

    directory, descriptor = _anon_dataset(canonical_dataset)
    url = "https://example.org/SecretLab/assays"
    descriptor.origin_sources = [s.OriginSource(kind="url", locator=url)]
    descriptor.publications = [s.PublicationRef(doi="10.1234/secretpaper", authors=["SecretLab"])]
    descriptor.retrieval.routes = [s.RetrievalRoute(id="source", locator=url)]
    descriptor.sources[0].name = "SecretLab"
    descriptor.provenance.warnings.append("SecretLab collection")
    descriptor.governance.owner_steward = "SecretLab"
    descriptor.reproducibility = {"source": url}
    original = descriptor.model_dump_json()
    card = qualify(directory, descriptor, compute_assets=False, compute_pca=False)
    assert card["provenance"]["origin_sources"] == []
    dataset = NirsDataset(directory, descriptor)
    assert dataset.descriptor.retrieval.routes == []
    outputs = [
        dataset.descriptor.model_dump_json(), json.dumps(index_entry(tmp_path, descriptor)),
        json.dumps(catalog_entry(tmp_path, descriptor, health={"origins": [{"locator": url}]})),
        *((directory / file).read_text() for file in ("card.json", "card.md", "croissant.json")),
    ]
    for output in outputs:
        assert "SecretLab" not in output and "secretpaper" not in output
    assert descriptor.model_dump_json() == original


def test_anonymized_consumer_preserves_inferred_roles(canonical_dataset: Any) -> None:
    import pandas as pd

    from nirs4all_datasets.dataset import NirsDataset

    directory, descriptor = canonical_dataset("opaque", targets={"protein": "numeric"})
    descriptor.variables = [
        s.Variable(name="protein", role="target"),
        s.Variable(name="plot_id"),
        s.Variable(name="source_file", type="categorical"),
        s.Variable(name="license", type="categorical"),
        s.Variable(name="temperature"),
    ]
    path = directory / "canonical/variables.parquet"
    values = pd.read_parquet(path)
    values["plot_id"], values["temperature"] = [5, 6], [21, 22]
    values["source_file"], values["license"] = ["LabA.csv", "LabB.csv"], ["LabA", "LabB"]
    values.to_parquet(path, index=False)
    descriptor.tier = s.Tier.ANONYMIZED
    dataset = NirsDataset(directory, descriptor)
    views = dataset.consumer_views()
    assert list(views["M"]) == ["sample_id", "var_005"]
    assert list(views["structure"]) == ["sample_id", "var_002"]
    assert list(views["structure"]["var_002"]) == [5, 6]
    assert list(views["passport"]) == ["sample_id", "var_003", "var_004"]
    assert views["original"][["var_003", "var_004"]].isna().all().all()
    bridge = dataset._io_variables_spec("X")
    assert next(item["select"] for item in bridge["columns"] if item["role"] == "ignore") == ["var_003", "var_004"]
    assert descriptor.variables[1].semantic_role is None


def test_anonymized_cache_withholds_passport_fields_and_renamed_sources(tmp_path: Path, canonical_dataset: Any) -> None:
    import pandas as pd

    from nirs4all_datasets.dataset import NirsDataset
    from nirs4all_datasets.standard_export import export_standard

    directory, descriptor = canonical_dataset("opaque", targets={"protein": "numeric"})
    descriptor.variables.extend([
        s.Variable(name="source_script_reference", type="categorical"),
        s.Variable(name="Collection Name", type="categorical", semantic_role="experimental_context"),
        s.Variable(name="alias", original_name="datasetCode", type="categorical", semantic_role="experimental_context"),
        s.Variable(name="source_temperature", type="numeric"),
    ])
    for table in ("variables", "observations"):
        path = directory / f"canonical/{table}.parquet"
        variables = pd.read_parquet(path)
        for column in ("source_script_reference", "Collection Name", "alias"):
            variables[column] = ["SecretLab/a.py", "SecretLab/b.py"]
        variables["source_temperature"] = [20, 21]
        variables.to_parquet(path, index=False)
    descriptor.tier = s.Tier.ANONYMIZED
    dataset = NirsDataset(directory, descriptor)
    views = dataset.consumer_views()
    withheld = ["var_002", "var_003", "var_004"]
    assert list(views["passport"]) == ["sample_id", *withheld]
    assert list(views["M"]) == ["sample_id", "var_005"]
    root = export_standard(dataset, tmp_path / "export")
    for frame in (dataset.metadata(), dataset.observation_variables(), views["original"], pd.read_csv(root / "variables.csv"), pd.read_csv(root / "observations.csv")):
        assert frame[withheld].isna().all().all()
        assert frame["var_005"].tolist() == [20, 21]


def test_anonymized_consumer_excludes_dependencies_on_source_aliases(tmp_path: Path, canonical_dataset: Any) -> None:
    import pandas as pd

    from nirs4all_datasets.dataset import NirsDataset
    from nirs4all_datasets.standard_export import export_standard

    directory, descriptor = canonical_dataset("opaque", targets={"protein": "numeric"}, extra_meta=("encoded", "copy", "context"))
    descriptor.variables = [
        s.Variable(name="protein", original_name="assay", role="target"),
        s.Variable(name="encoded", derived_from=["assay"]),
        s.Variable(name="copy", equivalent_to="assay"),
        s.Variable(name="context"),
        s.Variable(name="proxy", derived_from=["copy"]),
        s.Variable(name="unlinked", semantic_role="target_copy"),
        s.Variable(name="derived", semantic_role="derived", type="categorical"),
    ]
    for table in ("variables", "observations"):
        path = directory / f"canonical/{table}.parquet"
        variables = pd.read_parquet(path)
        variables["encoded"], variables["copy"], variables["context"] = [2, 3], [1, 1.5], [20, 21]
        variables["proxy"], variables["unlinked"] = [100, 150], [1, 1.5]
        variables["derived"] = pd.Categorical(["protein_1", "protein_1.5"])
        variables["assay"] = variables["protein"]  # An old cache can still contain the undeclared raw alias.
        variables.to_parquet(path, index=False)
    descriptor.tier = s.Tier.ANONYMIZED
    dataset = NirsDataset(directory, descriptor)
    views = dataset.consumer_views()
    assert list(views["M"]) == ["sample_id", "var_004"]
    withheld = ["var_002", "var_003", "var_005", "var_006", "var_007"]
    assert list(views["passport"]) == ["sample_id", *withheld]
    assert "assay" not in dataset.descriptor.model_dump_json()
    assert list(dataset.y()["var_001"]) == [-1, 1]
    assert dataset.metadata("copy")["var_003"].isna().all()
    assert not isinstance(dataset.metadata()["var_007"].dtype, pd.CategoricalDtype)
    assert dataset.metadata("assay")["var_008"].isna().all()
    root = export_standard(dataset, tmp_path / "export")
    for frame in (dataset.metadata(), dataset.observation_variables(), views["original"], pd.read_csv(root / "variables.csv"), pd.read_csv(root / "observations.csv")):
        assert frame[withheld].isna().all().all()
        assert list(frame["var_004"]) == [20, 21]
    assert list(pd.read_parquet(directory / "canonical/variables.parquet")["copy"]) == [1, 1.5]


def test_nirsdataset_public_surface_no_leak(tmp_path: Path, canonical_dataset: Any) -> None:
    pytest.importorskip("pyarrow")
    from nirs4all_datasets.dataset import NirsDataset
    from nirs4all_datasets.qualify.profile import qualify

    dataset_dir, anon = _anon_dataset(canonical_dataset)
    qualify(dataset_dir, anon)
    nd = NirsDataset(dataset_dir, anon)
    assert all(v.name.startswith("var_") for v in nd.variables())
    assert all(v.name.startswith("var_") for v in nd.descriptor.variables)
    assert nd.descriptor.name != _NAME and nd.descriptor.domain is None
    leak_surface = json.dumps(nd.card()) + json.dumps([v.name for v in nd.variables()]) + json.dumps(nd.descriptor.model_dump(mode="json"))
    for secret in _SECRETS:
        assert secret not in leak_surface
    y = nd.y()  # numeric target z-scored + column masked
    assert y is not None and all(c == "sample_id" or c.startswith("var_") for c in y.columns)


def test_to_io_spec_refuses_unmasked_anonymized_variables(canonical_dataset: Any) -> None:
    pq = pytest.importorskip("pyarrow.parquet")
    from nirs4all_datasets.dataset import NirsDataset

    dataset_dir, anon = _anon_dataset(canonical_dataset)
    columns = pq.read_schema(dataset_dir / "canonical" / "variables.parquet").names
    assert _T in columns and _M in columns  # canonical bytes are still the real, unmasked source of truth

    with pytest.raises(RuntimeError, match="unmasked canonical variables\\.parquet"):
        NirsDataset(dataset_dir, anon).to_io_spec()


def test_public_tier_is_unchanged(tmp_path: Path, canonical_dataset: Any) -> None:
    """The enforcement is anonymized-only: a public dataset keeps its real names everywhere."""
    pytest.importorskip("pyarrow")
    from nirs4all_datasets.dataset import NirsDataset
    from nirs4all_datasets.qualify.profile import qualify

    dataset_dir, descriptor = canonical_dataset("ds_open", targets={"Moisture": "numeric"}, sample_of={"o1": "s1", "o2": "s2"})
    pub = descriptor.model_copy(update={"tier": s.Tier.PUBLIC})
    card = qualify(dataset_dir, pub)
    assert any(v["name"] == "Moisture" for v in card["variables"])
    assert any(v.name == "Moisture" for v in NirsDataset(dataset_dir, pub).variables())
