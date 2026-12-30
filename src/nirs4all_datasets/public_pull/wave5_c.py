"""Read the pinned solution and powder experiments without fitting or resampling."""

import csv
import io
import re
import struct
from xml.etree import ElementTree
from zipfile import ZipFile

import numpy as np
import pandas as pd
from scipy.io import loadmat


def _check(ok, what):
    if not ok:
        raise ValueError(what)


def _ids(prefix, n):
    return [f"{prefix}_{j + 1}" for j in range(n)]


def _water(path):
    # Read a data-only MCOS FileWrapper. No toolbox or MATLAB code is loaded.
    mat = loadmat(path)
    # SciPy may expose the name inside the opaque MCOS header instead of a MAT key.
    name = "Wastewater_fertigation_2026"
    if name not in mat:
        header = mat.get("None")
        _check(
            getattr(header, "shape", None) == (1,)
            and header.dtype.names == ("s0", "s1", "s2", "arr")
            and tuple(header[0][i] for i in range(3)) == (name.encode(), b"MCOS", b"dataset"),
            "unexpected DSO",
        )
    raw = mat["__function_workspace__"].tobytes()
    _check(
        raw[:4] == b"\0\1IM" and struct.unpack_from("<I", raw, 8)[0] == 14,
        "DSO byte order",
    )
    end = 16 + struct.unpack_from("<I", raw, 12)[0]
    _check(end <= len(raw) < 16_000_000, "DSO bounds")
    file = io.BytesIO(b"MATLAB 5.0 MAT-file".ljust(124, b" ") + raw[:4] + raw[8:end])
    wrap = loadmat(file, squeeze_me=True, struct_as_record=False)[
        "__function_workspace__"
    ][0, 0].MCOS
    _check(wrap[0][1] == "FileWrapper__" or tuple(wrap[0][i] for i in (1, 2)) == (b"MCOS", b"FileWrapper__"), "unknown object wrapper")
    obj = wrap[0][-1]
    x, grid = obj[4], obj[6][1, 0]
    _check(
        x.shape == (1620, len(grid)) and np.array_equal(grid, np.arange(1000, 1801)),
        "DSO shape",
    )
    labels = pd.DataFrame(
        {
            "observation_id": _ids("dso", len(x)),
            "native_file": np.char.strip(obj[5][0, 0]),
        }
    )
    for j, key in enumerate(
        ["dso_id", "location", "conductivity", "ph", "temperature"]
    ):
        lookup = dict(obj[11][0, j])
        codes = obj[7][0, 0, j]
        _check(
            len(codes) == len(x)
            and len(lookup) == len(obj[11][0, j])
            and set(codes) <= lookup.keys(),
            "class reference",
        )
        labels[key] = [lookup[k] for k in codes]
        if j >= 2:
            labels[key] = pd.to_numeric(labels[key], errors="raise")
    labels["sample_id"] = labels.dso_id.str.rsplit(" ", n=1).str[0]
    _check(
        labels.groupby("sample_id")[["location", "ph", "conductivity", "temperature"]]
        .nunique()
        .eq(1)
        .all()
        .all(),
        "nonunique reference",
    )
    return [("water", x, grid, labels)]


def _pga(paths):
    blocks = []
    for p in paths:
        t = loadmat(p)
        key = p.stem
        x = t[key]
        axis = t["lamada" if key == "targetdata" else "wavenumber"].ravel()
        y = t["label"].ravel()
        _check(
            x.shape == (len(y), len(axis)) and set(y) == {50, 37.5, 25, 18.75, 12.5},
            "unknown dilution",
        )
        labels = pd.DataFrame(
            {
                "observation_id": _ids(key, len(x)),
                "batch": key,
                "nominal_pga": y,
                "sample_id": [f"{key}_{v:g}" for v in y],
            }
        )
        blocks.append((key, x, axis, labels))
    return blocks


def _hydrocarbon(paths):
    data = loadmat(paths[5])
    names = (
        "matrixXNirSpectrumData",
        "matrixXNirSpectrumDataAxis",
        "matrixXNirSpectrumDerivative",
        "matrixXNirSpectrumDerivativeAxis",
        "matrixYNirPropertyDensityNormalized",
    )
    for p, k in zip(paths[:5], names, strict=True):
        np.testing.assert_allclose(
            np.loadtxt(p, delimiter=",", ndmin=2), data[k], atol=2e-14, rtol=2e-14
        )
    y = data[names[-1]].ravel()
    ids = _ids("mixture", len(y))
    labels = pd.DataFrame(
        {"observation_id": ids, "sample_id": ids, "normalized_density": y}
    )
    return [
        (v, data[names[j]].T, data[names[j + 1]].ravel(), labels.copy())
        for j, v in ((0, "raw"), (2, "derivative"))
    ]


def _glucose(paths):
    out = []
    for xfile, yfile, n in ((0, 1, 10), (3, 2, 14)):
        x = np.loadtxt(paths[xfile], delimiter=",")
        t = pd.read_csv(paths[yfile], dtype=str)
        name = "glucose_" + str(n)
        code = t["has_DM2"].astype(int)
        _check(
            np.array_equal(code, np.repeat(np.arange(n), 5)) and len(x) == len(t),
            "glucose order",
        )
        _check(
            t.groupby("has_DM2")["Label name"].nunique().eq(1).all()
            and t["Label name"].nunique() == n,
            "glucose map",
        )
        labels = pd.DataFrame(
            {
                "observation_id": _ids(name, len(t)),
                "sample_id": name + "_" + t["has_DM2"],
                "series": name,
                "level_code": t["Label name"],
            }
        )
        out.append((name, x, np.arange(1, x.shape[1] + 1, dtype=float), labels))
    return out


def _algae(paths):
    parts = []
    axis = None
    for p in paths:
        sheet = pd.read_csv(p, skiprows=1)
        intervals = [
            tuple(map(int, re.fullmatch(r"(\d+)-(\d+)nm", s).groups()))
            for s in sheet.columns[:-1]
        ]
        _check(axis is None or intervals == axis, "different filter bands")
        axis = intervals
        genus = p.name.split()[0]
        partition = "training" if "Training" in p.name else "test"
        m = pd.DataFrame(
            {
                "observation_id": _ids(genus + "_" + partition, len(sheet)),
                "genus": genus,
                "source_partition": partition,
                "cells_per_ml": sheet["Cell Count"],
            }
        )
        parts.append((sheet.iloc[:, :-1].to_numpy(dtype=float), m))
    return [
        (
            "filters",
            np.vstack([x for x, _ in parts]),
            np.mean(axis, axis=1),
            pd.concat([m for _, m in parts], ignore_index=True),
        )
    ]


def _drugs(path):
    with path.open(encoding="utf-8-sig") as f:
        names = next(csv.reader(f))[1:]
        data = np.loadtxt(f, delimiter=",")
    _check(
        set(names) == {"Aspirin", "Ibuprofen", "Acetaminophen"}, "unexpected compounds"
    )
    return [
        (
            "ftir",
            data[:, 1:].T,
            data[:, 0],
            pd.DataFrame(
                {"observation_id": _ids("drug", len(names)), "ingredient": names}
            ),
        )
    ]


def _sheets(p, met):
    # Contiguous numeric worksheet rows only. Verify each cell count and header.
    with ZipFile(p) as archive:
        _check(
            sum(m.file_size for m in archive.infolist()) < 1_500_000_000,
            "worksheet budget",
        )
        shared = [
            "".join(v.itertext())
            for v in ElementTree.fromstring(archive.read("xl/sharedStrings.xml"))
        ]
        names = (
            ("model1", "model2", "model3", "validation")
            if met
            else ("calibration", "test", "development", "additional", "cm_line")
        )
        for j, name in enumerate(names, 1):
            with archive.open(f"xl/worksheets/sheet{j}.xml") as stream:
                text = stream.read()
            start = 2 if met or j not in (2, 4) else 1
            rows = text.split(b"<row ")[2 if met else 1 :]

            def values(row):
                return re.findall(rb"<v>([^<>]+)</v>", row)

            header = values(rows[0])
            _check(
                [shared[int(x)] for x in header[start:]]
                == [f"Var_{k}" for k in range(1, 4149)],
                "band labels",
            )
            grid = np.array(values(rows[1])[-4148:], float)
            ids = []
            conditions = []
            x = np.empty((len(rows) - 2, 4148), dtype=float)
            for k, row in enumerate(rows[2:]):
                v = values(row)
                _check(
                    len(v) == 4148 + start and b"<f>" not in row,
                    "unexpected worksheet holes",
                )
                ids.append(shared[int(v[0])])
                if start == 2:
                    conditions.append(float(v[1]) if met else shared[int(v[1])])
                x[k] = np.asarray(v[start:], float)
            m = pd.DataFrame(
                {
                    "observation_id": _ids(name, len(ids)),
                    "primary_id": ids,
                    "partition_name": name,
                }
            )
            if met:
                m["metformin_pct"] = conditions
                m["sample_id"] = name + "_" + m.metformin_pct.astype(str)
                m["acquisition_order"] = np.arange(1, len(x) + 1)
            elif start == 2:
                m["reported_class"] = conditions
                if j == 1:
                    m["cross_level"] = pd.to_numeric(
                        m.reported_class.str.extract(r"^(\d+)%", expand=False),
                        errors="raise",
                    )
            yield name, x, grid, m


def read(paths, layout):
    """Decode named measurements at their actual acquisition grain."""
    if layout in {"metformin_variogram", "blend_transfer"}:
        return list(_sheets(paths[0], layout == "metformin_variogram"))
    return {
        "fertigation_dso": lambda: _water(paths[0]),
        "pga_batches": lambda: _pga(paths),
        "mlnir_mixtures": lambda: _hydrocarbon(paths),
        "glucose_sequences": lambda: _glucose(paths),
        "algal_filters": lambda: _algae(paths),
        "paraguay_ftir": lambda: _drugs(paths[0]),
    }[layout]()
