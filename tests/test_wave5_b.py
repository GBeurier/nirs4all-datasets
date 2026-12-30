"""Small agricultural fixtures for key, mask and safety checks."""

import zipfile

import numpy as np
import pytest

from nirs4all_datasets.public_pull.wave5_b import read


def test_sample_keys_over_row_order(tmp_path):
    x, y = tmp_path / "view.csv", tmp_path / "refs.csv"
    x.write_text(" Sample;900;901\n 4 ;0.1;0.2\n3;0.2;0.3\n")
    y.write_text("Sample;TS;CP;ADF;IVOMD\n3;NA ;2;3;4\n4;5;6;7;8\n")
    paths = [x] * 13
    paths[9] = y
    views = read(paths, "sugarcane_instruments")
    for _, values, axis, m in views:
        np.testing.assert_array_equal(axis, [900, 901])
        assert list(m.CP) == [6, 2] and np.isnan(m.TS.iat[1])
        assert values[0, 0] == 0.1
    y.write_text(y.read_text().replace("3;NA", "5;NA"))
    with pytest.raises(ValueError):
        read(paths, "sugarcane_instruments")


def test_reject_unsafe_members(tmp_path):
    p = tmp_path / "archive.zip"
    with zipfile.ZipFile(p, "w") as archive:
        archive.writestr("../outside.csv", "")
    with pytest.raises(ValueError, match="unsafe member"):
        read([p], "potato_manitoba")
