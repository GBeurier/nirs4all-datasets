"""Small synthetic fixtures for food identity, dose and mask handling."""

from zipfile import ZipFile

import pytest

from nirs4all_datasets.public_pull import wave5_f as reader
from nirs4all_datasets.public_pull.measured import combine


def test_turmeric_keeps_crossed_table_order(tmp_path):
    path = tmp_path / "test.zip"
    with ZipFile(path, "w") as z:
        z.writestr(
            "a/FTIR_Data.csv",
            "Sample ID,401,402,Target,\nT0S01,1,2,0%,\nT1S01,3,4,1%,\n",
        )
        z.writestr(
            "b/Hunter_Lab_colorimeter.csv",
            "Sample_ID,L*,a*,b*,400,410,Target\nT1S01,0,1,2,3,4,1%\nT0S01,1,2,3,4,5,0%\n",
        )
    blocks = reader.read([path], "turmeric_wheat")
    m = combine(blocks)
    assert m.observation_id.nunique() == 4
    assert m.groupby("sample_id").fraction_pct.nunique().tolist() == [1, 1]
    assert blocks[1][3].sample_id.tolist() == ["T1S01", "T0S01"]


def test_control_and_dose_units():
    m = reader._spice_meta(["CP0S02", "CP24S01"], [0, 0.24], "CP", "peanut_shell")
    assert m.adulterant.tolist() == ["pure", "peanut_shell"]
    with pytest.raises(ValueError, match="dose"):
        reader._spice_meta(["CD2S01"], ["3%"], "CD", "wood_dust")


def test_centered_windows_and_invalid_boxes():
    assert reader._windows([[2, 0.5, 0.5, 0.4, 0.4]], 100, 80) == [(40, 60, 32, 48)]
    with pytest.raises(ValueError):
        reader._windows([[0, 0.5, 0.5, 0, 0.4]], 100, 80)


def test_native_axis_and_path_rejections(tmp_path):
    with pytest.raises(ValueError, match="axis"):
        reader._block("view", [[1, 2]], [400, 400], {"observation_id": ["a"]})
    path = tmp_path / "test.zip"
    with ZipFile(path, "w") as z:
        z.writestr("../escaped", "abc")
    with pytest.raises(ValueError, match="Unsafe"):
        reader.read([path], "turmeric_wheat")
