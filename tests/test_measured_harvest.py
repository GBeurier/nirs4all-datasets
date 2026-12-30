"""Offline source identity and channel boundaries for the food readers."""

from itertools import product

import numpy as np
import pandas as pd
import pytest

from nirs4all_datasets.public_pull.measured_harvest import read_blocks


def test_blueberry_device_scoped_keys_and_consistent_taste(tmp_path):
    p = tmp_path / "blueberry.csv"
    keys = list(product(range(1, 51), range(1, 4), range(1, 4), range(1, 4)))
    fields = pd.DataFrame(keys, columns=["Sample_number", " Measuring_side", "Device_number", "Replicate_number"])
    fields.insert(2, "Taste_character", (fields.Sample_number + fields.Device_number) % 4 + 1)
    data = pd.concat([fields, pd.DataFrame(np.zeros((1350, 400)), columns=[f"X{i}" for i in range(1, 401)])], axis=1)
    data.to_csv(p, index=False)
    ((_, x, pixels, meta),) = read_blocks([p], {"layout": "blueberry"})
    assert x.shape == (1350, 400)
    np.testing.assert_array_equal(pixels, np.arange(1, 401))
    assert meta.sample_id.nunique() == 150
    assert meta.observation_id.is_unique
    assert set(meta.taste) == {"sweet", "neutral", "lightly sour", "sour"}
    data.loc[0, "Taste_character"] = 1
    data.to_csv(p, index=False)
    with pytest.raises(ValueError, match="fruit labels"):
        read_blocks([p], {"layout": "blueberry"})


def test_garlic_hour_and_off_grid_coordinates(tmp_path):
    p = tmp_path / "garlic.dat"
    keys = [(hour, number) for hour in range(0, 9, 2) for number in range(1, 6)]
    axis = np.linspace(501.300411208169, 2000.61838417902, 359)
    axis[1] += 0.1
    data = pd.DataFrame(np.zeros((25, 359)), columns=axis)
    data.insert(0, "", [("C.GAR" if h == 0 else f"E.GAR.{h}") + f"_{n}" for h, n in keys])
    data["Hour"] = [h for h, _ in keys]
    data.to_csv(p, sep="\t", index=False)
    ((_, x, returned, meta),) = read_blocks([p], {"layout": "garlic"})
    assert x.shape == (25, 359)
    np.testing.assert_array_equal(returned, axis)
    assert meta.Hour.value_counts().eq(5).all()
    data.loc[0, "Hour"] = 8
    data.to_csv(p, sep="\t", index=False)
    with pytest.raises(ValueError, match="exposure"):
        read_blocks([p], {"layout": "garlic"})


def test_coffee_requires_distinct_files(tmp_path):
    with pytest.raises(ValueError, match="coffee files"):
        read_blocks([tmp_path / "same.xlsx"] * 5, {"layout": "parchment_coffee"})


def test_metabeau_year_scopes_and_berry_volume_mask(tmp_path, monkeypatch):
    stage_codes = ["G1", "G2", "G3", "L4", "L5", "S6", "S7", "R8", "R9", "R10", "Sh11"]
    stage = [stage_codes[j % 4] if j < 77 else stage_codes[4 + j % 7] for j in range(153)]
    year = ["2019"] * 77 + ["2018"] * 76
    codes = list(map(str, range(77))) + list(map(str, range(63, 139)))
    samples = [f"{k}_{y}" for k, y in zip(codes, year, strict=True)]
    m = pd.DataFrame({"ID": samples, "sample": samples, "berry": codes, "sample_ID": codes, "year": year, "daf": "1", "expert_stage": stage, "selection": ["Y"] * 125 + ["N"] * 28, "rna": "N", "berry_volume": ["NA"] * 8 + ["2"] * 145})
    for k in ("glucose", "fructose", "tartaric", "malic", "shikimic", "sum_GF", "ratio_MT", "ratio_GF", "K"):
        m["hplc_" + k] = "2" if k == "sum_GF" else "1"
    channels = pd.DataFrame(np.zeros((153, 2151)), columns=[f"NIRS.{i}" for i in range(350, 2501)])
    data = pd.concat([m, channels], axis=1)
    monkeypatch.setattr("nirs4all_datasets.public_pull.measured_harvest.table", lambda *args, **kwargs: data)
    ((_, _, _, meta),) = read_blocks([tmp_path / "berries.csv"], {"layout": "metabeau"})
    assert meta.sample_id.is_unique
    assert meta.berry_volume.isna().sum() == 8
    data.loc[0, "year"] = "2018"
    with pytest.raises(ValueError, match="year"):
        read_blocks([tmp_path / "berries.csv"], {"layout": "metabeau"})


def test_chilli_common_grid_and_repeated_headers(tmp_path, monkeypatch):
    axis = np.linspace(650.4205, 3999.4335, 1798)
    axis[27:1637] = np.linspace(700.7395, 3699.3828, 1610)
    labels = [f"{v}Sd_{dose}(a)" for v in ("GM", "UT", "BM") for dose in ("0.1", "0.2", "0.4", "0.6", "1.0") if (v, dose) != ("BM", "1.0") for _ in range(6)]
    varieties = ("KT", "JP", "WH", "UT", "BM", "CH", "GM")
    pure_labels = [f"{v}{j}" for v in varieties for j in range(1, 9)]
    pure = pd.DataFrame([["Wavenumber", *pure_labels], ["cm-1", *(["%"] * 56)], [None, *np.repeat(np.arange(1, 8), 8)], [None, *(["Intensity"] * 56)]])
    other = pd.DataFrame([[None, *labels], ["Wavenumber", *(["Intensity"] * 84)]])
    sheets = {}
    for key, header, grid in (("Pure_RcP", pure, axis[27:1637]), ("RcP_Adulterted_with_SudanIV", other, axis)):
        values = np.zeros((len(grid), len(header.columns)))
        values[:, 0] = grid
        sheets[key] = pd.concat([header, pd.DataFrame(values)], ignore_index=True)
    monkeypatch.setattr(pd, "read_excel", lambda *args, **kwargs: sheets)
    blocks = read_blocks([tmp_path / "chilli.xlsx"], {"layout": "chilli"})
    assert blocks[0][3].observation_id.nunique() == 84
    assert blocks[0][3].native_label.nunique() == 14
    sheets["Pure_RcP"].iloc[5, 0] += 0.1
    with pytest.raises(ValueError, match="common support"):
        read_blocks([tmp_path / "chilli.xlsx"], {"layout": "chilli"})
