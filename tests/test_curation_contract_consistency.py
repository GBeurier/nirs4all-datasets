"""Keep declared variable contracts consistent across canonical and curated accessors."""
from __future__ import annotations

import json
from pathlib import Path

import pandas as pd
import pytest
from conftest import make_v2_leaf

from nirs4all_datasets.bootstrap import build_descriptor_from_card
from nirs4all_datasets.canonical import build_canonical
from nirs4all_datasets.curation import consumer_views, curate_bundle
from nirs4all_datasets.dataset import NirsDataset
from nirs4all_datasets.schema import Variable


def test_camel_target_encodings_remain_inspectable_outside_predictive_views() -> None:
    from nirs4all_datasets.access import _read_descriptor

    descriptor = _read_descriptor(Path(__file__).resolve().parents[1], "camel_meat_adulteration_atr")
    frame = pd.DataFrame({"sample_id": ["s1", "s2"], "class_label": ["a", "b"], "ratio": [0.2, 0.3],
                          "adulterant": ["a", "b"], "class_id": ["1", "2"], "file_name": ["a20.csv", "b30.csv"]})
    views = consumer_views(frame, descriptor)
    assert list(views["M"]) == ["sample_id"]
    assert set(views["Y"]) == {"sample_id", "class_label", "ratio"}
    pd.testing.assert_frame_equal(views["original"], frame)


def test_declared_missing_tokens_sentinels_and_name_apply_to_both_views(tmp_path: Path) -> None:
    leaf = make_v2_leaf(tmp_path / "contract", targets={"Original concentration": "numeric"}, block_obs={"X": [f"o{i}" for i in range(5)]})
    target = pd.read_csv(leaf / "Y.csv", sep=";")
    target["Original concentration"] = ["-999", "ND", "1.5", "2.5", "3.5"]
    target.to_csv(leaf / "Y.csv", sep=";", index=False)
    descriptor, _ = build_descriptor_from_card(leaf)
    descriptor.variables = [Variable(name="Assay concentration", original_name="Original concentration", type="numeric", role="target", decimal_separator=".", missing_values=["ND"], numeric_sentinels=[-999])]
    out = tmp_path / "out"
    build_canonical(leaf, descriptor, out)
    canonical = pd.read_parquet(out / "canonical/variables.parquet")
    curated = pd.read_parquet(out / "canonical/curation/Y.parquet")
    assert canonical["Assay concentration"].isna().tolist() == [True, True, False, False, False]
    pd.testing.assert_series_equal(canonical["Assay concentration"], curated["Assay concentration"], check_dtype=False)
    original = pd.read_parquet(out / "canonical/curation/original_Y.parquet")
    assert original["Original concentration"].tolist() == ["-999", "ND", "1.5", "2.5", "3.5"]
    report = json.loads((out / "canonical/curation/mapping.json").read_text())
    field = next(row for row in report["mapping"] if row["original_name"] == "Original concentration")
    assert field["canonical_name"] == "Assay concentration"
    assert field["stats"]["n_missing"] == 2
    assert field["stats"]["min"] == 1.5


@pytest.mark.parametrize("reverse", [False, True])
def test_target_descendants_are_excluded_independently_of_descriptor_order(tmp_path: Path, reverse: bool) -> None:
    leaf = make_v2_leaf(tmp_path / "dependencies", targets={"response": "numeric"})
    descriptor, _ = build_descriptor_from_card(leaf)
    variables = [
        Variable(name="first", derived_from=["response"]),
        Variable(name="second", derived_from=["first"]),
        Variable(name="third", equivalent_to="second"),
        Variable(name="unrelated", derived_from=["instrument_temperature"]),
    ]
    descriptor.variables.extend(reversed(variables) if reverse else variables)
    frame = pd.DataFrame({"sample_id": ["s1", "s2"], "response": [1, 2], "first": [2, 4], "second": [3, 5], "third": [3, 5], "unrelated": [20, 21]})
    views = consumer_views(frame, descriptor)
    assert list(views["M"]) == ["sample_id", "unrelated"]
    excluded = {row["name"] for row in views["decisions"] if row["reason"] == "target_copy_or_declared_derivation"}
    assert excluded == {"first", "second", "third"}
    pd.testing.assert_frame_equal(views["original"], frame)


def test_static_curated_metadata_also_excludes_indirect_target_derivations(tmp_path: Path) -> None:
    leaf = make_v2_leaf(tmp_path / "derived", targets={"response": "numeric"}, extra_meta=["first", "second", "temperature"])
    metadata = pd.read_csv(leaf / "M.csv", sep=";")
    metadata["first"], metadata["second"], metadata["temperature"] = [2, 4], [3, 5], [20, 21]
    metadata.to_csv(leaf / "M.csv", sep=";", index=False)
    descriptor, _ = build_descriptor_from_card(leaf)
    for variable in descriptor.variables:
        if variable.name == "first":
            variable.derived_from = ["response"]
        elif variable.name == "second":
            variable.derived_from = ["first"]
    out = tmp_path / "out"
    build_canonical(leaf, descriptor, out)
    columns = pd.read_parquet(out / "canonical/curation/M.parquet").columns
    assert "first" not in columns and "second" not in columns
    assert "temperature" in columns

    def variable_roles() -> dict[str, list[str]]:
        spec = NirsDataset(out, descriptor).to_io_spec()
        variables = next(source for source in spec["sources"] if source["id"] == "variables")
        return {group["role"]: group["select"] for group in variables["columns"]}

    roles = variable_roles()
    assert {"first", "second"} <= set(roles["ignore"])
    assert "temperature" in roles["metadata"] and roles["targets"] == ["response"]
    # A cache built before a derivation was declared must follow the current descriptor.
    next(variable for variable in descriptor.variables if variable.name == "temperature").derived_from = ["second"]
    assert "temperature" not in NirsDataset(out, descriptor).curated_metadata()
    assert "temperature" in variable_roles()["ignore"]


def test_dependency_cycles_terminate_without_excluding_unrelated_columns(tmp_path: Path) -> None:
    leaf = make_v2_leaf(tmp_path / "cycles", targets={"response": "numeric"})
    descriptor, _ = build_descriptor_from_card(leaf)
    descriptor.variables.extend([Variable(name="a", derived_from=["b"]), Variable(name="b", derived_from=["a"])])
    frame = pd.DataFrame({"response": [1, 2], "a": [3, 4], "b": [5, 6]})
    assert list(consumer_views(frame, descriptor)["M"]) == ["a", "b"]


def test_equivalent_response_is_excluded_when_declared_from_the_target_side(tmp_path: Path) -> None:
    leaf = make_v2_leaf(tmp_path / "equivalent", targets={"response": "numeric"})
    descriptor, _ = build_descriptor_from_card(leaf)
    descriptor.variables[0].equivalent_to = "raw_code"
    descriptor.variables.extend([Variable(name="raw_code"), Variable(name="encoded", derived_from=["raw_code"])])
    frame = pd.DataFrame({"response": [1, 2], "raw_code": [1, 2], "encoded": [10, 20]})
    views = consumer_views(frame, descriptor)
    assert list(views["M"]) == []


def test_homonymous_original_metadata_does_not_rename_or_taint_target(tmp_path: Path) -> None:
    leaf = make_v2_leaf(tmp_path / "homonyms", targets={"treatment": "categorical"}, extra_meta=["treatment"])
    (leaf / "Y.csv").write_text("observation_id;treatment\no1;0\no2;1\n")
    metadata = pd.read_csv(leaf / "M.csv", sep=";")
    metadata["treatment"] = ["control", "treated"]
    metadata.to_csv(leaf / "M.csv", sep=";", index=False)
    descriptor, _ = build_descriptor_from_card(leaf)
    for variable in descriptor.variables:
        if variable.name == "metadata_treatment":
            variable.original_name = "treatment"
    out = tmp_path / "out"
    build_canonical(leaf, descriptor, out)
    target = pd.read_parquet(out / "canonical/curation/Y.parquet")
    context = pd.read_parquet(out / "canonical/curation/M.parquet")
    assert target["treatment"].tolist() == ["0", "1"]
    assert context["metadata_treatment"].tolist() == ["control", "treated"]


def test_consumer_dependency_name_wins_over_homonymous_source_alias(tmp_path: Path) -> None:
    leaf = make_v2_leaf(tmp_path / "alias", targets={"response": "numeric"})
    descriptor, _ = build_descriptor_from_card(leaf)
    descriptor.variables.extend([
        Variable(name="metadata_response", original_name="response"),
        Variable(name="derived", derived_from=["response"]),
        Variable(name="temperature"),
    ])
    frame = pd.DataFrame({"response": [1, 2], "metadata_response": ["a", "b"], "derived": [3, 4], "temperature": [20, 21]})
    views = consumer_views(frame, descriptor)
    assert "derived" not in views["M"] and "temperature" in views["M"]
    reasons = {row["name"]: row["reason"] for row in views["decisions"]}
    assert reasons["derived"] == "target_copy_or_declared_derivation"


def test_static_dependency_closure_through_absent_intermediate(tmp_path: Path) -> None:
    leaf = make_v2_leaf(tmp_path / "absent", targets={"response": "numeric"}, extra_meta=["second", "temperature"])
    metadata = pd.read_csv(leaf / "M.csv", sep=";")
    metadata["second"], metadata["temperature"] = [3, 5], [20, 21]
    metadata.to_csv(leaf / "M.csv", sep=";", index=False)
    descriptor, _ = build_descriptor_from_card(leaf)
    descriptor.variables.extend([Variable(name="first", derived_from=["response"])])
    for variable in descriptor.variables:
        if variable.name == "second":
            variable.derived_from = ["first"]
    assert "first" not in metadata  # the intermediate has no source column
    out = tmp_path / "out"
    build_canonical(leaf, descriptor, out)
    columns = pd.read_parquet(out / "canonical/curation/M.parquet").columns
    assert "second" not in columns and "temperature" in columns


def test_static_closure_survives_a_normalized_name_collision(tmp_path: Path) -> None:
    (tmp_path / "M.csv").write_text("observation_id;p_h;second\na;5;1\nb;6;2\nc;7;3\n")
    (tmp_path / "Y.csv").write_text("observation_id;response\na;10\nb;20\nc;30\n")
    result = curate_bundle(tmp_path, "synthetic", variable_specs=[
        Variable(name="response", role="target"),
        Variable(name="pH", derived_from=["response"]),  # absent from the sources; normalizes like the independent p_h
        Variable(name="p_h"),
        Variable(name="second", derived_from=["pH"]),
    ])
    roles = {item["original_name"]: item["semantic_role"] for item in result.report["mapping"] if item["source_resource"] == "M.csv"}
    assert roles["second"] == "target_copy" and "second" not in result.metadata


def test_renamed_metadata_does_not_inherit_a_homonymous_target_name(tmp_path: Path) -> None:
    (tmp_path / "M.csv").write_text("observation_id;response;child\na;1;5\nb;2;6\nc;3;7\n")
    (tmp_path / "Y.csv").write_text("observation_id;raw_target\na;10\nb;20\nc;30\n")
    result = curate_bundle(tmp_path, "synthetic", variable_specs=[
        Variable(name="response", original_name="raw_target", role="target"),
        Variable(name="metadata_response", original_name="response"),
        Variable(name="child", derived_from=["metadata_response"]),
    ])
    roles = {item["original_name"]: item["semantic_role"] for item in result.report["mapping"] if item["source_resource"] == "M.csv"}
    assert roles["response"] != "target_copy" and roles["child"] != "target_copy"


def test_declared_target_stored_in_metadata_still_excludes_its_descendants(tmp_path: Path) -> None:
    (tmp_path / "M.csv").write_text("observation_id;raw_response;child;temperature\na;1;5;20\nb;2;6;21\nc;3;7;22\n")
    (tmp_path / "Y.csv").write_text("observation_id\na\nb\nc\n")
    result = curate_bundle(tmp_path, "synthetic", variable_specs=[
        Variable(name="response", original_name="raw_response", role="target"),
        Variable(name="child", derived_from=["response"]),
        Variable(name="temperature", semantic_role="experimental_context"),
    ])
    roles = {item["original_name"]: item["semantic_role"] for item in result.report["mapping"] if item["source_resource"] == "M.csv"}
    assert roles["child"] == "target_copy" and "child" not in result.metadata
    assert roles["raw_response"] != "target_copy" and "temperature" in result.metadata


@pytest.mark.parametrize(("dataset_id", "fields"), [
    ("wheat_don_nir", ["don_raw", "total_don_raw", "don_censored", "total_don_censored"]),
    ("grappe_raman_oils", ["evoo_raw", "sunflower_raw"]),
    *[(f"{name}_cereals_nir", ["moisture_raw", "protein_raw"]) for name in ("cordoba", "craw", "grainit")],
])
def test_raw_assays_stay_out_of_predictive_metadata(dataset_id: str, fields: list[str]) -> None:
    from nirs4all_datasets.access import _read_descriptor

    descriptor = _read_descriptor(Path(__file__).resolve().parents[1], dataset_id)
    frame = pd.DataFrame({name: ["1", "2"] for name in fields})
    views = consumer_views(frame, descriptor)
    assert set(fields).isdisjoint(views["M"])
    pd.testing.assert_frame_equal(views["original"], frame)
