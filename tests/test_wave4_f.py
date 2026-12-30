"""Synthetic negative controls for measurement keys and binary payloads."""

import numpy as np
import pytest

from nirs4all_datasets.public_pull.wave4_f import _packs, _spe, read


def test_native_spe_contract():
    frame = bytearray(9460)
    frame[42:44] = (1340).to_bytes(2, "little")
    frame[108] = frame[656] = 1
    frame[4100:4104] = (-57).to_bytes(4, "little", signed=True)
    assert _spe(bytes(frame))[0] == -57
    with pytest.raises(ValueError, match="frame"):
        _spe(bytes(frame[:-1]))
    frame[108] = 0
    with pytest.raises(ValueError, match="frame"):
        _spe(bytes(frame))


def test_key_and_grid_checks():
    row = ("ftir", [2, 1], [-1, np.nan], {"observation_id": "one"})
    assert np.isnan(_packs([row])[0][1][0, 1])
    with pytest.raises(ValueError, match="Duplicate"):
        _packs([row, row])
    with pytest.raises(ValueError, match="grid"):
        _packs([("other", [1, 1], row[2], row[3])])
    with pytest.raises(ValueError, match="shape"):
        _packs([("other", [3, 2, 1], row[2], row[3])])


def test_membrane_alignment(tmp_path):
    paths = [tmp_path / name for name in ("Chit.dpt", "Chit-LAC.dpt")]
    for p in paths:
        p.write_text("2000.0,0.5\n1999.0,0.2\n1998.0,0.6\n")
    blocks = read(paths, "chitin_laccase_ftir")
    assert blocks[0][3].treatment.tolist() == ["Chit", "Chit-LAC"]
    with pytest.raises(ValueError, match="Duplicate"):
        read(paths[:1] * 2, "chitin_laccase_ftir")
