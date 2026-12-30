"""Origin readers for urban image spectra and thermal marine debris signatures."""
from __future__ import annotations

import io
import re
import shutil
import tempfile
from pathlib import Path
from typing import cast

import numpy as np
import pandas as pd


def _check(ok, message):
    if not ok:
        raise ValueError(message)


def _urban(paths):
    import nirs4all_formats as formats

    by_name = {p.name: p for p in paths}
    _check(len(paths) == 3 and set(by_name) == {"DLR.hdr", "DLR.sli", "lut.csv"}, "Missing or ambiguous ENVI companion")
    _check(by_name["DLR.sli"].stat().st_size == 5102 * 113 * 4, "Invalid binary dimensions")
    with tempfile.TemporaryDirectory() as work:
        for name in ("DLR.hdr", "DLR.sli"):
            shutil.copyfile(by_name[name], Path(work) / name)
        header = Path(work) / "DLR.hdr"
        _check(any(p["format"] == "envi-sli" for p in formats.probe_path(header)), "Expected spectral library")
        records = formats.open_recordset(header)
        _check(records.signal_names() == ["spectrum"], "Unexpected channels")
        x, axis = records.to_numpy(signal="spectrum")
        _check(str(records.records[0].signals["spectrum"].axis.unit) == "um", "Expected micrometres")
        names = [r.metadata["sample_id"] for r in records.records]
        text = header.read_text(encoding="utf-8-sig")
    # The format reader owns the binary projection. Check the three parallel
    # class lists against a join to the independently supplied codebook.
    fields = {k.strip(): [v.strip() for v in group.split(",")] for k, group in re.findall(r"^(.+?) = \{(.*)\}", text, re.M)}
    _check(names == fields["spectra names"] and len(set(names)) == len(names), "Spectrum order")
    _check(x.shape == (5102, 113) and np.array_equal(axis, np.asarray(fields["wavelength"], dtype=float)) and np.all(np.diff(axis) > 0), "Native image grid")
    _check(np.array_equal(np.asarray(fields["fwhm"],float),np.full(113,0.015)), "Bandpass changed")
    lut = pd.read_csv(by_name["lut.csv"], dtype=str, na_filter=False).set_index("lc_old")
    _check(lut.index.is_unique, "Ambiguous class lookup")
    metadata = pd.DataFrame({"observation_id": names, "lc_old": [k.split()[0] for k in names]})
    metadata = metadata.join(lut, on="lc_old", validate="m:1")
    _check(metadata.description.notna().all(), "Undefined class")
    for col in ("EAGLE_LCC", "GENLIB_LCH_BuC_MG", "GENLIB_LCH_BuC_AMT"):
        _check(metadata[col].tolist() == fields[col], "Header and lookup table disagree")
        metadata[col] = metadata[col].replace("", np.nan)
    metadata["native_axis_unit"] = "micrometre"
    return [("HyMap", x, axis, metadata)]


def _chiloe(paths):
    (path,) = paths
    header, data = path.read_text(encoding="utf-8-sig").split("*/\n", 1)
    grid = np.arange(6000, 14501, 25)
    parameters = re.findall(r"Thermal infrared reflectance at (\d+) nm .*?\(HyLogger-3\)", header)
    _check(np.array_equal(np.asarray(parameters,int), grid), "Reflectance parameters")
    table = pd.read_csv(io.StringIO(data), sep="\t", dtype=str, na_filter=False)
    _check(list(table.columns[5:]) == [f"TIR {w} nm" for w in grid], "Thermal columns")
    meta = table.iloc[:, :5].copy()
    events = dict(re.findall(r"(Chiloe_\w+) \([^\n]+?Beach: ([^\n]+)", header))
    _check(len(meta) == 76 and len(events) == 61 and set(meta.Event) == set(events), "Unmatched event")
    _check(meta["Sample ID"].is_unique and ("Chiloe_" + meta["Event 2"]).equals(meta.Event), "Invalid sample key")
    name = meta["Sample ID"].str.extract(r"^([^_]+)(?:_(inside|outside))?$")
    _check(name[0].equals(meta["Event 2"]) and name[1].notna().sum() == 30, "Unrecognized subsample")
    meta.insert(0, "observation_id", meta["Sample ID"])
    meta["beach"] = meta.Event.map(events)
    meta["surface"] = name[1]
    meta["event_prefix"] = name[0].str.replace(r"\d+$", "", regex=True)
    return [("Thermal infrared", table.iloc[:,5:].to_numpy(dtype=float), grid.astype(float), meta)]


def read_blocks(paths: list[Path], spec: dict) -> list:
    """Read the exact source representation, rejecting unknown layouts."""
    return cast(list, {"urban": _urban, "chiloe": _chiloe}[spec["layout"]](paths))
