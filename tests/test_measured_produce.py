"""Offline regression tests for produce layouts and source-identity boundaries."""

from itertools import product
from zipfile import ZipFile

import numpy as np
import pandas as pd
import pytest

from nirs4all_datasets.public_pull.measured_produce import _milk_matrix, read_blocks


def test_shrimp_keeps_repeated_source_number_without_repair(tmp_path):
    p = tmp_path / "shrimp.zip"
    head = pd.DataFrame(
        {
            "sample no.": np.arange(1, 257),
            "dataset type": np.repeat([0, 1], 128),
            "Storage day": np.repeat(np.arange(8), 32),
            "TVB-N": np.arange(256),
            "Freshness label": np.repeat([0, 1, 0, 1], [70, 58, 69, 59]),
        }
    )
    head.loc[185, "sample no."] = 184
    data = pd.concat([head, pd.DataFrame(np.zeros((256, 443)), columns=np.arange(1, 444))], axis=1)
    with ZipFile(p, "w") as archive:
        archive.writestr("codes_data/data/Meanspectra.csv", data.to_csv(index=False))
    ((_, x, grid, meta),) = read_blocks([p], {"layout": "shrimp"})
    assert x.shape == (256, 443)
    np.testing.assert_array_equal(grid, np.arange(1, 444))
    assert meta.observation_id.is_unique
    assert "sample_id" not in meta
    assert meta.loc[meta.sample_number == "184", "csv_row"].tolist() == [185, 187]


def test_coconut_keeps_wavelength_and_nominal_water(tmp_path, monkeypatch):
    labels = list(product(["Coconut milk from traditional market", "Instant coconut milk "], [0, 10, 20]))
    axis = 1e7 / np.linspace(1e7 / 2501.4232792, 1e7 / 4000.2184615, 729)
    data = pd.DataFrame(np.zeros((42, 729)), columns=axis)
    data.insert(0, "Add water (%)", [v for _, v in labels] * 7)
    data.insert(0, "Coconut milk type", [v for v, _ in labels] * 7)
    monkeypatch.setattr(pd, "read_excel", lambda *args, **kwargs: data)
    ((_, _, returned, meta),) = read_blocks([tmp_path / "milk.xlsx"], {"layout": "coconut"})
    np.testing.assert_array_equal(axis, returned)
    assert meta.added_water.value_counts().eq(14).all()
    assert "sample_id" not in meta
    data.iloc[0, 1] = 100
    with pytest.raises(ValueError, match="coconut design"):
        read_blocks([tmp_path / "milk.xlsx"], {"layout": "coconut"})


def test_oil_files_are_aliquots_and_auxiliary_spectra(tmp_path):
    p = tmp_path / "oils.zip"
    pair = "Wavelength,Intensity\n" + "".join(f"{n},1\n" for n in range(1024, 0, -1))
    with ZipFile(p, "w") as archive:
        for oil, day in product("ABCDE", [0, 4, 9, 18, 27, 53]):
            archive.writestr(f"Journal Data/Oil_{oil}/{oil}-{day}d 2022 December 05 12_00_00.csv", pair)
        archive.writestr("Journal Data/Sensor Signal 2022 November 29 09_53_24.csv", pair)
        archive.writestr("Journal Data/TransmittanceData_CWL525_Grating1200_Slit25_Frames15.csv", pair)
    ((_, x, _, meta),) = read_blocks([p], {"layout": "olive"})
    assert x.shape == (30, 1024)
    assert meta.sample_id.nunique() == 30
    assert meta.groupby("oil_code").ageing_days.nunique().eq(6).all()


def test_milk_rejects_within_scan_reference_conflicts():
    frame = pd.DataFrame(
        {
            "source_column_1based": [1, 2, 1, 2],
            "wavenumber_cm_1": [2, 1, 2, 1],
            "absorbance_AU": [0.1, 0.2, 0.3, 0.4],
            "source_mat_sha256": "a",
            "wavenumber_units": "cm^-1",
            "absorbance_units": "AU",
            "kjeldahl_protein_percent": [1.0, 1.0, 2.0, 2.0],
        }
    )
    x, _, meta = _milk_matrix(frame, (2, 2))
    assert meta.kjeldahl_protein_percent.tolist() == [1, 2]
    np.testing.assert_array_equal(x, [[0.1, 0.2], [0.3, 0.4]])
    frame.loc[2, "kjeldahl_protein_percent"] = 3
    with pytest.raises(ValueError, match="inconsistent milk"):
        _milk_matrix(frame, (2, 2))


def test_apple_refuses_missing_opus_pair(tmp_path):
    p = tmp_path / "fruit.zip"
    with ZipFile(p, "w") as archive:
        archive.writestr("001n0.csv", "1,0.2")
    with pytest.raises(ValueError, match="apple OPUS and CSV key coverage"):
        read_blocks([p], {"layout": "apples"})


def test_glucan_loader_only_uses_cached_values(tmp_path, monkeypatch):
    import openpyxl

    p = tmp_path / "glucans.zip"
    with ZipFile(p, "w") as archive:
        archive.writestr("FTIR_data_alex_k_030721.xlsm", b"fixture")

    def check_options(stream, **kwargs):
        assert stream.read() == b"fixture"
        assert kwargs == {"read_only": True, "data_only": True, "keep_links": False, "keep_vba": False}
        raise ValueError("checked workbook policy")

    monkeypatch.setattr(openpyxl, "load_workbook", check_options)
    with pytest.raises(ValueError, match="checked workbook policy"):
        read_blocks([p], {"layout": "glucans"})
