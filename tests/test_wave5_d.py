"""Material-reader checks independent of archived data and network access."""

from io import BytesIO
from zipfile import ZipFile

import numpy as np
import pandas as pd
import pytest

from nirs4all_datasets.public_pull import wave5_d as materials


def test_grains_keep_only_coordinates_and_accept_keyed_reorder(tmp_path):
    p = tmp_path / "labels.csv"
    s = tmp_path / "x.csv"
    p.write_text("pkey,Mineral,Size\nb,quartz,small\na,augite,large\n")
    s.write_text("pkey,a,b\n300,1,3\n302,2,4\n,,5\n")
    ((_, x, a, m),) = materials.read([p, s], "silicate_grains")
    np.testing.assert_array_equal(x, [[1, 2], [3, 4]])
    np.testing.assert_array_equal(a, [300, 302])
    assert m.sample_id.tolist() == ["augite", "quartz"]
    p.write_text("pkey,Mineral,Size\na,quartz,small\na,augite,large\n")
    with pytest.raises(ValueError):
        materials.read([p, s], "silicate_grains")


def test_wood_join_uses_taxon_and_log(tmp_path):
    path = tmp_path / "wood.xlsx"
    x = pd.DataFrame(
        [
            [1, "Apple tree", "Radial", "Sphere", 1, 2, 3],
            [2, "Pear tree", "Transverse", "Sphere", 1, 6, 7],
            [3, "Pear tree", "Radial", "Sphere", 2, 4, 5],
        ],
        columns=[
            "Sequence",
            "Species",
            "Surface",
            "Spectra acquisition route",
            "Log",
            9800.0,
            9700.0,
        ],
    )
    y = pd.DataFrame(
        [["P. tree", 1, 13, 0.6], ["A. tree", 1, 22, 0.8]],
        columns=[
            "Species",
            "Log",
            "Moisture content (%, wet basis)",
            "Basic density (g cm-3)",
        ],
    )
    with pd.ExcelWriter(path, engine="openpyxl") as writer:
        x.to_excel(writer, sheet_name="Spectral dataset", index=False)
        y.to_excel(writer, sheet_name="Phisical properties of wood", index=False)
    ((_, _, a, m),) = materials.read([path], "wood_density")
    np.testing.assert_equal(a, np.array([9800, 9700]))
    np.testing.assert_equal(m.basic_density.to_numpy(), np.array([0.8, 0.6, np.nan]))
    assert m.sample_id.nunique() == 3


def test_zenith_rejects_nonmatching_copies_and_preserves_partial_grid(tmp_path):
    p = tmp_path / "pure.txt"
    p.write_text(
        "ENVI ASCII Plot File\nColumn 1: X Axis\nColumn 2: gyp_5_1\nColumn 3: kao_5_1\n\n448\t1\t2\n449\t2\t3\n450\t3\t\n"
    )
    files = [p] * 7
    pure, kao = materials.read(files, "mineral_zenith")
    np.testing.assert_array_equal(pure[2], [448, 449, 450])
    np.testing.assert_array_equal(kao[2], [448, 449])
    files[3] = tmp_path / "copy.txt"
    files[3].write_text("different")
    with pytest.raises(ValueError, match="Divergent"):
        materials.read(files, "mineral_zenith")


def test_native_spectrum_integrity_and_archive_safety():
    m = {"sample_id": ["rock"], "observation_id": ["a"]}
    for axis in ([1, 1, 2], [1, 3, 2], [np.nan, 1, 2]):
        with pytest.raises(ValueError):
            materials._block("test", [[1, 2, 3]], axis, m)
    with ZipFile(BytesIO(), "w") as archive:
        archive.writestr("../outside.asc", "0 1\n1 2\n")
        with pytest.raises(ValueError, match="Unsafe"):
            materials._members(archive)
        with pytest.raises(ValueError, match="size"):
            materials._members(archive, 1)


def test_nominal_fraction_and_unspecified_control():
    assert materials._mixture("TG_SBR_0X5", "asd", "a")["mass_fraction"] == 0.5
    assert materials._mixture("TG__0", "asd", "b")["polymer"] is None
    assert np.isnan(materials._mixture("V_control", "asd", "c")["mass_fraction"])


def test_visible_and_uv_raman_keep_same_resin_group():
    visible = materials._raman_item(0, "pure PET 532 nm.txt")
    uv = materials._raman_item(0, "pure PET exDUV.asc")
    assert visible["sample_id"] == uv["sample_id"]
    assert visible["laser_nm"] == 532 and uv["laser_nm"] == 248.6
    assert materials._raman_item(6, "Moving/PET bottle.asc")["polymer"] is None
