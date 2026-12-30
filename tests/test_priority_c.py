"""Small artificial measurement tables for the experimental IR / Raman readers."""

import numpy as np
import pytest

from nirs4all_datasets.public_pull import priority_c as reader


def test_aerosol_keyed_join(tmp_path):
    p = tmp_path / "d.csv"
    p.write_text(
        "# Sample1 = 1\n# Sample2 = 2\nWavenumbers,Sample2,Sample1\n3,5,8\n2,7,9\n"
    )
    ((_, x, a, m),) = reader.read([p], "aerosol_deposition")
    np.testing.assert_array_equal(x, [[5, 7], [8, 9]])
    assert list(a) == [3, 2]
    assert list(m.thickness_cm) == [2, 1]
    p.write_text(p.read_text().replace("Sample1 =", "Sample3 ="))
    with pytest.raises(ValueError, match="Thickness"):
        reader.read([p], "aerosol_deposition")


def test_beverage_conflict(tmp_path):
    p = tmp_path / "b.csv"
    p.write_text("Band_1,Band_2,class label,Time\n2,3,1,1\n2,3,1,2\n3,4,2,1\n")
    ((_, _, _, m),) = reader.read([p], "beverage_stains")
    assert list(m.time_code.isna()) == [True, True, False]
    assert list(m.beverage_code) == [1, 1, 2]
    assert m.sample_id.nunique() == 2


def test_urine_contradictory_reference(tmp_path):
    import io
    from zipfile import ZipFile

    import pandas as pd

    pytest.importorskip("openpyxl")
    book = io.BytesIO()
    pd.DataFrame([["Ur_BSA_350ppm_A15b ", "300 ppm", None, 300]]).to_excel(
        book, index=False, header=False, engine="openpyxl"
    )
    archive = tmp_path / "d.zip"
    signal = "header\ncm-1,A\n4000,1.3\n3998,0.2\n"
    with ZipFile(archive, "w") as z:
        z.writestr("Ur_BSA_A1/A1 classes.xlsx", book.getvalue())
        z.writestr("Ur_BSA_A1/Ur_BSA_350ppm_A15b.csv", signal)
        z.writestr("Ur_BSA_A4 Repeat/BSA_350ppm_A44b.csv", signal)
    ((_, _, _, m),) = reader.read([archive], "urine_spikes")
    assert np.isnan(m.bsa_ppm.iloc[0]) and m.bsa_ppm.iloc[1] == 350
    assert m.glucose_ppm.isna().all()


def test_refuse_unsafe_archive_member(tmp_path):
    from zipfile import ZipFile

    p = tmp_path / "unsafe.zip"
    with ZipFile(p, "w") as z:
        z.writestr("../data.csv", "")
    with pytest.raises(ValueError, match="Unsafe"):
        reader.read([p], "urine_spikes")


def test_oxygen_grouping(tmp_path):
    p = tmp_path / "exp_01_IR.txt"
    p.write_text("# Wavenumber\t0\t5\n# units\n10 2 3\n9 4 5\n")
    ((name, x, a, m),) = reader.read([p], "oxygen_ice_series")
    assert name == "exp_01" and list(a) == [10, 9]
    np.testing.assert_array_equal(x, [[2, 4], [3, 5]])
    assert m.sample_id.nunique() == 1 and list(m.minutes) == [0, 5]
