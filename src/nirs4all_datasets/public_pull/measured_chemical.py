"""Read origin-level spectroscopy for chemical and material collections."""

from __future__ import annotations

import re
from collections import defaultdict
from pathlib import Path
from typing import cast
from zipfile import ZipFile

import numpy as np
import pandas as pd

from nirs4all_datasets.public_pull.measured import keyed, require


def _signal(archive, name, key):
    import nirs4all_formats as formats

    (record,) = formats.open_bytes(Path(name).name, archive.read(name))
    signal = record["signals"][key]
    require(signal["axis"]["unit"] == "cm-1", "unexpected origin axis")
    return np.asarray(signal["axis"]["values"]), np.asarray(signal["values"])


def _sediments(path):
    blocks = []
    labels = None
    with ZipFile(path) as a:
        for mode in ("ATR", "Transmission"):
            base = f"Spectral library_Michael Toffolo/{mode}/"
            stems = sorted(n[:-4] for n in a.namelist() if n.startswith(base) and n.endswith(".SPA"))
            current = [n.removeprefix(base) for n in stems]
            require(len(stems) == 74 and (labels is None or labels == current), "sediment material keys")
            labels = current
            csv = {n[:-4] for n in a.namelist() if n.startswith(base) and n.endswith(".CSV")}
            values = []
            for stem in stems:
                keys = [stem] if stem in csv else [n for n in csv if stem.startswith(n)]
                require(len(keys) == 1, "sediment CSV absent or ambiguous")
                (key,) = keys
                csv.remove(key)
                grid, x = _signal(a, stem + ".SPA", "absorbance")
                if not values:
                    axis = grid
                require(np.array_equal(axis, grid) and len(grid) == 7468, "sediment SPA grid")
                pairs = np.loadtxt(a.open(key + ".CSV"), delimiter=",")
                require(pairs.shape == (7469, 2) and pairs[0, 1] == 0 and abs(pairs[0, 0] - 399.6748) < 1e-5, "sediment CSV padding")
                require(np.allclose(pairs[:0:-1, 0], grid, atol=7e-4, rtol=0) and np.allclose(pairs[:0:-1, 1], x, atol=5.1e-7, rtol=0), "SPA and CSV mismatch")
                values.append(x)
            require(not csv, "unpaired sediment CSV")
            m = pd.DataFrame({"material_label": labels, "optical_mode": mode})
            m["reading"] = mode + ":" + m.material_label
            blocks.append(("Sediments " + mode, np.asarray(values), axis, keyed(m, "reading", False)))
    return blocks


def _cleaner(path):
    import nirs4all_formats as formats

    data = path.read_bytes()
    (rec,) = formats.open_bytes("MZ100722EX.dx", data)
    s = rec["signals"]["signal"]
    require(s["unit"] == "TRANSMITTANCE" and s["axis"]["unit"] == "cm-1" and b"##TITLE=MZ100722EX" in data, "cleaner JCAMP declaration")
    axis = np.asarray(s["axis"]["values"])
    x = np.asarray(s["values"])
    require(len(axis) == 1868 and np.allclose(axis[[0, -1]], [399.2649, 4000.364], rtol=0, atol=0.001) and np.allclose([x.min(), x.max()], [65.20, 100.65], atol=0.005), "cleaner JCAMP scaling")
    return [("Cleaner ATR", x[None, :], axis, keyed(pd.DataFrame({"material_code": ["MZ100722EX"]}), "material_code"))]


def _acid(path):
    blocks = []
    with ZipFile(path) as a:
        for modality, start, count, signal in [("IR", 1000, 23, "absorbance"), ("Raman", 200, 13, "intensity")]:
            base = f"Oh_et_al_2026_data_and_code/{modality}/{modality}_"
            combined = np.loadtxt(a.open(base + "all_concentrations.txt"))
            axis = combined[1:, 0]
            levels = combined[0, 1:]
            require(np.array_equal(axis, np.arange(start, 4001)) and len(np.unique(levels)) == count == len(levels), "HCl matrix")
            names = [n for n in a.namelist() if n.startswith(base) and n.endswith("M.csv")]
            require(len(names) == count, "HCl concentration count")
            m = pd.DataFrame({"reading": [Path(n).stem for n in names], "molarity": [float(n[len(base) : -5]) for n in names], "technique": modality})
            require(set(m.molarity) == set(levels), "HCl concentrations")
            values = []
            for n, level in zip(names, m.molarity, strict=True):
                with a.open(n) as stream:
                    require(stream.readline().decode().strip() == "wavenumber_cm-1," + signal, "HCl signal type")
                    pair = np.loadtxt(stream, delimiter=",")
                column = np.where(levels == level)[0].item() + 1
                require(np.array_equal(pair, combined[1:, [0, column]], equal_nan=True), "HCl matrix and CSV mismatch")
                values.append(pair[:, 1])
            x = np.asarray(values)
            if modality == "Raman":
                require(np.isnan(x[:, [0, -1]]).all(), "HCl unmeasured endpoints")
                axis, x = axis[1:-1], x[:, 1:-1]
            blocks.append(("HCl " + modality, x, axis, keyed(m, "reading", False)))
    return blocks


def _sers(paths):
    blocks = []
    counts = {"4ABT": 90, "AAP": 2, "BT": 50, "MB": 30}
    for path in paths:
        groups = defaultdict(list)
        with ZipFile(path) as a:
            for n in sorted(a.namelist()):
                if not n.endswith(".SPA"):
                    continue
                label = Path(n).stem
                match = re.fullmatch(r"(Ag|Cu|Au)_(4ABT|AAP|BT|MB)_(\d+)(?:nm|_1200)?_(\d+)x(\d+)s_([0-9]+(?:mW|microW))_m(\d+)", label)
                if not match:
                    raise ValueError("SERS file label")
                metal, compound, laser, coadds, seconds, power, index = match.groups()
                grid, x = _signal(a, n, "raman_intensity")
                groups[label.rsplit("_m", 1)[0]].append((grid, x, [label, metal, compound, int(laser), int(coadds), int(seconds), power, index]))
        compound = next(iter(groups.values()))[0][2][2]
        require(sum(map(len, groups.values())) == counts.pop(compound), "SERS archive counts")
        for condition, rows in groups.items():
            axis = rows[0][0]
            require(all(np.array_equal(axis, row[0]) for row in rows), "SERS within-condition axis")
            m = pd.DataFrame([row[2] for row in rows], columns=["reading", "substrate", "compound_code", "laser_nm", "accumulations", "duration_s", "power_token", "scan_code"])
            require(sorted(m.scan_code.astype(int)) == list(range(1, 2 if compound == "AAP" else 11)), "SERS repetition coverage")
            blocks.append((condition, np.asarray([row[1] for row in rows]), axis, keyed(m, "reading", False)))
    require(not counts, "missing SERS archive")
    return sorted(blocks, key=lambda b: b[0])


def _sargassum(paths):
    require(len(paths) == 2, "Sargassum archives")
    standards, samples = sorted(paths, key=lambda p: p.stat().st_size)
    blocks = []
    groups = defaultdict(list)
    with ZipFile(samples) as a:
        for name in sorted(a.namelist()):
            match = re.fullmatch(r"(Ma2[34])_(CE|SB)_(\d\dd|NDS)_(\d)([a-e])[.]CSV", name)
            if not match:
                raise ValueError("Sargassum key")
            campaign, kind, stage, number, rep = match.groups()
            block = "Crude extract" if kind == "CE" else "Biomass " + campaign
            groups[block].append((np.loadtxt(a.open(name), delimiter=","), [name[:-4], name[:-5], campaign, kind, stage, number, rep]))
    for block, count in [("Crude extract", 24), ("Biomass Ma23", 72), ("Biomass Ma24", 6)]:
        spectra, rows = zip(*groups[block], strict=True)
        pairs = np.asarray(spectra)
        require(pairs.shape == (count, 7261, 2) and (pairs[:, :, 0] == pairs[0, :, 0]).all(), "Sargassum grid")
        m = pd.DataFrame(rows, columns=["reading", "sample_id", "campaign_code", "material_code", "stage_code", "sample_number", "repeat_code"])
        require(m.groupby("sample_id").repeat_code.nunique().eq(3).all(), "Sargassum triplicates")
        blocks.append((block, pairs[:, :, 1], pairs[0, :, 0], keyed(m, "reading", False)))
    with ZipFile(standards) as a:
        values = []
        labels = []
        for name in sorted(n for n in a.namelist() if n.endswith(".SPA")):
            grid, x = _signal(a, name, "absorbance")
            if not values:
                axis = grid
            require(np.array_equal(grid, axis), "standard SPA axes")
            label = Path(name).stem
            csv_label = "Sodium citrate" if label == "Citrate" else label
            for csv in [n for n in a.namelist() if n.endswith("/" + csv_label + ".CSV")]:
                pairs = np.loadtxt(a.open(csv), delimiter=",")
                require(np.allclose(pairs[::-1, 1], x, rtol=0, atol=6e-8) and np.allclose(pairs[::-1, 0], grid, rtol=0, atol=0.002), "standard CSV and SPA mismatch")
            if name[:-3] + "JDX" in a.namelist():
                jaxis, jx = _signal(a, name[:-3] + "JDX", "signal")
                require(np.allclose(jx[::-1], x, rtol=0, atol=1e-8) and np.allclose(jaxis[::-1], axis, rtol=0, atol=0.004), "standard JCAMP and SPA mismatch")
            values.append(x)
            labels.append(label)
        require(sorted(labels) == ["Calcium lactate", "Citrate", "Sodium alginate"], "Sargassum measured standards")
        blocks.append(("Measured standards", np.asarray(values), axis, keyed(pd.DataFrame({"reading": labels}), "reading")))
    return blocks


def _antibiotics(paths):
    require(len(paths) in (1, 2), "antibiotic archive")
    path = max(paths, key=lambda p: p.stat().st_size)
    blocks = []
    with ZipFile(path) as a:
        names = a.namelist()
        model = next(n for n in names if "4-molecule" in n)
        require(len(names) == 8 and sum("Theoretical" in n for n in names) == 2, "antibiotic inventory")
        if len(paths) == 2:
            require(next(p for p in paths if p != path).read_bytes() == a.read(model), "antibiotic simulation origin mismatch")
        for laser in (0, 488, 532, 633, 1064):
            prefix = f"{laser} nm " if laser else "Average experimental IR"
            (n,) = [n for n in names if Path(n).name.startswith(prefix)]
            d = pd.read_excel(a.open(n), header=None, engine="openpyxl")
            channels = {}
            if laser in (488, 633):
                for _, series in d.items():
                    match = re.fullmatch(r"x0 = ([0-9.]+)\ndx = (-[0-9.]+) \(cm-1\)", series.iloc[1])
                    if not match:
                        raise ValueError("microscope Raman axis parameters")
                    start, step = map(float, match.groups())
                    y = series.iloc[2:].dropna().to_numpy(float)
                    require(series.iloc[2 : 2 + len(y)].notna().all(), "nontrailing gaps in Raman columns")
                    grid = start + step * np.arange(len(y))
                    channels.setdefault(len(y), []).append((series.iloc[0], grid, y))
            elif laser == 532:
                for j in range(0, d.shape[1], 2):
                    require(d.iloc[1, j] == "cm-1" and d.iloc[2, j] == d.iloc[2, j + 1], "Raman pair labels")
                    channels.setdefault(1000, []).append((d.iloc[2, j], d.iloc[3:, j].to_numpy(float), d.iloc[3:, j + 1].to_numpy(float)))
            else:
                start = 1 if laser else 2
                require(d.iloc[0, 0] == ("Raman shift (1/cm)" if laser else "Wavenumber"), "IR or FT-Raman axis")
                if not laser:
                    require(d.iloc[1, 0] == "1/cm" and d.iloc[1, 1:].eq("Absorption (Abs.)").all(), "IR scale")
                for j in range(1, d.shape[1]):
                    channels.setdefault(len(d) - start, []).append((d.iloc[0, j], d.iloc[start:, 0].to_numpy(float), d.iloc[start:, j].to_numpy(float)))
            expected = {0: {1000: 14}, 488: {1198: 2}, 532: {1000: 9}, 633: {988: 7, 2960: 4}, 1064: {2201: 13}}
            require({k: len(rows) for k, rows in channels.items()} == expected[laser], "antibiotic experimental coverage")
            for width, rows in sorted(channels.items()):
                axis = rows[0][1]
                require(all(np.array_equal(axis, r[1]) for r in rows), "antibiotic grid mismatch")
                mode = f"Raman {laser} nm" if laser else "ATR-FTIR"
                m = pd.DataFrame({"molecule_label": [row[0] for row in rows], "mode_label": mode, "laser_nm": laser or np.nan})
                m["reading"] = mode + ":" + m.molecule_label
                blocks.append((mode + f" {width}", np.asarray([row[2] for row in rows]), axis, keyed(m, "reading", False)))
    return blocks


def _calibration(system, row):
    import json

    species = system.split("_")
    if "file name" in row:
        path = row["file name"]
        first, second = (float(row[k]) for k in row if k.startswith("x_"))
        require((system == "acetone_ethanol" and "x_ethanol" in row) or (system == "butylamine_2-pentanone" and "x_pentanone" in row), "liquid calibration headers")
        value = row["x_" + species[0]]
    else:
        path = row["Spectrum file path"]
        names = row["Components"]
        orders = {"acetone_methanol": "['methanol', 'acetone']", "diethylether_cyclopentane": "['diethylether', 'cyclopentane']"}
        require(system in orders and names == orders[system], "liquid component order")
        first, second = json.loads(row["Mole fractions [-]"])
        value = first if species[0] == "diethylether" else second
    require(0 <= value <= 1 and abs(first + second - 1) < 1e-10, "liquid mole fractions")
    return path, float(value)


def _references(a):
    refs = defaultdict(dict)
    for name in sorted(a.namelist()):
        if not re.search(r"/evaluated/(?:liquid_calibration|vapor_calibration|vle_measurements)(?:_initial|_corrected)?[.](?:csv|xlsx)$", name):
            continue
        variant = "initial" if "_initial" in name else "corrected" if "_corrected" in name else "single"
        system = name.split("/")[1]
        table = pd.read_excel(a.open(name), engine="openpyxl") if name.endswith(".xlsx") else pd.read_csv(a.open(name))
        for row in table.to_dict(orient="records"):
            if "/liquid_calibration" in name:
                path, value = _calibration(system, row)
                require(refs[path].get("nominal_x1", value) == value, "inconsistent nominal liquid fraction")
                refs[path]["nominal_x1"] = value
                targets = [path]
            elif "/vapor_calibration" in name:
                path = row["Spectrum file path"]
                refs[path]["component"] = row["Component"]
                refs[path]["nitrogen_fraction"] = row["Nitrogen mole fraction [-]"]
                targets = [path]
            else:
                targets = [row[phase + " spectrum file path"] for phase in ("Liquid", "Vapor")]
                for path in targets:
                    refs[path][variant + "_x1"] = row["x1"]
                    refs[path][variant + "_y1"] = row["y1"]
                    refs[path][variant + "_valid"] = str(row["valid"])
                    refs[path]["equilibrium_time"] = str(row["Time"])
            for path in targets:
                require(path.startswith(system + "/") and "auRaVLE_consistency_data/" + path in a.namelist(), "unknown VLE spectrum")
                if "Temperature [K]" in row:
                    refs[path]["temperature_K"] = row["Temperature [K]"]
                    refs[path]["pressure_Pa"] = row["Pressure [Pa]"]
    require(len(refs) == 407 and sum("nominal_x1" in r for r in refs.values()) == 31, "VLE reference count")
    return refs


def _equilibrium(path):
    raw = defaultdict(list)
    medians = defaultdict(list)
    originals = {}
    groups = defaultdict(list)
    with ZipFile(path) as a:
        refs = _references(a)
        for name in sorted(a.namelist()):
            if "/spectra/" not in name or not name.endswith(".csv"):
                continue
            if "/original_" in name:
                originals[Path(name).name] = name
                continue
            key = (name.split("/")[2], Path(name).stem.split("__", 1)[1].removesuffix("_median"))
            (raw if "/spectra/csv/" in name else medians)[key].append(name)
        require(raw.keys() == medians.keys() and len(originals) == 26, "VLE coverage")
        axes = {}
        for key, files in medians.items():
            require(len(raw[key]) == 3 * len(files), "VLE triplicates")
            run, stage = key
            phase = "vapor" if "vapor" in stage else "liquid"
            for j, median in enumerate(files):
                system = median.split("/")[1]
                triplet = raw[key][3 * j : 3 * j + 3]
                corrected = Path(median).name in originals
                batch = triplet + [originals.pop(Path(median).name, median)] + ([median] if corrected else [])
                reads = []
                for pos, name in enumerate(batch):
                    with a.open(name) as stream:
                        require(stream.readline().strip() == b"Wavenumber,Intensity", "VLE columns")
                        pair = np.loadtxt(stream, delimiter=",")
                    if not axes:
                        axes["single"] = pair[:, 0]
                    require(len(pair) == 2000 and np.allclose(pair[:, 0], axes["single"], rtol=0, atol=2e-12), "VLE Raman grid")
                    signal = pair[:, 1]
                    if pos < 3:
                        reads.append(signal)
                    elif pos == 3:
                        require(np.array_equal(signal, np.median(reads, axis=0)), "VLE median and individual scans disagree")
                    kind = "single" if pos < 3 else "median" if pos == 3 else "corrected"
                    if kind == "corrected" and np.array_equal(pair[:, 0], axes["median"]):
                        kind = "corrected original grid"
                    require(np.array_equal(axes.setdefault(kind, pair[:, 0]), pair[:, 0]), "VLE grid variation")
                    label = Path(name).stem
                    meta = {"reading": kind + ":" + system + ":" + label, "system": system, "run": run, "stage_code": stage, "phase": phase, "series": kind, "timestamp_code": label[:15], "measurement": Path(median).stem}
                    if name == median:
                        meta.update(refs.pop(name.split("/", 1)[1], {}))
                    block = "dark" if stage.startswith("dark_image") else phase
                    groups["auRaVLE " + block + " " + kind].append((signal, meta))
        require(not refs and not originals and sum(map(len, groups.values())) == 2154, "VLE file coverage")
    return [(label, np.asarray([x for x, _ in group]), axes[group[0][1]["series"]], keyed(pd.DataFrame([m for _, m in group]), "reading", False)) for label, group in sorted(groups.items())]


def read_blocks(paths: list[Path], spec: dict) -> list:
    """Preserve native grids and reject unexpected layouts or nonfinite measurements."""
    layout = spec["layout"]
    if layout == "antibiotics":
        blocks = _antibiotics(paths)
    elif layout == "sargassum":
        blocks = _sargassum(paths)
    elif layout == "sers":
        blocks = _sers(paths)
    else:
        (path,) = paths
        readers = {"acid": _acid, "cleaner": _cleaner, "sediments": _sediments, "equilibrium": _equilibrium}
        require(layout in readers, "unknown chemical layout")
        blocks = readers[layout](path)
    for _, x, axis, m in blocks:
        require(x.shape == (len(m), len(axis)) and np.isfinite(x).all() and np.isfinite(axis).all(), "chemical block dimensions or values")
        require((np.diff(axis) > 0).all() or (np.diff(axis) < 0).all(), "non-monotone chemical axis")
    return cast(list, blocks)
