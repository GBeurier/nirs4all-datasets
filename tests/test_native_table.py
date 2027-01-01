# SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
"""Exercise the PyO3 table profile on the same synthetic rows as the Rust tests."""

from __future__ import annotations

import csv
import hashlib
import json
from pathlib import Path

import numpy as np
import pandas as pd
import pytest

from nirs4all_datasets import native
from nirs4all_datasets.public_pull import ecosis
from nirs4all_datasets.schema import DatasetDescriptor

CANOPY = "canopy_treatment_2009_2016_to_cedar_ecosis"
UNSUPPORTED = "chembl_ir_raman_multiblock"
NAME = "e244_multispec_raw_data.csv"
CSV = (
    b"Experiment,Treatment, 485 (nm) wavelength ,560 (nm) wavelength ,660 (nm) wavelength,830 (nm) wavelength,1650 (nm) wavelength ,PLOT,Note\n"
    b"e244,Control,-0.0,0.2,,0.4,0.5,1,first\n"
    b"e244,Insecticide,0.6,0.7,0.8,0.9,1.0,2,second\n"
)


@pytest.fixture()
def original(tmp_path: Path) -> Path:
    path = tmp_path / NAME
    path.write_bytes(CSV)
    return path


def test_catalog_exposes_supported_sources_and_refusals() -> None:
    catalog = native.catalog()
    assert catalog["provenance"]["profile"] == "public-single-table-v1"
    datasets = {entry["id"]: entry for entry in catalog["datasets"]}
    assert all(entry["tier"] == "public" for entry in datasets.values())
    source = datasets[CANOPY]["sources"][0]
    assert source["status"] == "supported"
    assert source["resources"][0]["name"] == NAME
    unsupported = datasets[UNSUPPORTED]["sources"][0]
    assert unsupported["status"] == "unsupported" and "not implemented" in unsupported["reason"]


def test_export_csv_preserves_roles_identity_and_observed_hashes(original: Path, tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.chdir(tmp_path)
    table = native.export_csv(CANOPY, "export", path=original.parent)
    assert table.dataset_id == CANOPY
    assert table.csv.parent == table.io_spec.parent == table.provenance.parent == tmp_path / "export"
    monkeypatch.chdir(table.csv.parent)
    host_spec = table.to_io_spec()
    source = host_spec["sources"][0]
    assert source["input"] == str(table.csv)
    assert source["columns"][0] == {"role": "features", "select": ["485", "560", "660", "830", "1650"]}
    assert source["columns"][1] == {"role": "targets", "select": ["Treatment"]}
    assert "raw_Treatment" not in source["columns"][2]["select"]
    assert any(group["role"] == "ignore" and "raw_Treatment" in group["select"] for group in source["columns"])
    source["input"] = table.csv.name
    assert json.loads(table.io_spec.read_text(encoding="utf-8")) == host_spec
    with table.csv.open(newline="", encoding="utf-8") as file:
        rows = list(csv.DictReader(file))
    assert [row["sample_id"] for row in rows] == [f"{CANOPY}_000001", f"{CANOPY}_000002"]
    assert [row["raw_Treatment"] for row in rows] == ["Control", "Insecticide"]
    assert [float(row["Treatment"]) for row in rows] == [1, 3]
    assert rows[0]["660"] == ""
    provenance = json.loads(table.provenance.read_text(encoding="utf-8"))
    assert provenance["acquisition"] == "local"
    assert provenance["n_observations"] == 2
    assert provenance["alignment_level"] == "observation"
    assert provenance["csv_sha256"] == hashlib.sha256(table.csv.read_bytes()).hexdigest()
    download = provenance["downloads"][0]
    assert download["sha256"] == hashlib.sha256(CSV).hexdigest()
    assert download["integrity"] == "observed-unpinned"
    assert download["expected_sha256"] is None


def test_get_from_origin_cache_matches_local_preparation(tmp_path: Path, original: Path) -> None:
    cached = tmp_path / "cache" / CANOPY / "raw" / "public-originals-v1" / NAME
    cached.parent.mkdir(parents=True)
    cached.write_bytes(CSV)
    table = native.get(CANOPY, source_id="X", cache_dir=tmp_path / "cache", max_total_bytes=0, output_dir=tmp_path / "out")
    assert json.loads(table.provenance.read_text(encoding="utf-8"))["acquisition"] == "origin"
    spec = native.get(CANOPY, path=original).to_io_spec()
    assert Path(spec["sources"][0]["input"]).read_bytes() == table.csv.read_bytes()


def test_biotron_native_join_matches_public_pull_recipe(tmp_path: Path) -> None:
    dataset_id = "ecosis_2008_university_of_wisconsin_biotron_fresh_leaf_spectra_reflectance_nirs"
    filename = "UW_Biotron_2008_Compiled_Refl_Spectra.csv"
    lookup = "UW_Biotron_2008_Compiled_Refl_Spectra_metadata.csv"
    index = json.loads((Path(__file__).parents[1] / "catalog" / "index.json").read_text(encoding="utf-8"))
    descriptor = DatasetDescriptor.model_validate(index["datasets"][dataset_id]["descriptor"])
    raw = tmp_path / filename
    bands = [str(nm) for nm in range(350, 2501)]
    with raw.open("w", newline="", encoding="utf-8") as file:
        writer = csv.writer(file)
        writer.writerow(["Spectra", "Note", *bands])
        for sample, note, band in [("S2", "second", 0.3), ("S1", "first", 0.2), ("S2", "repeat", 0.4)]:
            writer.writerow([sample, note, band, *([""] * (len(bands) - 1))])
    (tmp_path / lookup).write_text(
        "Spectra,Measurement_Date,Note,USDA_Species_Code,Geo_Species_Info,House_Num,Plant_Number,"
        "LI6400_Measurement_Temperature_degC,PLSR_Leaf_Temp_degC,Ev,Nmass_percent,SLA,LMA_gDW_m2,Narea,"
        "Vcmax_LI6400_Temperature,Vcmax_PLSR_Temperature\n"
        "S1,2008-07-01,Aux1,AB,Geo1,1,P1,2,3,4,5,6,7,8,9,10\n"
        "S2,2008-07-02,Aux2,CD,Geo2,2,P2,3,4,5,6,,8,9,10,11\n",
        encoding="utf-8",
    )
    frames: dict[str, pd.DataFrame] = {}

    class LocalContext:
        def download(self, url: str, filename: str) -> Path:
            assert url.startswith("https://data.ecosis.org/")
            assert filename in {raw.name, lookup}
            return tmp_path / filename

        def write_tables(
            self, sources: dict[str, pd.DataFrame], targets: pd.DataFrame, metadata: pd.DataFrame
        ) -> Path:
            frames.update(features=sources["X"], targets=targets, metadata=metadata)
            return tmp_path

    ecosis.build(descriptor, LocalContext())
    with pytest.raises(ValueError, match="directory containing all declared originals"):
        native.get(dataset_id, path=raw, output_dir=tmp_path / "incomplete")
    table = native.get(dataset_id, path=tmp_path, output_dir=tmp_path / "prepared")
    frame = pd.read_csv(table.csv)
    spec = table.to_io_spec()
    assert spec["params"]["header_unit"] == "nm"
    assert spec["sources"][0]["id"] == "X"
    groups = {group["role"]: group["select"] for group in spec["sources"][0]["columns"]}
    ignored = {"Ev", "PLSR_Leaf_Temp_degC", "species", "Vcmax_PLSR_Temperature", "Geo_Species_Info"}
    assert set(groups.pop("ignore")) == ignored
    assert ignored.isdisjoint(groups["metadata"])
    # The physical CSV keeps the original join, including the excluded columns.
    assert groups.keys() == frames.keys()
    for role, columns in groups.items():
        expected = frames[role]
        if role == "metadata":
            columns = [*columns, *sorted(ignored)]
        assert set(columns) == set(expected.columns) - ({"observation_id"} if role != "metadata" else set())
        assert frame["observation_id"].tolist() == expected["observation_id"].tolist()
        pd.testing.assert_frame_equal(frame[columns], expected[columns], check_dtype=False)
    assert frame["sample_id"].tolist() == ["S2", "S1", "S2"]
    assert frame["SLA"].isna().tolist() == [True, False, True]
    assert frame[bands[1]].isna().all()
    provenance = json.loads(table.provenance.read_text(encoding="utf-8"))
    assert [item["name"] for item in provenance["downloads"]] == [filename, lookup]
    assert provenance["joins"][0]["matched_observations"] == 3


def test_refusals_do_not_fetch_or_overwrite(original: Path, tmp_path: Path) -> None:
    out = tmp_path / "export"
    with pytest.raises(KeyError, match="missing-dataset"):
        native.get("missing-dataset", path=original)
    with pytest.raises(ValueError, match="unknown source"):
        native.get(CANOPY, source_id="unknown", path=original)
    with pytest.raises(ValueError, match="not implemented"):
        native.get(UNSUPPORTED, source_id="X1", path=original)
    with pytest.raises(ValueError, match=NAME):
        native.export_csv(CANOPY, out, path=tmp_path / "wrong.csv")
    original.write_bytes(CSV.replace(b"Control", b"Unexpected"))
    with pytest.raises(ValueError, match="unknown original category"):
        native.export_csv(CANOPY, out, path=original)
    assert not out.exists()
    with pytest.raises(ValueError, match="new directory"):
        native.export_csv(CANOPY, tmp_path, path=original)
    assert original.read_bytes() == CSV.replace(b"Control", b"Unexpected")


def test_workbook_defaults_to_first_source_and_checks_the_pinned_original(tmp_path: Path) -> None:
    workbook = tmp_path / "Butter database.xlsx"
    workbook.write_bytes(b"modified")
    choices = native.info("padua_butter_nir")
    assert choices["default"]["source"] == "X1"
    assert "partitions" not in choices
    assert "partition" not in choices["default"]
    with pytest.raises(RuntimeError, match="checksum mismatch"):
        native.get("padua_butter_nir", path=workbook)
    with pytest.raises(RuntimeError, match="checksum mismatch"):
        native.get("padua_butter_nir", source_id="X3", path=workbook)


def test_rust_selection_and_locked_replay(original: Path, tmp_path: Path) -> None:
    table = native.get(CANOPY, source_id="#1", view="signals", path=original)
    replayed = native.get(CANOPY, locked=table.lock, path=original, output_dir=tmp_path / "replay")
    assert replayed.lock.read_bytes() == table.lock.read_bytes()
    assert json.loads(table.lock.read_text())["selection"]["source"] == "X"
    assert [group["role"] for group in replayed.to_io_spec()["sources"][0]["columns"]] == ["features", "ignore", "metadata", "ignore"]


def test_io_materializes_the_object_and_relocated_spec(original: Path, tmp_path: Path) -> None:
    nio = pytest.importorskip("nirs4all_io")
    table = native.get(CANOPY, path=original, output_dir=tmp_path / "out")
    def load_xy(value):
        dataset = nio.load(value, target="assembled")
        if isinstance(dataset, dict):
            train = dataset["blocks"]["train"]
            return np.asarray(train["x"][0], dtype=float), np.asarray(train["y"], dtype=float)
        train = dataset.blocks["train"]
        return train.X[0], train.y

    x, y = load_xy(table)
    np.testing.assert_allclose(x, [[-0.0, 0.2, np.nan, 0.4, 0.5], [0.6, 0.7, 0.8, 0.9, 1.0]])
    np.testing.assert_allclose(y, [[1.0], [3.0]])
    moved = table.csv.parent.rename(tmp_path / "relocated")
    other_x, other_y = load_xy(moved / "io.json")
    np.testing.assert_array_equal(other_x, x)
    np.testing.assert_array_equal(other_y, y)


def test_sdk_reads_the_table_through_its_catalog_protocol(original: Path) -> None:
    inputs = pytest.importorskip("nirs4all.data.inputs")
    table = native.get(CANOPY, path=original)
    _, matrices = inputs.rows_of(table)
    assert matrices[0].shape == (2, 5)
    assert np.isnan(matrices[0][0, 2])


def test_originals_check_local_files_without_preparing(original: Path, tmp_path: Path) -> None:
    report = native.originals(CANOPY, path=original.parent)
    assert report["ok"] and not report["verified"]
    assert report["resources"][0]["sha256"] == hashlib.sha256(CSV).hexdigest()
    assert report["resources"][0]["path"] == str(original)
    with pytest.raises(ValueError, match="manual access required at https://doi.org/10.7910/DVN/YD34OX"):
        native.originals("harvard_dataverse_malaria_anopheles_gambiae_nir", path=tmp_path)
    with pytest.raises(ValueError, match="Expected original file"):
        native.originals("ecosis_nasa_fft_project_leaf_reflectance_morphology_and_bioche_reflectance_nirs", path=tmp_path)


def test_core_pipeline_from_original_file(tmp_path: Path) -> None:
    """Optional end-to-end CLI test over a synthetic three-fold classification."""
    import os
    import subprocess

    if not all(os.environ.get(key) for key in ("NIRS4ALL_DATASETS_CLI", "NIRS4ALL_CORE_CLI", "N4M_LIBRARY_PATH")):
        pytest.skip("requires native Datasets, Core and Methods")
    rows = [f"e244,{'Control' if i * 3 % 7 < 3 else 'Insecticide'},{i},{i % 2},{i % 3},{i % 4},{i % 5},{i},test" for i in range(1, 25)]
    (tmp_path / NAME).write_bytes(CSV.splitlines()[0] + b"\n" + "\n".join(rows).encode())
    recipe = tmp_path / "recipe.json"
    recipe.write_text(json.dumps([{"split": "kfold", "params": {"n_splits": 3}}, {"model": {"class": "n4m:models.sparse.sparse_pls_da", "params": {"n_components": 2}}}]))
    binary = os.environ["NIRS4ALL_DATASETS_CLI"]
    data = json.loads(subprocess.check_output([binary, "get", CANOPY, "--path", tmp_path, "--out", tmp_path / "ready"]))
    run = json.loads(subprocess.check_output([binary, "run", "--spec", data["io_spec"], "--recipe", recipe, "--core", os.environ["NIRS4ALL_CORE_CLI"], "--run-id", "canopy", "--random-state", "42"]))
    assert run["schema"] == "nirs4all.native-pipeline.v2"
    assert run["results"]["manifest"]["engine"] == "dag-ml"
    assert run["training_outcome"]["run_id"] == "canopy"
    assert any(r["producer_port"] == "oof" for r in run["results"]["score_set"]["reports"])
