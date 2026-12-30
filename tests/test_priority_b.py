"""Small local fixtures for the public materials readers."""

import numpy as np
import pytest

from nirs4all_datasets.public_pull.priority_b import read


def test_charcoal_repeated_coordinates(tmp_path):
    p = tmp_path / "raw.txt"
    p.write_text(
        "Event\tSample label\tTemperature [deg C]\tSpecies\t1 [1/cm]\t1 [1/cm]\t2 [1/cm]\t2 [1/cm]\nlab\ta\t200\tX\t0.1\t1\t2\t3\nlab\tb\t200\tX\t4\t5\t6\t7\n"
    )
    first, second = read([None, p], "charcoal_furnace")
    np.testing.assert_array_equal(first[1], [[0.1, 2], [4, 6]])
    np.testing.assert_array_equal(second[1], [[1, 3], [5, 7]])
    assert first[3].equals(second[3])
    assert first[3].sample_id.nunique() == 1


def test_vial_alignment(tmp_path):
    ref = tmp_path / "ref.csv"
    raw = tmp_path / "raw.csv"
    ref.write_text("pkey,Vial Name,%ilmenite,%geikielite\na,A,10,90\nb,B,40,60\n")
    raw.write_text("pkey,b,a\n100,1,2\n200,3,4\n")
    ((_, x, _, m),) = read([ref, raw], "ilmenite_vials")
    np.testing.assert_array_equal(x, [[1, 3], [2, 4]])
    assert list(m.ilmenite_pct) == [40, 10]
    raw.write_text("pkey,c,a\n100,1,2\n200,3,4\n")
    with pytest.raises(ValueError):
        read([ref, raw], "ilmenite_vials")


def test_unrecognized_coffee_archive(tmp_path):
    p = tmp_path / "unknown.rar"
    p.write_bytes(b"unknown")
    with pytest.raises(ValueError, match="Unexpected coffee archive version"):
        read([None, None, p], "coffee_husk")


def test_mixed_lightning_grids(tmp_path):
    import pandas as pd

    p = tmp_path / "raw.xlsx"
    pd.DataFrame(
        [
            ["Mt25 R2.1", None, "Mt25 R2.2", None],
            ["v", "Iobs ", "v", "Iobs "],
            [100, 11, 101, 21],
            [102, 12, 103, 22],
        ]
    ).to_excel(p, header=False, index=False, sheet_name="Magnetite 25")
    left, right = read([p], "lightning_raman")
    assert left[3].sample_id.tolist() == right[3].sample_id.tolist() == ["Mt25 R2"]
    np.testing.assert_array_equal(right[1], [[21, 22]])
