from zipfile import ZipFile

import numpy as np
import pytest

from nirs4all_datasets.public_pull import priority_d as p


def test_invalid_grids_and_keys():
    for a in [[1, 1], [1, np.nan]]:
        with pytest.raises(ValueError):
            p._table(a, [1, 2], "x")
    with pytest.raises(ValueError):
        p._emit([("x", [1, 2], [3, 4], "id", {})] * 2)
    assert (
        len(p._emit([("x", [1, 2], [3, 4], "a", {}), ("x", [1, 3], [3, 4], "b", {})]))
        == 2
    )


def test_shift_and_identity(tmp_path):
    zpath = tmp_path / "test.zip"
    with ZipFile(zpath, "w") as z:
        z.writestr(
            "Figure 3 data - Raman spectra 4V3mA_scan.txt",
            "Raman shift (cm-1) Intensity\n2 8\n3 9",
        )
    [(name, x, a, m)] = p.read([zpath], "graphene_bias")
    np.testing.assert_array_equal(x, [[8, 9]])
    np.testing.assert_array_equal(a, [2, 3])
    assert name == "raman" and m.bias_v.tolist() == [4]
    with ZipFile(zpath, "a") as z:
        z.writestr("../bad.txt", "0 1")
    with pytest.raises(ValueError):
        p.read([zpath], "graphene_bias")
