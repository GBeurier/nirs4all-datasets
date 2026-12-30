"""Small synthetic OSSL fixtures for key, grid and mask integrity."""

import csv
import gzip

import numpy as np
import pytest

from nirs4all_datasets.public_pull import measured_ossl as ossl


def _fixtures(tmp_path, monkeypatch, layer="A", sample="s1", reverse=False):
    monkeypatch.setitem(ossl._LAYOUTS, "PF_NZL", ("mir", "abs", range(604, 599, -2), 2, 2, 3, 0, 1))
    spectra = ["scan_mir.604_abs", "scan_mir.602_abs", "scan_mir.600_abs"]
    tables = {
        "mir": [
            ["id.layer_local_c", "id.sample_local_c", *(spectra[::-1] if reverse else spectra)],
            ["A", "s1", "-0.2", "0", "0.1"],
            ["B", "s2", "0.4", "0.5", "0.6"],
        ],
        "soillab": [["id.layer_local_c", "value_a_w.pct"], ["B", "NA"], [layer, "0"]],
        "soilsite": [
            ["dataset.code_ascii_txt", "id.layer_local_c", "id.sample_local_c", "id.layer_uuid_txt"],
            ["PF_NZL", "B", "s2", "u2"],
            ["PF_NZL", "A", sample, "u1"],
            ["PF_NZL", "NA", "S40920", "u3"],
        ],
    }
    paths = []
    for kind, table in tables.items():
        path = tmp_path / f"ossl_{kind}_v1.3.csv.gz"
        with gzip.open(path, "wt", encoding="utf-8", newline="") as stream:
            csv.writer(stream).writerows(table)
        paths.append(path)
    return paths


def test_native_grid_and_key_join(tmp_path, monkeypatch):
    paths = _fixtures(tmp_path, monkeypatch)
    (name, x, axis, labels), = ossl.read_blocks(paths, {"layout": "PF_NZL"})
    assert name == "PF_NZL"
    assert axis.tolist() == [604, 602, 600]
    assert x[0].tolist() == [-0.2, 0, 0.1]
    assert labels["sample_id"].tolist() == ["PF_NZL:s1", "PF_NZL:s2"]
    assert labels["id.layer_uuid_txt"].tolist() == ["u1", "u2"]
    assert labels["value_a_w.pct"].iloc[0] == 0
    assert np.isnan(labels["value_a_w.pct"].iloc[1])


@pytest.mark.parametrize("changes", [{"sample": "wrong"}, {"layer": "B"}, {"layer": "NA"}, {"reverse": True}])
def test_bad_keys_or_axis_rejected(tmp_path, monkeypatch, changes):
    paths = _fixtures(tmp_path, monkeypatch, **changes)
    with pytest.raises(ValueError, match="OSSL"):
        ossl.read_blocks(paths, {"layout": "PF_NZL"})
