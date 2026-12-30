"""Reconstruct versioned fruit, coffee, chilli and garlic measurements from origin tables."""

from __future__ import annotations

from pathlib import Path
from typing import cast

import numpy as np
import pandas as pd

from nirs4all_datasets.public_pull.measured import keyed, require, spectrum, table


def _blueberries(path):
    frame = table(path)
    frame.columns = frame.columns.str.strip()
    fields = ["Sample_number", "Measuring_side", "Taste_character", "Device_number", "Replicate_number"]
    require(frame.columns[:5].tolist() == fields, "blueberry measurement schema")
    x, pixels = spectrum(frame, 5, prefix="X")
    require(np.array_equal(pixels, np.arange(1, 401)), "expected LinkSquare pixel numbers")
    m = frame[fields].copy()
    for field, count in zip(fields, (50, 3, 4, 3, 3), strict=True):
        require(set(m[field]) == set(map(str, range(1, count + 1))), f"unexpected blueberry {field}")
    m["sample_id"] = m.Device_number + ":" + m.Sample_number
    m["reading"] = m.sample_id + ":" + m.Measuring_side + ":" + m.Replicate_number
    m["face"] = m.Measuring_side.map({"1": "top", "2": "bottom", "3": "side"})
    m["taste"] = m.Taste_character.map({"1": "sweet", "2": "neutral", "3": "lightly sour", "4": "sour"})
    groups = m.groupby("sample_id")
    require(groups.ngroups == 150 and groups.size().eq(9).all() and groups.taste.nunique().eq(1).all(), "incomplete or conflicting fruit labels")
    return [("LinkSquare pixels", x, pixels, keyed(m, "reading", False))]


def _metabeau(path):
    frame = table(path, sep=";")
    fields = ["ID", "sample", "berry", "sample_ID", "year", "daf", "expert_stage", "selection", "rna", "berry_volume"]
    assays = ["hplc_glucose", "hplc_fructose", "hplc_tartaric", "hplc_malic", "hplc_shikimic", "hplc_sum_GF", "hplc_ratio_MT", "hplc_ratio_GF", "hplc_K"]
    require(frame.columns[:19].tolist() == fields + assays, "MetabEAU analytical schema")
    x, axis = spectrum(frame, 19, prefix="NIRS.")
    require(len(x) == 153 and np.array_equal(axis, np.arange(350, 2501)), "MetabEAU grid")
    m = frame[fields + assays].copy()
    require(m["sample"].eq(m.sample_ID + "_" + m.year).all() and m.ID.is_unique and m.sample_ID.nunique() == 139, "invalid year and sample code")
    stages = {"2018": {"L5", "S6", "S7", "R8", "R9", "R10", "Sh11"}, "2019": {"G1", "G2", "G3", "L4"}}
    require({y: set(g.expert_stage) for y, g in m.groupby("year")} == stages, "unexpected MetabEAU stages")
    require(m.berry_volume.eq("NA").sum() == 8 and m.selection.eq("Y").sum() == 125, "unexpected berry masks or selection")
    m["berry_volume_raw"] = m.berry_volume
    m["berry_volume"] = m.berry_volume.replace("NA", np.nan).astype(float)
    m[assays] = m[assays].astype(float)
    require(np.isfinite(m[assays].to_numpy()).all(), "invalid MetabEAU reference")
    # Keep the original three derived values, including their different rounding precisions.
    require(
        np.allclose(m.hplc_sum_GF, m.hplc_glucose + m.hplc_fructose, atol=0.100001, rtol=0)
        and np.allclose(m.hplc_ratio_GF, m.hplc_glucose / m.hplc_fructose, atol=5e-8, rtol=0)
        and np.allclose(m.hplc_ratio_MT, m.hplc_malic / m.hplc_tartaric, atol=0.051, rtol=0),
        "inconsistent MetabEAU sums or ratios",
    )
    return [("Syrah single berries", x, axis, keyed(m.rename(columns={"sample_ID":"berry_sample_code"}), "sample"))]


def _coffee(files):
    # The long water sorption table has its own support and no spectral key.
    sorption = pd.read_excel(files["Experimental Water Sorption Isotherms.xlsx"], sheet_name="Water Sorption Isotherms")
    require(sorption.shape == (1610, 7) and sorption.columns[:3].tolist() == ["Postharvest method", "Replicate", "Zone"], "sorption table")
    result = []
    for material in ("Green", "Parchment"):
        for process in ("Wet-processed", "Semi-dry-processed"):
            name = material + ", " + process
            filename = material + " " + process.replace("dry-", "dry ") + "_ATR-FTIR spectra.xlsx"
            frame = pd.read_excel(files[filename], sheet_name=name, decimal=",")
            labels = [f"{process}_{number}.{rep}" for number in range(1, 10) for rep in range(1, 4)]
            require(frame.columns.tolist() == ["Wavenumber (cm^-1)", *labels], "unexpected coffee sample or replicate")
            axis = frame.iloc[:, 0].to_numpy(float)
            x = frame.iloc[:, 1:].to_numpy(float).T
            require(x.shape == (27, 900) and np.allclose(np.diff(axis), 3.7273375, atol=6e-7, rtol=0), "unexpected coffee grid")
            require((axis[0], axis[-1]) == (648.556784, 3999.433499) and (not result or np.array_equal(result[0][2], axis)), "different coffee coordinates")
            m = pd.DataFrame({"native_label": labels, "fraction": material, "postharvest": process})
            m[["sample_number", "replicate"]] = m.native_label.str.extract(r"_(\d)\.(\d)$")
            m["sample_id"] = name + ":" + m.sample_number
            m["reading"] = m.sample_id + ":" + m.replicate
            result.append((name, x, axis, keyed(m, "reading", False)))
    return result


def _chilli(path):
    sheets = pd.read_excel(path, sheet_name=None, header=None)
    result = []
    for name, start, shape, bounds in (
        ("RcP_Adulterted_with_SudanIV", 2, (84, 1798), (650.4205, 3999.4335)),
        ("Pure_RcP", 4, (56, 1610), (700.7395, 3699.3828)),
    ):
        frame = sheets[name]
        pure = name == "Pure_RcP"
        require(frame.iloc[0 if pure else 1, 0] == "Wavenumber" and frame.iloc[start - 1, 1:].eq("Intensity").all(), "unexpected chilli header")
        axis = frame.iloc[start:, 0].to_numpy(float)
        x = frame.iloc[start:, 1:].to_numpy(float).T
        require(x.shape == shape and (axis[0], axis[-1]) == bounds and np.all(np.diff(axis) > 0), "unexpected chilli grid")
        m = pd.DataFrame({"native_label": frame.iloc[0, 1:].to_numpy(), "workbook_column": np.arange(len(x)) + 2})
        m["reading"] = name + ":" + m.workbook_column.astype(str)
        m["sudan_status"] = "pure" if pure else "adulterated"
        if pure:
            require(frame.iloc[1, 0] == "cm-1" and frame.iloc[1, 1:].eq("%").all(), "missing chilli units")
            require(np.array_equal(result[0][2][27:1637], axis), "chilli grids differ on their common support")
            m[["variety_code", "source_suffix"]] = m.native_label.str.extract(r"^(KT|JP|WH|UT|BM|CH|GM)([1-8])$")
            m["variety_number"] = frame.iloc[2, 1:].astype(str).to_numpy()
            require(m.variety_code.map(dict(zip(["KT", "JP", "WH", "UT", "BM", "CH", "GM"], "1234567", strict=True))).eq(m.variety_number).all(), "invalid chilli variety code")
        else:
            codes = m.native_label.str.extract(r"^(GM|UT|BM)Sd_(0\.[1246]|1\.0)\(([a-e]?)\)$")
            require(codes.notna().all().all() and codes.groupby([0, 1]).size().eq(6).all(), "unexpected Sudan IV labels")
            m[["variety_code", "dose_code", "source_suffix"]] = codes
        result.append((name, x, axis, keyed(m, "reading", False)))
    return result


def _garlic(path):
    frame = table(path, sep="\t")
    require(frame.columns[0] == "Unnamed: 0" and frame.columns[-1] == "Hour", "garlic DAT schema")
    x, axis = spectrum(frame, 1, -1)
    require(x.shape == (25, 359) and (axis[0], axis[-1]) == (501.300411208169, 2000.61838417902), "garlic Raman grid")
    m = pd.DataFrame({"clove_code": frame.iloc[:, 0], "Hour": frame.Hour.astype(int)})
    expected = {("C.GAR" if h == 0 else f"E.GAR.{h}") + f"_{n}": h for h in range(0, 9, 2) for n in range(1, 6)}
    require(m.clove_code.map(expected).eq(m.Hour).all(), "garlic exposure or sample code")
    return [("Garlic Raman spectra", x, axis, keyed(m, "clove_code"))]


def read_blocks(paths: list[Path], spec: dict) -> list:
    """Read each native table using the pinned layout and preserve source keys."""
    if spec["layout"] == "parchment_coffee":
        files = {path.name: path for path in paths}
        require(len(files) == len(paths) == 5, "incomplete or ambiguous coffee files")
        blocks = _coffee(files)
    else:
        (path,) = paths
        reader = {"blueberry": _blueberries, "metabeau": _metabeau, "chilli": _chilli, "garlic": _garlic}.get(spec["layout"])
        if reader is None:
            raise ValueError("unknown food layout")
        blocks = reader(path)
    require(all(np.isfinite(x).all() for _, x, _, _ in blocks), "invalid food spectrum")
    return cast(list, blocks)
