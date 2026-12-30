"""Synthetic archives exercise key-based reconciliation and rejection paths."""

import io
import tarfile

import numpy as np
import pytest

from nirs4all_datasets.public_pull.priority_d import read


def _write(path, files):
    with tarfile.open(path, "w:gz") as archive:
        for name, value in files:
            info = tarfile.TarInfo("Spectroscopy dataset/" + name)
            if value is None:
                info.type = tarfile.SYMTYPE
                info.linkname = "bad"
                archive.addfile(info)
            else:
                data = value.encode("ascii")
                info.size = len(data)
                archive.addfile(info, io.BytesIO(data))


def _files():
    head = (
        "Light source angles/Degree,45\nLight source distance/dm,5\n"
        "Detection angles/Degree,15\nDetection distance/dm,5\n"
        "Detection azimuth angles/Degree,0\nGranularity/mm,8mm\nWavelength/nm,\n"
    )
    doc = "\nBase type:Rock\nProducer:Mine\nSpectrograph:Test\nXRF:SiO2 "
    return [
        ("Spectrum/B.csv", head + "1000,3\n1001,4\n"),
        ("Spectrum/A.csv", head + "1000,1\n1001,2\n"),
        ("Documentation/A.txt", "Type:A" + doc + "20%"),
        ("Documentation/B.txt", "Type:B" + doc + "30%"),
        ("Analysis/ICA.csv", "Type,Fcad,Vad,Aad,Mad\n"),
        (
            "Analysis/XRF.csv",
            "Type,SiO2,Al2O3,Fe2O3,K2O,MgO,Na2O,CaO,Substrate\nA,20,-,-,-,-,-,-,-\nB,31,-,-,-,-,-,-,-\n",
        ),
    ]


def test_coal_key_join_and_conflict(tmp_path):
    p = tmp_path / "rock.tgz"
    _write(p, _files())
    ((_, x, _, m),) = read([p], "coal_multiangle")
    np.testing.assert_array_equal(x, [[3, 4], [1, 2]])
    assert list(m.sample_id) == ["B", "A"]
    assert np.isnan(m.SiO2.iloc[0]) and m.SiO2.iloc[1] == 20


def test_coal_wrong_keys_same_count(tmp_path):
    p = tmp_path / "rock.tgz"
    files = _files()
    name, s = files[-1]
    files[-1] = (name, s.replace("B,31", "C,31"))
    _write(p, files)
    with pytest.raises(ValueError, match="Unmatched assay type"):
        read([p], "coal_multiangle")


@pytest.mark.parametrize(
    "bad", [("../outside.txt", ""), ("Spectrum/link.csv", None), ("Spectrum/A.csv", "")]
)
def test_coal_unsafe_members(tmp_path, bad):
    p = tmp_path / "rock.tgz"
    _write(p, [*_files(), bad])
    with pytest.raises(ValueError, match="archive member"):
        read([p], "coal_multiangle")
