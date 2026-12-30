"""Measured series, keeping native axes, experimental units and contextual labels."""

from __future__ import annotations

import io
import re
from pathlib import Path
from zipfile import ZipFile

import numpy as np
import pandas as pd


def check(ok, text):
    if not ok:
        raise ValueError(text)


def grid(name, x, a, frame):
    x, a = np.asarray(x, dtype=float), np.asarray(a, dtype=float)
    check(x.shape == (len(frame), len(a)) and len(a) > 1 and np.isfinite(a).all(), "Missing or misaligned axes")
    check(np.all(np.diff(a) > 0) or np.all(np.diff(a) < 0), "Non-monotone channels")
    check(not np.isinf(x).any() and frame.observation_id.is_unique and not frame.observation_id.isna().any(), "Ambiguous keys or signal")
    return name, x, a, frame


def coffee(paths, roasted):
    path = paths[5 if roasted else 0]
    result = []
    for j, name in enumerate(["Roasted"] if roasted else ["Green", "Parchment"]):
        t = pd.read_excel(path, sheet_name=j, header=None)
        check(t.shape == (902, 30 if roasted else 28), "Coffee source dimensions")
        lots = t.iloc[0, 1:28].ffill().astype(int).to_numpy()
        reps = t.iloc[1, 1:28].astype(int).to_numpy()
        check(list(zip(lots, reps, strict=True)) == [(a, b) for a in range(1, 10) for b in range(1, 4)], "Invalid coffee keys")
        x = t.iloc[2:, 1:28].to_numpy(float).T
        a = t.iloc[2:, 0].to_numpy(float)
        m = pd.DataFrame(
            {
                "observation_id": [f"{name}_{u}_{v}" for u, v in zip(lots, reps, strict=True)],
                "sample_id": [f"{name}_{u}" for u in lots],
                "sample_number": lots.astype(str),
                "repeat_number": reps.astype(str),
            }
        )
        if roasted:
            m["sieve_um"] = "250"
            check(
                np.allclose(x.mean(axis=0), t.iloc[2:, 28].to_numpy(float))
                and np.allclose(x.std(axis=0, ddof=1), t.iloc[2:, 29].to_numpy(float)),
                "Summary columns",
            )
        else:
            m["coffee_form"] = name
            c = pd.read_excel(paths[2])
            c[["Type", "Samples"]] = c[["Type", "Samples"]].ffill()
            c = c[c.Type.str.strip() == ("Green coffee" if name == "Green" else "Parchment")]
            check(list(zip(c.Samples, c.Replicates, strict=True)) == list(zip(lots, reps, strict=True)), "Characterization keys")
            m["moisture_wb"] = c.iloc[:, 3].to_numpy(float)
            m["water_activity"] = c.iloc[:, 4].to_numpy(float)
        result.append(grid(name, x, a, m))
    if not roasted:
        summary = pd.read_excel(path, sheet_name=2, header=None)
        check(np.array_equal(summary.iloc[1:, 1:].to_numpy(float), np.vstack([b[1] for b in result[::-1]])), "Redundant matrix differs")
    return result


def tablet(paths):
    with ZipFile(paths[0]) as z:
        info = z.read("data/734b desc.txt").decode()
        t = pd.read_csv(z.open("data/734b.csv"))
        check(
            "Each row is one sample" in info
            and "cm-1" in info
            and t.shape == (15, 2090)
            and np.array_equal(t.columns.astype(int), np.arange(250, 2340)),
            "Tablet layout",
        )
        return [
            grid(
                "Milk tablets",
                t,
                t.columns,
                pd.DataFrame({"workbook_row": [str(n + 2) for n in range(15)], "observation_id": [f"row_{n + 2}" for n in range(15)]}),
            )
        ]


def optical(paths, leaves):
    import nirs4all_formats as fmt

    archive = ZipFile(paths[-1])
    if not leaves:
        with archive:
            archive = ZipFile(io.BytesIO(archive.read(archive.namelist()[0])))
    x = []
    labels = []
    a = np.arange(350, 2501)
    with archive as source, ZipFile(paths[0]) as exports:
        for name in sorted(n for n in source.namelist() if n.lower().endswith(".sed" if leaves else ".asd")):
            key = Path(name).stem
            raw = source.read(name)
            (record,) = fmt.open_bytes(Path(name).name, raw)
            s = record["signals"]["reflect__0_1" if leaves else "reflectance"]
            check(np.array_equal(s["axis"]["values"], a) and s["axis"]["unit"] == "nm", "Optical coordinates")
            v = np.asarray(s["values"]).reshape(-1)
            x.append(v)
            item = {"observation_id": key}
            if leaves:
                check(b"REFLECTANCE" in raw and b"Reflect. [0-1]" in raw, "Reflectance header")
                t = np.loadtxt(exports.open(key + ".txt"))
                check(np.array_equal(t[:, 0], a), "Paired coordinates")
                item.update(session_date=key[:8], export_equal="yes" if np.array_equal(t[:, 1], v) else "no")
            else:
                mineral = {"Al-Fhy": "ferrihydrite", "Al-Gth": "goethite"}[Path(name).parent.name]
                item.update(mineral=mineral, substitution_code=key.split("-")[1])
            labels.append(item)
    m = pd.DataFrame(labels)
    if leaves:
        check(len(m) == 1110 and m.session_date.nunique() == 37 and m.groupby("session_date").size().eq(30).all(), "Leaf measurements")
    else:
        check(len(m) == 13, "Mineral library")
    return [grid("Leaf reflectance" if leaves else "Minerals", x, a, m)]


def insulin(paths):
    p = paths[0]
    meta = pd.read_excel(p, sheet_name="samples", keep_default_na=False).replace("", np.nan)
    check(len(meta) == 169 and (meta.state == "heated").sum() == 146, "Preparations")
    meta = meta.rename(columns={"column": "native_preparation"})
    ids = [f"preparation_{k + 1}" for k in range(len(meta))]
    meta.insert(0, "observation_id", ids)
    meta.insert(1, "sample_id", ids)
    result = []
    for sheet in ("raw", "corrected"):
        t = pd.read_excel(p, sheet_name=sheet, header=None)
        check(t.iloc[0, 1:].tolist() == meta.native_preparation.tolist() and t.shape == (3602, 170), "Preparation order")
        result.append(grid(sheet, t.iloc[1:, 1:].T, t.iloc[1:, 0], meta.copy()))
    check(np.array_equal(result[0][2], result[1][2]), "Insulin axes")
    return result


def particles(paths):
    result = []
    with ZipFile(paths[0]) as z:
        for k in sorted(n for n in z.namelist() if n.endswith(".xlsx")):
            p = Path(k).stem
            check(p in {"PS 60", "PE 450"}, "Reference identity")
            t = pd.read_excel(io.BytesIO(z.read(k)))
            check("cm-1" in t.columns[0] and t.shape == (1765, 2), "Particle shift")
            polymer, size = p.split()
            result.append(
                grid(p, [t.iloc[:, 1]], t.iloc[:, 0], pd.DataFrame([{"observation_id": p, "polymer": polymer, "nominal_size_nm": float(size)}]))
            )
    check(len(result) == 2, "Reference count")
    return result


def fibre(paths):
    result = []
    with ZipFile(paths[0]) as z:
        for figure in (4, 5, 6, 7, 8, 9, 10, 11):
            if figure == 7:
                t = pd.read_excel(io.BytesIO(z.read("dataset/figure 7/ethyleneglycolv2.xlsx")), sheet_name="Data")
                axis = t.iloc[:, 0]
                x = [t.iloc[:, 1]]
                keys = ["ethyleneglycolv2"]
            else:
                stem = f"dataset/figure {figure}/fig{figure}"
                axis = np.loadtxt(z.open(stem + "x.txt"))
                names = sorted(k for k in z.namelist() if k.startswith(stem) and k.endswith(".txt") and not k.endswith("x.txt"))
                x = [np.loadtxt(z.open(k)) for k in names]
                keys = [Path(k).stem for k in names]
            result.append(grid("Figure " + str(figure), x, axis, pd.DataFrame({"observation_id": keys, "figure": str(figure)})))
    return result


def fluorescence(paths):
    result = []
    with ZipFile(paths[0]) as z:
        for k in sorted(n for n in z.namelist() if n.endswith(".xlsx")):
            fig = Path(k).stem
            if fig == "figure_5":
                continue
            for sheet, t in pd.read_excel(io.BytesIO(z.read(k)), header=None, sheet_name=None).items():
                name = fig + " " + sheet
                if sheet == "raw data":
                    check(np.array_equal(t.iloc[2:, 0], t.iloc[2:, 3]), "Native wavelength pair")
                    a = t.iloc[2:, 0]
                    xx = t.iloc[2:, [1, 4]].T
                    keys = [name + "_" + str(v) for v in t.iloc[0, [1, 4]]]
                else:
                    start = int(isinstance(t.iloc[0, 0], str))
                    a = t.iloc[start:, 0]
                    xx = [t.iloc[start:, 1]]
                    keys = [name]
                result.append(grid(name, xx, a, pd.DataFrame({"observation_id": keys, "figure": fig, "source_sheet": sheet})))
    return result


def tissues(paths):
    t = pd.read_csv(paths[0], sep=";", decimal=",", skiprows=[1])
    check(t.shape == (665, 8) and t.columns[-1] == "Stroma", "Tissue averages")
    return [
        grid("Tissue means", t.iloc[:, 1:].T, t.iloc[:, 0], pd.DataFrame({"observation_id": t.columns[1:], "tissue_type": t.columns[1:]}))
    ]


def nanosheets(paths):
    result = []
    check(pd.read_excel(paths[5]).equals(pd.read_excel(paths[8])), "Synthetic figure duplicate")
    for j in (0, 5, 6, 7, 11):
        t = pd.read_excel(paths[j])
        check("Raman shift" in t.columns[0], "Raman table expected")
        name = next(iter(pd.ExcelFile(paths[j]).sheet_names))
        if j == 5:
            name = "Synthetic indistinguishable labels"
        m = pd.DataFrame(
            {"observation_id": [name + "_" + k for k in t.columns[1:]], "series_name": name, "native_condition": t.columns[1:]}
        )
        result.append(grid(name, t.iloc[:, 1:].T, t.iloc[:, 0], m))
    return result


def read_blocks(paths, spec):
    return {
        "dry_coffee": lambda p: coffee(p, False),
        "roast": lambda p: coffee(p, True),
        "tablet": tablet,
        "leaf_series": lambda p: optical(p, True),
        "mineral": lambda p: optical(p, False),
        "insulin": insulin,
        "particles": particles,
        "fibre": fibre,
        "fluorescence": fluorescence,
        "tissues": tissues,
        "nanosheets": nanosheets,
    }[spec["layout"]](paths)
