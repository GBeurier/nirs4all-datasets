"""Protocol alignment checks on synthetic spectral series."""

import numpy as np
import pytest

from nirs4all_datasets.public_pull.wave4_e import _packs, _polymer, _regolith, _violet


def test_series_native_groups_and_masks():
    first = ("a", [3, 1], [1, np.nan], {"observation_id": "sample"})
    second = ("a", [3, 1.1], [2, 1], {"observation_id": "other"})
    blocks = _packs([first, second])
    assert len(blocks) == 2 and np.isnan(blocks[0][1][0, 1])
    with pytest.raises(ValueError, match="Duplicate"):
        _packs([first, first])
    with pytest.raises(ValueError, match="Grid"):
        _packs([("b", [1, 2, 2], [4, 3, 2], first[3])])


def test_regolith_requires_declared_axis(tmp_path):
    p = tmp_path / "OLV_0_20_10_r.txt"
    p.write_text("Wavelength (micron) Emissivity Uncert\n2 .1 .01\n1 .4 .02\n")
    _, a, _, m = next(_regolith([p]))
    assert a.tolist() == [2000, 1000] and m["porosity"] == 10
    p.write_text("Wavenumber (cm-1) Emissivity Uncert\n2 .1 .01\n1 .4 .02\n")
    with pytest.raises(ValueError, match="axis"):
        next(_regolith([p]))


def test_wrong_substrate_and_duplicate_ftir(tmp_path):
    with pytest.raises(ValueError, match="substrate"):
        next(_violet([tmp_path / "siPart.txt"]))
    p = tmp_path / "FT-IR sample.csv"
    p.write_text("a;b\n1;2\n2;4\n")
    with pytest.raises(ValueError, match="Duplicate"):
        list(_polymer([p, p]))
