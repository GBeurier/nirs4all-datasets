"""Preserve original spectral views, multiband measurements and source labels."""

from __future__ import annotations

import io
import re
from collections import Counter
from pathlib import Path
from typing import cast
from xml.etree import ElementTree
from zipfile import ZipFile

import numpy as np
import pandas as pd

from nirs4all_datasets.public_pull.measured import require


def _fruit(path):
    rows = []
    tables = []
    with ZipFile(path) as z:
        names = sorted(n for n in z.namelist() if not n.endswith("/"))
        require(len(names) == len(set(names)) == 320, "fruit file count")
        for n in names:
            match = re.fullmatch(r"data/(file_19700101_\d+_(\d+)_(\d+))\.csv", n)
            require(match is not None, "fruit recording name")
            tag, a, b = match.groups()
            x = np.loadtxt(z.open(n), delimiter=",", ndmin=2)
            require(x.shape[1] == 18, "fruit band count")
            tables.append(x)
            rows.extend((tag + ":" + str(r), tag, a, b, r) for r in range(1, len(x) + 1))
    require(Counter(map(len, tables)) == {13: 108, 25: 106, 5: 102, 2: 4}, "fruit recording lengths")
    labels = pd.DataFrame(rows, columns=["observation_id", "recording", "code_a", "code_b", "file_row"])
    return [("Fruit sensor", np.vstack(tables), np.arange(1, 19), labels)]


def _enoki(files):
    (book,) = [p for n, p in files.items() if n.endswith(".xlsx")]
    sheets = pd.read_excel(book, sheet_name=["water content", "Antioxidant"], header=None)
    blocks = []
    for name, key, label, summary in (("water content", "water_content", "water content", "Water content (%)"), ("Antioxidant", "antioxidant_activity", "antioxidant", "Antioxidant activity (mg/L)")):
        d = sheets[name]
        data = d.iloc[1:76]
        require(data.iloc[:, 0].to_list() == ["calibration"] * 50 + ["Prediction"] * 25 and data.iloc[:, 1].to_list() == list(range(1, 51)) + list(range(1, 26)), "enoki native labels")
        axis = d.iloc[0, 3:].to_numpy(float)
        require(np.array_equal(axis, np.arange(381, 1066, 3)), "enoki headers")
        values = data.iloc[:, 2:].to_numpy(float)
        require(np.isfinite(values).all() and len(np.unique(values[:, 1:], axis=0)) == 75, "enoki values")
        cells = np.argwhere(d.iloc[76:].eq(summary).to_numpy())
        require(len(cells) == 1, "enoki measurement unit")
        row, col = cells[0]
        stats = d.iloc[76 + row, col + 1 : col + 4].to_numpy(float)
        y = values[:, 0]
        require(np.allclose(stats, [y.min(), y.max(), y.mean()], rtol=1e-6), "enoki laboratory summary")
        (project,) = [p for n, p in files.items() if n.endswith(label + ".unsb")]
        with ZipFile(project) as z:
            prefix = "_data/3885638338487"
            info = ElementTree.fromstring(z.read(prefix + ".xml"))
            require(info.get("size") == "75,230", "enoki project matrix")
            samples, headers = info.findall("headers/v")
            require(np.array_equal(axis, np.asarray(headers.text.split("\t")[1:], float)), "enoki project coordinates")
            native = np.frombuffer(z.read(prefix + ".bin"), dtype="<f4", count=75 * 230).reshape(75, 230)
        # Match both the reference and the full spectral vector, allowing export rounding.
        compatible = (np.abs(native[:, None, 1:] - values[:, 1:]).max(axis=2) < 0.00013) & (np.abs(native[:, None, 0] - y) < 0.001)
        require(np.all(compatible.sum(axis=0) == 1) and np.all(compatible.sum(axis=1) == 1), "enoki project matching")
        idx = compatible.argmax(axis=0)
        require(np.array_equal(idx < 50, np.arange(75) < 50), "enoki project split")
        m = pd.DataFrame({"split_original": data.iloc[:, 0].to_numpy(), "local_number": data.iloc[:, 1].astype(int).to_numpy(), key: y})
        m["project_row_code"] = np.array(samples.text.split("\t"))[idx]
        m["observation_id"] = name + ":" + m.split_original + ":" + m.local_number.astype(str)
        blocks.append((name, values[:, 1:], axis, m))
    require(len(set(map(tuple, blocks[0][1])) & set(map(tuple, blocks[1][1]))) == 33, "enoki shared profiles")
    return blocks


def _diodes(files):
    frames = {}
    native = ["Diode " + str(i) for i in range(1, 9)]
    for name, p in files.items():
        d = pd.read_csv(p, dtype=str, na_filter=False, skipinitialspace=True)
        require(list(d.columns[3:11]) == native, "milk photodiode headers")
        d = d.iloc[:, :12].copy()
        d.columns = ["time", "integration", "current", *native, "label"]
        d["label"] = d.label.str.strip()
        frames[name] = d
    aggregates = [frames.pop(k) for k in ("final-01.csv", "final-solid-samples.csv")]
    require(len(aggregates[0]) == 23279 and Counter(map(tuple, aggregates[0].to_numpy())) == Counter(map(tuple, aggregates[1].to_numpy())), "milk aggregate discrepancy")
    aggregate = Counter(map(tuple, aggregates[0].iloc[:, :11].to_numpy()))
    blocks = []
    overlap = 0
    for phase in ("solid", "liquid"):
        rows = []
        for name, d in sorted(frames.items()):
            if "labelled" in name or ("liquid" in name) != (phase == "liquid"):
                continue
            keys = list(map(tuple, d.iloc[:, :11].to_numpy()))
            overlap += sum((aggregate & Counter(keys)).values())
            require(d.time.is_unique and d.integration.eq("8mS").all() and d.current.eq("80nA").all(), "milk acquisition settings")
            if phase == "solid":
                source = frames[name[:-4] + "-labelled.csv"]
                mapping = dict(zip(map(tuple, source.iloc[:, :11].to_numpy()), source.label, strict=True))
                require(set(mapping.values()) <= {"Pure", "Impure"} and source.label.nunique() == 1, "milk labels")
                d["purity"] = [mapping.get(k) for k in keys]
            d["recording"] = name[:-4]
            d["observation_id"] = d.recording + ":" + d.time
            rows.append(d)
        m = pd.concat(rows, ignore_index=True)
        x = m[native].to_numpy(float)
        if phase == "solid":
            require(len(m) == 23777 and m.purity.notna().sum() == 23776, "milk solid support")
        else:
            require(len(m) == 19143, "milk liquid support")
        blocks.append((phase, x, np.arange(1, 9), m.drop(columns=[*native, "label"])))
    require(overlap == 23276, "milk aggregate overlap")
    return blocks


def _carbohydrates(files):
    groups = {}
    for filename, path in sorted(files.items()):
        with ZipFile(path) as z:
            commercial = filename.startswith("Comercials")
            require(len(z.namelist()) == (8 if commercial else 861), "dairy inventory")
            for name in sorted(z.namelist()):
                stem = Path(name).stem
                meta = {"observation_id": name.replace("/", ":"), "source_name": stem}
                if commercial:
                    series = "commercial"
                else:
                    series = name.split("/")[1].removeprefix("Dataset_")
                    m = re.search(r"G([\d.]+)Glt([\d.]+)L([\d.]+)", stem)
                    require(m is not None, "dairy recipe")
                    meta.update(zip(("glucose", "galactose", "lactose"), map(float, m.groups()), strict=True))
                    meta["lot_code"] = name.split("/")[2] if series != "blanco" else None
                meta["series"] = series
                if name.endswith(".csv"):
                    payload = z.read(name)
                    require(payload.splitlines()[:3] == [b"XLabel,Wavenumber", b"YLabel,Absorbance", b"FileType,Absorbance"], "dairy CSV units")
                    axis, y = np.loadtxt(io.BytesIO(payload), skiprows=5, delimiter=",").T
                    kind = "Absorbance"
                else:
                    data = pd.read_excel(io.BytesIO(z.read(name)), header=None, engine="openpyxl")
                    kind = "Unspecified signal"
                    if data.iat[0, 0] == "XLabel":
                        require(data.iat[0, 1] == "Wavenumber" and data.iat[1, 1] == "Absorbance", "dairy worksheet units")
                        kind = "Absorbance"
                        data = data.iloc[5:]
                    axis, y = data.to_numpy(float).T
                    if len(axis) == 1896:
                        require(series == "blanco" and np.unique(axis).size == 1869 and np.all(np.diff(axis) <= 0), "dairy repeated coordinates")
                        kind = "Indexed blank"
                        axis = np.arange(1, len(axis) + 1)
                _, signals, labels = groups.setdefault((series, kind, axis.tobytes()), (axis, [], []))
                labels.append(meta)
                signals.append(y)
    # Identical exports carrying incompatible recipe labels cannot serve as references.
    assignments = {}
    sugars = ("glucose", "galactose", "lactose")
    for axis, signals, labels in groups.values():
        for signal, label in zip(signals, labels, strict=True):
            if label["series"] != "commercial":
                assignments.setdefault((axis.tobytes(), signal.tobytes()), set()).add(tuple(label[c] for c in sugars))
    conflict = {k for k, v in assignments.items() if len(v) > 1}
    require(len(conflict) == 4, "dairy recipe conflicts")
    for axis, signals, labels in groups.values():
        for signal, label in zip(signals, labels, strict=True):
            if (axis.tobytes(), signal.tobytes()) in conflict:
                label["ambiguous_recipe"] = "yes"
                for c in sugars:
                    label[c] = np.nan
    return [(f"{series} {i} {kind}", np.asarray(x), axis, pd.DataFrame(labels)) for i, ((series, kind, _), (axis, x, labels)) in enumerate(groups.items(), 1)]


def _blends(path):
    from py7zz import SevenZipFile

    blocks = []
    with SevenZipFile(path) as archive:
        require(len(archive.namelist()) == 4, "oil archive inventory")
        for mode, tab, counts in (("FTIR", "Sheet1", (438, 81)), ("Raman", "Hoja1", (144, 30))):
            for study, count in zip(("Classification", "Quantification"), counts, strict=True):
                name = f"{mode} {study}"
                member = f"Data_set_FTIR_Raman/{mode}/{mode}_spectra_{study} Study.xlsx"
                d = pd.read_excel(io.BytesIO(archive.read(member)), sheet_name=tab, header=None)
                axis = d.iloc[0, 1:].to_numpy(float)
                x = d.iloc[1:, 1:].to_numpy(float)
                require(x.shape == (count, 7157 if mode == "FTIR" else 3001), "oil matrix")
                require((axis[0], axis[-1]) == (blocks[-1][2][0], blocks[-1][2][-1]) if study == "Quantification" else True, "oil grid")
                m = pd.DataFrame({"native_label": d.iloc[1:, 0].to_numpy(), "file_row": np.arange(2, count + 2)})
                require(m.native_label.notna().all(), "missing oil labels")
                m["observation_id"] = name + ":" + m.file_row.astype(str)
                m["study"] = study
                if study == "Quantification":
                    _blend_design(m, mode)
                blocks.append((name, x, axis, m))
    return blocks


def _blend_design(m, mode):
    # Table 2a gives three blends per level, Table 2b enumerates the validation blends.
    validation = [68, 17.5, 93, 44, 5, 68, 70, 31, 52, 25, 90, 40]
    n = 3 if mode == "FTIR" else 1
    eva = m.native_label.str.startswith("EVA")
    number = m.native_label.str.slice(7, 9 if mode == "FTIR" else 10).astype(int)
    require(Counter(number[eva]) == dict.fromkeys(range(1, 13), n), "validation blend keys")
    require(m.native_label[eva].str.fullmatch(r"EVA1EVA\d{3}").all(), "validation blend labels")
    levels = m.native_label.str[3]
    counts = dict.fromkeys("02468" if mode == "FTIR" else "024689", 3 * n)
    require(Counter(levels[~eva]) == counts and m.native_label[~eva].str.fullmatch(r"OLI\dOLI\d{3}").all(), "calibration blend levels")
    m["design_group"] = np.where(eva, "validation", "calibration")
    m["olive_fraction"] = levels.map({"0": 0.0, "2": 20.0, "4": 40.0, "6": 60.0, "8": 80.0})
    m.loc[eva, "olive_fraction"] = number[eva].map(dict(enumerate(validation, 1)))
    # OLI9 is not an explicit percentage. Do not silently interpret it as 90% or 100%.
    m.loc[eva, "sample_id"] = "validation:" + number[eva].astype(str)
    if mode == "FTIR":
        m["repeat_suffix"] = m.native_label.str[-1]
        require(m.native_label[m.native_label.duplicated()].to_list() == ["OLI8OLI023"], "ambiguous FTIR labels")


def read_blocks(paths: list[Path], spec: dict) -> list:
    """Load one versioned source and check every returned native matrix."""
    files = {p.name: p for p in paths}
    require(len(files) == len(paths), "ambiguous kit files")
    layout = spec["layout"]
    if layout == "oil_blends":
        (path,) = paths
        blocks = _blends(path)
    elif layout == "fruit_sensor":
        (path,) = paths
        blocks = _fruit(path)
    else:
        reader = {"carbohydrates": _carbohydrates, "diodes": _diodes, "enoki": _enoki}.get(layout)
        if reader is None:
            raise ValueError("unknown kit layout")
        blocks = reader(files)
    for _, x, a, m in blocks:
        require(x.shape == (len(m), len(a)) and np.isfinite(x).all(), "kit signal")
        require(m.observation_id.is_unique and (np.all(np.diff(a) > 0) or np.all(np.diff(a) < 0)), "kit identity or axis")
    return cast(list, blocks)
