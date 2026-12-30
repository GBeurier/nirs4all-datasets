"""Offline checks for chemical spectra, units and component order."""

from zipfile import ZipFile

import numpy as np
import pytest

from nirs4all_datasets.public_pull.measured_chemical import _calibration, read_blocks


@pytest.mark.parametrize(("system", "components", "expected"), [("acetone_methanol", "['methanol', 'acetone']", 0.1), ("diethylether_cyclopentane", "['diethylether', 'cyclopentane']", 0.9)])
def test_liquid_calibration_respects_paper_order(system, components, expected):
    row = {"Spectrum file path": "sample", "Mole fractions [-]": "[0.9,0.1]", "Components": components}
    assert _calibration(system, row) == ("sample", expected)
    row["Mole fractions [-]"] = "[0.9,0.11]"
    with pytest.raises(ValueError, match="liquid mole fractions"):
        _calibration(system, row)


def test_vle_does_not_transfer_component_order():
    row = {"Spectrum file path": "sample", "Mole fractions [-]": "[0.1,0.9]", "Components": "['methanol', 'acetone']"}
    with pytest.raises(ValueError, match="component order"):
        _calibration("diethylether_cyclopentane", row)


def test_chemical_rejects_missing_archives(tmp_path):
    with pytest.raises(ValueError, match="Sargassum archives"):
        read_blocks([tmp_path / "standards.zip"], {"layout": "sargassum"})
    with pytest.raises(ValueError, match="missing SERS archive"):
        read_blocks([], {"layout": "sers"})


def test_chemical_rejects_simulation_only(tmp_path):
    path = tmp_path / "simulation.zip"
    with ZipFile(path, "w") as a:
        a.writestr("4-molecule.xlsx", b"fixture")
    with pytest.raises(ValueError, match="antibiotic inventory"):
        read_blocks([path], {"layout": "antibiotics"})


def test_cleaner_keeps_percent_extrema_and_rejects_wrong_scale(tmp_path, monkeypatch):
    import nirs4all_formats as formats

    path = tmp_path / "cleaner.dx"
    path.write_bytes(b"##TITLE=MZ100722EX")
    signal = {"unit": "TRANSMITTANCE", "axis": {"unit": "cm-1", "values": np.linspace(399.2649, 4000.364, 1868)}, "values": np.linspace(65.20, 100.65, 1868)}
    monkeypatch.setattr(formats, "open_bytes", lambda *_: [{"signals": {"signal": signal}}])
    ((_, x, _, m),) = read_blocks([path], {"layout": "cleaner"})
    assert x.max() == 100.65 and m.material_code.tolist() == ["MZ100722EX"]
    signal["values"] /= 100
    with pytest.raises(ValueError, match="JCAMP scaling"):
        read_blocks([path], {"layout": "cleaner"})
