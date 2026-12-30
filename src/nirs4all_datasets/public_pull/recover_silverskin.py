"""Apply the revised coffee silverskin annotations only after full v3/v5 agreement on X and moisture."""

from __future__ import annotations

import numpy as np
import pandas as pd


def _check(valid, message):
    if not valid:
        raise ValueError(message)


def _revised(x, axis, frame, data):
    heading = "Moisture content (%wet basis)"
    _check(len(frame) == len(data) and np.array_equal(frame.workbook_row, np.arange(2, len(data) + 2)), "Silverskin workbook row mismatch")
    _check(data.columns[13] == heading and np.array_equal(data.columns[14:].to_numpy(dtype=float), axis), "Silverskin grid mismatch")
    _check(np.array_equal(data.iloc[:, 14:].to_numpy(dtype=float), x), "Silverskin spectral rows changed")
    _check(np.array_equal(data[heading], frame.moisture_wet_basis), "Silverskin moisture changed")

    # Retain all original indicator columns and Treatment as v3 metadata.
    expected = frame.Treatment.str.replace("T(15ºC)", "T(20ºC)", regex=False).str.replace("T(35ºC)", "T(32ºC)", regex=False).str.replace("-ED-24", "-ED-F(24h)", regex=False)
    _check(np.array_equal(expected, data.Treatment), "Unexpected silverskin treatment revision")
    old = ["Washed", "Semi-dry", "ED", "T(15ºC)", "T(25ºC)", "T(35ºC)", "F(12h)", "F(24h)", "F(48h)"]
    new = ["Washed", "Semi-dry", "ED", "T(20ºC)", "T(25ºC)", "T(32ºC)", "F(12h)", "F(24h)", "F(48h)"]
    _check(np.array_equal(frame[old], data[new]), "Unexpected silverskin indicator revision")
    flags = data[["Castillo", "Caturra", "Colombia"]]
    _check(flags.isin([0, 1]).all().all() and flags.sum(axis=1).eq(1).all(), "Invalid v5 cultivar encoding")
    cultivar = flags.idxmax(axis=1)
    _check(cultivar.eq(data.Treatment.str.split("-").str[1]).all(), "Conflicting v5 cultivar")
    known = frame.coffee_cultivar.notna().to_numpy()
    _check(np.array_equal(frame.coffee_cultivar.to_numpy()[known], cultivar.to_numpy()[known]), "Prior cultivar disagreement")
    revised = frame.copy()
    revised["coffee_cultivar"] = cultivar.to_numpy()
    revised["fermentation_temperature"] = data[new[2:6]].idxmax(axis=1).map({"T(20ºC)": 20, "T(25ºC)": 25, "T(32ºC)": 32}).to_numpy()
    return revised


def update(paths, blocks):
    """Match all readings in workbook order. Duplicate scans never serve as join keys."""
    ((name, x, axis, frame),) = blocks
    data = pd.read_excel(paths[-1], sheet_name="Raw_data")
    _check(data.shape == (420, 914), "Unexpected silverskin v5 matrix")
    revised = _revised(x, axis, frame, data)
    _check(revised.coffee_cultivar.value_counts().to_dict() == {"Caturra": 140, "Colombia": 140, "Castillo": 140}, "Unexpected cultivar counts")
    _check(revised.fermentation_temperature.value_counts().to_dict() == {20: 120, 25: 120, 32: 120}, "Unexpected silverskin temperature counts")
    _check(np.array_equal(revised.fermentation_temperature.isna(), frame.ED.eq(1)), "Silverskin ED setpoint")
    return [(name, x, axis, revised)]
