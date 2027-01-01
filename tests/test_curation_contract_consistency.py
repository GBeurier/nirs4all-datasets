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


@pytest.mark.parametrize("from_source", [False, True])
def test_grouping_is_applied_once_on_unmodified_target_tokens(tmp_path: Path, from_source: bool) -> None:
    leaf = make_v2_leaf(tmp_path / "grouped", targets={"raw": "numeric"})
    (leaf / "Y.csv").write_text("observation_id;raw\no1;1,000\no2;2,000\n")
    descriptor, _ = build_descriptor_from_card(leaf)
    if from_source:
        fields = [{"name": "raw", "type": "number", "decimalChar": ".", "groupChar": ","}]
        (leaf / "datapackage.json").write_text(json.dumps({"resources": [{"path": "Y.csv", "schema": {"fields": fields}}]}))
        target = Variable(name="response", original_name="raw", role="target", type="numeric")
    else:
        target = Variable(name="response", original_name="raw", role="target", type="numeric", decimal_separator=".", thousands_separator=",")
    descriptor.variables = [target]
    out = tmp_path / "out"
    build_canonical(leaf, descriptor, out)
    dataset = NirsDataset(out, descriptor)
    for frame in (dataset.y(), dataset.curated_y(), dataset.observation_variables()):
        assert frame["response"].tolist() == [1000, 2000]
    assert dataset.curated("original_Y")["raw"].tolist() == ["1,000", "2,000"]
    audit = json.loads((out / "canonical/curation.json").read_text())
    assert [row["raw"] for row in audit["variables"][0]["rows"]] == ["1,000", "2,000"]


def test_default_numeric_metadata_uses_declared_decimal_in_card_and_views(tmp_path: Path) -> None:
    from nirs4all_datasets.qualify.profile import build_card

    leaf = make_v2_leaf(tmp_path / "temperature", targets={}, block_obs={"X": ["o1", "o2", "o3"]})
    (leaf / "M.csv").write_text("observation_id;temperature\no1;12\no2;12,5\no3;13\n")
    field = {"name": "temperature", "type": "string", "decimalChar": ","}
    (leaf / "datapackage.json").write_text(json.dumps({"resources": [{"path": "M.csv", "schema": {"fields": [field]}}]}))
    descriptor, _ = build_descriptor_from_card(leaf)
    descriptor.variables = [Variable(name="temperature")]
    out = tmp_path / "out"
    build_canonical(leaf, descriptor, out)
    dataset = NirsDataset(out, descriptor)
    for frame in (dataset.metadata(), dataset.observation_variables(), dataset.curated_metadata()):
        assert frame["temperature"].tolist() == [12, 12.5, 13]
    card = build_card(out, descriptor, assessment_mode="shared", compute_assets=False, compute_pca=False)
    stats = next(entry["stats"] for entry in card["variables"] if entry["name"] == "temperature")
    assert stats["n"] == 3 and stats["n_missing"] == 0


def test_default_numeric_target_overrides_source_storage_in_canonical_conversion(tmp_path: Path) -> None:
    from nirs4all_datasets.qualify.profile import build_card

    leaf = make_v2_leaf(tmp_path / "protein", targets={"raw": "numeric"}, block_obs={"X": ["o1", "o2", "o3"]})
    (leaf / "Y.csv").write_text("observation_id;raw\no1;12\no2;12,5\no3;13\n")
    (leaf / "M.csv").write_text("observation_id;raw\no1;01\no2;02\no3;03\n")
    fields = [{"name": "raw", "type": "string", "decimalChar": ","}]
    (leaf / "datapackage.json").write_text(json.dumps({"resources": [{"path": f"{role}.csv", "schema": {"fields": fields}} for role in ("Y", "M")]}))
    descriptor, _ = build_descriptor_from_card(leaf)
    descriptor.variables = [Variable(name="protein", original_name="raw", role="target"), Variable(name="raw", type="categorical")]
    out = tmp_path / "out"
    build_canonical(leaf, descriptor, out)
    dataset = NirsDataset(out, descriptor)
    for frame in (dataset.y(), dataset.observation_variables(), dataset.curated_y()):
        assert frame["protein"].tolist() == [12, 12.5, 13]
    assert dataset.metadata()["raw"].tolist() == ["01", "02", "03"]
    assert dataset.curated("original_Y")["raw"].tolist() == ["12", "12,5", "13"]
    card = build_card(out, descriptor, assessment_mode="shared", compute_assets=False, compute_pca=False)
    stats = next(entry["stats"] for entry in card["variables"] if entry["name"] == "protein")
    assert stats["n"] == 3 and stats["n_missing"] == 0


def test_source_provenance_uses_canonical_spelling_without_dropping_group_keys(tmp_path: Path) -> None:
    leaf = make_v2_leaf(tmp_path / "provenance", targets={})
    (leaf / "M.csv").write_text("observation_id;Source Script Reference;source_label;source_temperature\no1;a.py;01;20\no2;b.py;1;21\n")
    descriptor, _ = build_descriptor_from_card(leaf)
    assert [v.name for v in descriptor.variables] == ["source_temperature"]
    out = tmp_path / "out"
    build_canonical(leaf, descriptor, out)
    dataset = NirsDataset(out, descriptor)
    assert dataset.curated("structure")["source_label"].tolist() == ["01", "1"]
    assert dataset.curated("passport")["source_script_reference"].tolist() == ["a.py", "b.py"]
    assert dataset.curated_metadata()["source_temperature"].tolist() == [20, 21]
    assert "Source Script Reference" not in dataset.observation_variables()


def test_categorical_homonym_preserves_numeric_target_sentinel(tmp_path: Path) -> None:
    leaf = make_v2_leaf(tmp_path / "homonym", targets={"raw": "numeric"}, block_obs={"X": ["o1", "o2", "o3"]})
    (leaf / "M.csv").write_text("observation_id;raw\no1;control\no2;treated\no3;control\n")
    (leaf / "Y.csv").write_text("observation_id;raw\no1;-999\no2;1\no3;2\n")
    descriptor, _ = build_descriptor_from_card(leaf)
    descriptor.variables = [
        Variable(name="response", original_name="raw", role="target", type="numeric", numeric_sentinels=[-999]),
        Variable(name="raw", type="categorical", semantic_role="experimental_context"),
    ]
    out = tmp_path / "out"
    build_canonical(leaf, descriptor, out)
    dataset = NirsDataset(out, descriptor)
    for frame in (dataset.y(), dataset.curated_y(), dataset.observation_variables()):
        assert pd.isna(frame["response"].iloc[0])
        assert frame["response"].iloc[1:].tolist() == [1, 2]
    assert dataset.curated_metadata()["raw"].tolist() == ["control", "treated", "control"]
    assert dataset.curated("original_Y")["raw"].tolist() == ["-999", "1", "2"]


def test_numeric_identifier_masks_declared_sentinel_without_merging_lexical_keys(tmp_path: Path) -> None:
    samples = {"o1": "a", "o2": "a", "o3": "b"}
    leaf = make_v2_leaf(tmp_path / "plots", targets={}, block_obs={"X": list(samples)}, sample_of=samples, extra_meta=["plot_id"])
    (leaf / "M.csv").write_text("observation_id;sample_id;plot_id\no1;a;01\no2;a;1\no3;b;-999,0\n")
    descriptor, _ = build_descriptor_from_card(leaf)
    descriptor.variables = [Variable(name="plot_id", type="numeric", numeric_sentinels=[-999])]
    out = tmp_path / "out"
    result = build_canonical(leaf, descriptor, out)
    assert result.config["variables"]["join_key"] == "observation_id"
    dataset = NirsDataset(out, descriptor)
    for frame in (pd.read_parquet(out / "canonical/variables.parquet"), dataset.observation_variables(), dataset.curated("passport"), dataset.curated("structure")):
        assert frame["plot_id"].iloc[:2].tolist() == ["01", "1"]
        assert pd.isna(frame["plot_id"].iloc[2])
    assert dataset.curated("original_M")["plot_id"].tolist() == ["01", "1", "-999,0"]
    audit = json.loads((out / "canonical/curation.json").read_text())
    assert audit["variables"][0]["rows"][2] == {"raw": "-999,0", "status": "declared_sentinel"}


@pytest.mark.parametrize(("first", "second", "expected"), [("1.0", "1", 1), ("1,000", "1000.0", 1000)])
def test_equivalent_numeric_spellings_keep_sample_grain(tmp_path: Path, first: str, second: str, expected: int) -> None:
    leaf = make_v2_leaf(tmp_path / "repeats", targets={"response": "numeric"}, sample_of={"o1": "a", "o2": "a"})
    (leaf / "Y.csv").write_text(f"observation_id;response\no1;{first}\no2;{second}\n")
    descriptor, _ = build_descriptor_from_card(leaf)
    descriptor.variables = [Variable(name="response", role="target", type="numeric", decimal_separator=".", thousands_separator=",")]
    out = tmp_path / "out"
    result = build_canonical(leaf, descriptor, out)
    assert result.config["variables"]["join_key"] == "sample_id"
    dataset = NirsDataset(out, descriptor)
    assert dataset.y()["response"].tolist() == [expected]
    assert dataset.observation_variables()["response"].tolist() == [expected, expected]
    assert dataset.curated("original_Y")["response"].tolist() == [first, second]
    audit = json.loads((out / "canonical/curation.json").read_text())
    assert audit["variables"][0]["total"] == 1
    assert audit["variables"][0]["rows"][0]["raw"] == first


def test_distinct_censor_bounds_keep_observation_grain(tmp_path: Path) -> None:
    leaf = make_v2_leaf(tmp_path / "censored", targets={"response": "numeric"}, sample_of={"o1": "a", "o2": "a"})
    (leaf / "Y.csv").write_text("observation_id;response\no1;<1\no2;<2\n")
    descriptor, _ = build_descriptor_from_card(leaf)
    out = tmp_path / "out"
    result = build_canonical(leaf, descriptor, out)
    assert result.config["variables"]["join_key"] == "observation_id"
    audit = json.loads((out / "canonical/curation.json").read_text())
    assert [row["censoring"]["bound"] for row in audit["variables"][0]["rows"]] == [1, 2]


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
    unified = NirsDataset(out, descriptor).consumer_views()
    assert unified["Y"]["treatment"].tolist() == ["0", "1"]
    assert unified["M"]["metadata_treatment"].tolist() == ["control", "treated"]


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
    assert result.targets["response"].tolist() == [1, 2, 3]
    assert "response" not in result.metadata


@pytest.mark.parametrize("semantic", ["experimental_context", "measured_trait", "derived", "identifier", "acquisition_index", "provenance", "governance", "target_copy"])
def test_declared_roles_control_saved_views_at_observation_grain(tmp_path: Path, semantic: str) -> None:
    leaf = make_v2_leaf(tmp_path / "design", sample_of={"o1": "same", "o2": "same"}, targets={"nominal_pct": "numeric"})
    (leaf / "M.csv").write_text("observation_id;sample_id;code;extra;child;site\no1;same;100;A;1;left\no2;same;150;B;2;right\n")
    descriptor, _ = build_descriptor_from_card(leaf)
    descriptor.variables = [
        Variable(name="nominal_pct", role="target", type="numeric", semantic_role=semantic),
        Variable(name="code", semantic_role="target_copy"),
        Variable(name="extra", type="categorical", semantic_role="derived"),
        Variable(name="child", derived_from=["code"]),
        Variable(name="site", type="categorical", semantic_role="experimental_context"),
    ]
    out = tmp_path / "out"
    result = build_canonical(leaf, descriptor, out)
    dataset = NirsDataset(out, descriptor)
    assert result.config["curation"]["schema_version"] == "1.2"
    assert result.config["variables"]["join_key"] == "observation_id"
    keys = ["observation_id", "sample_id"]
    views = dataset.consumer_views()
    for view in ["M", "Y", "structure", "passport"]:
        assert views[view].columns[:2].tolist() == keys
        assert views[view]["observation_id"].tolist() == ["o1", "o2"]
        assert views[view]["sample_id"].tolist() == ["same", "same"]
    assert views["Y"]["nominal_pct"].tolist() == [1., 1.5]
    assert list(views["M"]) == [*keys, "site"]
    assert set(views["passport"]) == {*keys, "code", "extra", "child"}
    for view, accessor in [("M", dataset.curated_metadata), ("Y", dataset.curated_y)]:
        saved = pd.read_parquet(out / f"canonical/curation/{view}.parquet")
        pd.testing.assert_frame_equal(accessor(), saved)
        assert list(saved) == list(views[view])
    assert dataset.curated_y(source="X")["nominal_pct"].tolist() == [1., 1.5]
    assert set(dataset.curated("passport")) >= {"code", "extra", "child"}
    report = dataset.curation_report()
    assert report["views"]["Y"] == ["nominal_pct"]
    assert report["views"]["M"] == ["site"]
    response = next(field for field in report["mapping"] if field["original_name"] == "nominal_pct")
    assert response["view"] == "Y" and response["semantic_role"] == semantic
    variables = next(source for source in dataset.to_io_spec()["sources"] if source["id"] == "variables")
    roles = {group["role"]: group["select"] for group in variables["columns"]}
    assert roles["targets"] == ["nominal_pct"] and roles["metadata"] == ["site"]
    assert set(roles["ignore"]) >= {"code", "extra", "child"}


def test_selecting_a_task_never_promotes_unselected_targets_or_their_copies_to_context(tmp_path: Path) -> None:
    leaf = make_v2_leaf(tmp_path / "task", targets={"first": "numeric"})
    descriptor, _ = build_descriptor_from_card(leaf)
    descriptor.variables.extend([
        Variable(name="second", role="target", semantic_role="experimental_context"),
        Variable(name="second_code", derived_from=["second"]),
        Variable(name="site_temperature"),
    ])
    frame = pd.DataFrame({"observation_id": ["o2", "o1"], "first": [1, 2], "second": [3, 4], "second_code": ["a", "b"], "site_temperature": [12, 15]})
    views = consumer_views(frame, descriptor, targets=["first"])
    assert list(views["Y"]) == ["observation_id", "first"]
    assert list(views["M"]) == ["observation_id", "site_temperature"]
    assert list(views["passport"]) == ["observation_id", "second", "second_code"]
    assert views["structure"]["observation_id"].tolist() == ["o2", "o1"]


def test_source_y_can_also_contain_non_targets_and_copies_can_be_absent(tmp_path: Path) -> None:
    (tmp_path / "M.csv").write_text("observation_id;coded\na;5\nb;6\n")
    (tmp_path / "Y.csv").write_text("observation_id;response;label;aux;assay\na;10;1;2;3\nb;20;2;3;4\n")
    result = curate_bundle(tmp_path, "synthetic", variable_specs=[
        Variable(name="response", role="target", semantic_role="experimental_context"),
        Variable(name="absent", semantic_role="target_copy"),
        Variable(name="coded", derived_from=["absent"]),
        Variable(name="label", semantic_role="target_copy"),
        Variable(name="aux", semantic_role="derived"),
        Variable(name="assay", role="metadata", semantic_role="measured_trait"),
    ])
    assert result.report["views"]["Y"] == ["response"]
    assert set(result.report["views"]["passport"]) == {"label", "aux", "coded"}
    assert result.report["views"]["measurements"] == ["assay"]
    assert result.report["views"]["M"] == []


def test_undescribed_metadata_never_supplies_or_repeats_an_already_sourced_target(tmp_path: Path) -> None:
    (tmp_path / "M.csv").write_text("observation_id;Response;raw;temperature\na;9;10;5\nb;8;20;6\n")
    (tmp_path / "Y.csv").write_text("observation_id;raw\na;10\nb;20\n")
    result = curate_bundle(tmp_path, "synthetic", variable_specs=[Variable(name="response", original_name="raw", role="target")])
    assert result.report["views"]["Y"] == ["response"]
    assert result.targets["response"].tolist() == [10, 20]
    assert result.report["views"]["M"] == ["temperature"]
    assert set(result.report["views"]["passport"]) == {"response", "raw"}


@pytest.mark.parametrize("reverse", [False, True])
def test_metadata_stored_in_y_is_not_confused_with_its_renamed_m_homonym(tmp_path: Path, reverse: bool) -> None:
    (tmp_path / "M.csv").write_text("observation_id;label\na;control\nb;treated\n")
    (tmp_path / "Y.csv").write_text("observation_id;response;label\na;10;1\nb;20;2\n")
    variables = [
        Variable(name="response", role="target"),
        Variable(name="label", semantic_role="target_copy"),
        Variable(name="metadata_label", original_name="label", type="categorical", semantic_role="experimental_context"),
    ]
    result = curate_bundle(tmp_path, "synthetic", variable_specs=variables[::-1] if reverse else variables)
    assert result.report["views"]["Y"] == ["response"]
    assert result.report["views"]["passport"] == ["label"]
    assert result.metadata["metadata_label"].tolist() == ["control", "treated"]


@pytest.mark.parametrize("reverse", [False, True])
def test_absent_target_source_does_not_claim_a_homonymous_metadata_column(tmp_path: Path, reverse: bool) -> None:
    (tmp_path / "M.csv").write_text("observation_id;response\na;1\nb;2\n")
    (tmp_path / "Y.csv").write_text("observation_id\na\nb\n")
    variables = [
        Variable(name="response", original_name="raw_target", role="target"),
        Variable(name="metadata_response", original_name="response"),
    ]
    result = curate_bundle(tmp_path, "synthetic", variable_specs=variables[::-1] if reverse else variables)
    assert result.report["views"]["Y"] == []
    assert result.report["views"]["M"] == ["metadata_response"]


def test_sample_key_repeated_in_y_remains_an_identifier(tmp_path: Path) -> None:
    (tmp_path / "M.csv").write_text("observation_id;sample_id;site\na;001;left\nb;002;right\n")
    (tmp_path / "Y.csv").write_text("observation_id;sample_id;response\na;001;10\nb;002;20\n")
    result = curate_bundle(tmp_path, "synthetic")
    assert {item["semantic_role"] for item in result.report["mapping"] if item["original_name"] == "sample_id"} == {"identifier"}
    assert result.report["views"]["Y"] == ["response"] and result.report["views"]["M"] == ["site"]
    assert result.structure["sample_id"].tolist() == ["001", "002"]


@pytest.mark.parametrize("described", [False, True])
def test_unified_variables_keep_a_target_homonym_only_when_it_is_described(tmp_path: Path, described: bool) -> None:
    leaf = make_v2_leaf(tmp_path / "unified", targets={"raw": "numeric"})
    values = ["control", "treated"] if described else ["1.0", "1.5"]
    (leaf / "M.csv").write_text(f"observation_id;raw\no1;{values[0]}\no2;{values[1]}\n")
    descriptor, _ = build_descriptor_from_card(leaf)
    descriptor.variables = [Variable(name="response", original_name="raw", role="target", type="numeric")]
    if described:
        descriptor.variables.append(Variable(name="raw", type="categorical", semantic_role="experimental_context"))
    out = tmp_path / "out"
    build_canonical(leaf, descriptor, out)
    dataset = NirsDataset(out, descriptor)
    unified = pd.read_parquet(out / "canonical/variables.parquet")
    assert unified["response"].tolist() == [1., 1.5]
    assert set(unified) - {"observation_id", "sample_id"} == ({"response", "raw"} if described else {"response"})
    assert ("raw" in dataset.curated_metadata()) is described
    if described:
        assert unified["raw"].tolist() == values
        assert dataset.consumer_views()["M"]["raw"].tolist() == values
        # A cache built before a governance role was declared must follow the current descriptor.
        descriptor.variables[1].semantic_role = "governance"
        assert "raw" not in dataset.curated_metadata()
        variables = next(source for source in dataset.to_io_spec()["sources"] if source["id"] == "variables")
        assert all("raw" not in group["select"] for group in variables["columns"] if group["role"] == "metadata")


@pytest.mark.parametrize(("dataset_id", "fields"), [
    ("wheat_don_nir", ["don_raw", "total_don_raw", "don_censored", "total_don_censored"]),
    ("grappe_raman_oils", ["evoo_raw", "sunflower_raw"]),
    *[(f"{name}_cereals_nir", ["moisture_raw", "protein_raw"]) for name in ("cordoba", "craw", "grainit")],
    ("blend_transfer", ["reported_class"]),
    ("powder_blend", ["label"]),
    ("mango_dmc_f750", ["legacy_DM"]),
    ("dryad_sea_cucumber_representative_nir_manual", ["class_label"]),
    ("snow_field", ["TargetType"]),
    ("ice_ir_series", ["condition_label"]),
    ("chilli_sudan_iv_atr", ["native_label", "reading", "dose_code", "source_suffix", "variety_number"]),
    ("minced_chicken_quality_nir", ["ratio", "chroma", "hue"]),
    ("timeseries_roche_type_roche_ts", ["raw_label", "reference_value", "class_index"]),
    ("nirpy_honey_adulteration_nir_aquagram", ["adulterant_name", "honey_percent_inferred", "source_sample_id", "source_percent_value", "source_percent_substance", "adulteration_percent_operator"]),
    ("canopy_treatment_2009_2016_to_cedar_ecosis", ["raw_label", "reference_value", "class_index", "class_label"]),
    ("leaf_sample_category_fresh_dry_ecosis", ["raw_label", "reference_value", "class_index", "class_label", "Sample category"]),
])
def test_raw_assays_stay_out_of_predictive_metadata(dataset_id: str, fields: list[str]) -> None:
    from nirs4all_datasets.access import _read_descriptor

    descriptor = _read_descriptor(Path(__file__).resolve().parents[1], dataset_id)
    frame = pd.DataFrame({name: ["1", "2"] for name in fields})
    views = consumer_views(frame, descriptor)
    assert set(fields).isdisjoint(views["M"])
    assert set(fields) <= set(views["passport"])
    pd.testing.assert_frame_equal(views["original"], frame)
