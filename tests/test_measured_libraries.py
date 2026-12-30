"""Offline ENVI companion, label and thermal event checks with synthetic spectra."""

import numpy as np
import pytest

from nirs4all_datasets.public_pull.measured_libraries import read_blocks


def test_urban_requires_companions_and_complete_binary(tmp_path):
    header, signal, lookup = (tmp_path / name for name in ("DLR.hdr", "DLR.sli", "lut.csv"))
    with pytest.raises(ValueError, match="ENVI companion"):
        read_blocks([header, signal], {"layout": "urban"})
    signal.write_bytes(b"\0" * 113 * 4)
    with pytest.raises(ValueError, match="binary dimensions"):
        read_blocks([header, signal, lookup], {"layout": "urban"})


def test_urban_links_binary_row_to_header_and_lookup(tmp_path):
    header, signal, lookup = (tmp_path / name for name in ("DLR.hdr", "DLR.sli", "lut.csv"))
    axis = np.arange(400, 1530, 10) / 1000
    x = np.zeros((5102, 113), dtype="<f4")
    x[1, 5] = 0.125
    x.tofile(signal)
    fields = {
        "wavelength": axis,
        "fwhm": [0.015] * len(axis),
        "spectra names": [f"{'a' if i % 2 else 'b'} [{i}]" for i in range(len(x))],
        "EAGLE_LCC": ["land", "water"] * 2551,
        "GENLIB_LCH_BuC_MG": ["mineral", "liquid"] * 2551,
        "GENLIB_LCH_BuC_AMT": ["stone", ""] * 2551,
    }
    text = (
        "ENVI\nsamples = 113\nlines = 5102\nbands = 1\nheader offset = 0\nfile type = ENVI Spectral Library\n"
        "data type = 4\ninterleave = bsq\nbyte order = 0\nwavelength units = Micrometers\n"
    )
    header.write_text(text + "".join(f"{key} = {{ {', '.join(map(str, values))} }}\n" for key, values in fields.items()), encoding="utf-8")
    codes = "lc_old,description,EAGLE_LCC,GENLIB_LCH_BuC_MG,GENLIB_LCH_BuC_AMT\na,pool,water,liquid,\nb,path,land,mineral,stone\n"
    lookup.write_text(codes, encoding="utf-8")
    paths = [lookup, signal, header]
    ((_, values, grid, meta),) = read_blocks(paths, {"layout": "urban"})
    np.testing.assert_array_equal(grid, axis)
    np.testing.assert_array_equal(values, x)
    assert meta["observation_id"].iloc[1] == "a [1]"
    assert meta["description"].iloc[:2].tolist() == ["path", "pool"]
    assert meta["GENLIB_LCH_BuC_AMT"].isna().sum() == 2551
    assert meta["native_axis_unit"].eq("micrometre").all()
    lookup.write_text(codes.replace("water", "land"), encoding="utf-8")
    with pytest.raises(ValueError, match="Header and lookup table disagree"):
        read_blocks(paths, {"layout": "urban"})


def test_thermal_parameters_events_and_subsamples(tmp_path):
    path = tmp_path / "synthetic.tsv"
    grid = range(6000, 14501, 25)
    lines = ["/*"]
    lines.extend(f"Chiloe_e{i} (e{i}) Beach: shore{i}" for i in range(61))
    lines.extend(f"Thermal infrared reflectance at {w} nm (HyLogger-3)" for w in grid)
    lines.append("*/")
    lines.append("Event 2\tEvent\tLatitude\tLongitude\tSample ID\t" + "\t".join(f"TIR {w} nm" for w in grid))
    for i in range(61):
        for suffix in (("_inside", "_outside") if i < 15 else ("",)):
            lines.append(f"e{i}\tChiloe_e{i}\t0\t0\te{i}{suffix}\t-0.1" + "\t0" * (len(grid) - 1))
    text = "\n".join(lines)
    path.write_text(text, encoding="utf-8")
    ((_, x, axis, meta),) = read_blocks([path], {"layout": "chiloe"})
    np.testing.assert_array_equal(axis, list(grid))
    assert x.shape == (76, 341) and x[0, 0] == -0.1
    assert meta["surface"].iloc[:2].tolist() == ["inside", "outside"]
    assert meta["surface"].isna().sum() == 46
    assert meta["beach"].iloc[:2].tolist() == ["shore0", "shore0"]
    for token, altered, error in (
        ("6000 nm (HyLogger-3)", "6000 nm (other)", "Reflectance parameters"),
        ("TIR 6025 nm", "TIR 6026 nm", "Thermal columns"),
        ("Chiloe_e1 (e1)", "Chiloe_extra (e1)", "Unmatched event"),
        ("e0_inside", "e0_outside", "Invalid sample key"),
        ("e0_inside", "e0_unknown", "Unrecognized subsample"),
    ):
        path.write_text(text.replace(token, altered, 1), encoding="utf-8")
        with pytest.raises(ValueError, match=error):
            read_blocks([path], {"layout": "chiloe"})
