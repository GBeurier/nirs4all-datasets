"""Read Raman, SERS and botanical reference tables without treating scans as specimens."""

import io
import re
from pathlib import PurePosixPath
from zipfile import ZipFile

import numpy as np
import pandas as pd
from scipy.spatial.distance import cdist


def _check(ok, message):
    if not ok:
        raise ValueError(message)


def _members(z, limit=650_000_000):
    names = z.namelist()
    _check(
        len(names) == len(set(names)) <= 20000
        and sum(f.file_size for f in z.infolist()) <= limit,
        "Archive size or duplicate member",
    )
    for n in names:
        _check(
            not PurePosixPath(n).is_absolute()
            and ".." not in PurePosixPath(n).parts
            and ":" not in n
            and "\\" not in n,
            "Unsafe member",
        )
    return sorted(names)


def _block(name, x, axis, meta):
    m = pd.DataFrame(meta).reset_index(drop=True)
    a = np.asarray(axis, float)
    x = np.asarray(x, float)
    _check(
        m.observation_id.is_unique
        and not m[["sample_id", "observation_id"]].isna().any().any(),
        "Ambiguous observation",
    )
    _check(
        x.shape == (len(m), len(a))
        and np.isfinite(a).all()
        and (np.all(np.diff(a) > 0) or np.all(np.diff(a) < 0)),
        "Invalid grid",
    )
    _check(
        not np.isinf(x).any() and np.isfinite(x).any(axis=1).all(), "Missing spectra"
    )
    return name, x, a, m


def _glehnia(paths):
    with ZipFile(paths[0]) as z:
        _members(z, 50_000_000)
    frames = pd.read_excel(paths[0], sheet_name=[0, 1], header=None)
    records, values = [], []
    axis = None
    for j, d in frames.items():
        for row in d.index[d.iloc[:, j].eq(10000)]:
            grid = d.iloc[row, j:].to_numpy(float)
            _check(axis is None or np.array_equal(grid, axis), "Changed botanical grid")
            axis = grid
            heading = d.iloc[row - 1, 0]
            taxon = heading if j else "Glehniae Radix"
            for k in range(row + 1, len(d)):
                if d.iloc[k].isna().all():
                    break
                key = f"sheet{j + 1}_row{k + 1}"
                records.append(
                    {
                        "observation_id": key,
                        "sample_id": key,
                        "taxon": taxon,
                        "original_set": heading if not j else "counterfeit",
                        "specimen_number": int(d.iloc[k, 0]) if j else None,
                    }
                )
                values.append(d.iloc[k, j:].to_numpy(float))
    return [_block("nir", values, axis, records)]


def _locust(paths):
    result = []
    for j, label in [(0, "phase"), (2, "transition")]:
        raw, pp = [
            pd.read_csv(p).set_index("Label", verify_integrity=True)
            for p in paths[j : j + 2]
        ]
        _check(set(raw.index) == set(pp.index), "Processed keys")
        pp = pp.loc[raw.index]
        _check(raw.groupby("Sample").size().eq(25).all(), "Incomplete Raman group")
        fields = ["Sex", "Env", "Age"] if j == 0 else ["Cond", "ED", "ED1", "ED2"]
        _check(
            raw[["Sample", *fields]].equals(pp[["Sample", *fields]])
            and raw.groupby("Sample")[fields].nunique().eq(1).all().all(),
            "Inconsistent sample labels",
        )
        m = (
            raw[["Sample", *fields]]
            .reset_index()
            .rename(columns={"Label": "observation_id", "Sample": "sample_id"})
        )
        if j:
            m["Rep"] = raw.Rep.values
            m["Env"] = pp.Env.values
            _check((m.Cond.str[-1] == m.Env).all(), "Transition destination")
        start = 7 if j else 5
        for kind, frame in [("raw", raw), ("processed", pp)]:
            array = frame.iloc[:, start - 1 :]
            result.append(_block(label + "_" + kind, array, array.columns, m))
    return result


def _hair(paths):
    d = pd.read_csv(paths[0], skiprows=106, header=None, low_memory=False)
    _check(
        d.iloc[1, 0] == "Axisscale" and d.iloc[-1, 4:].isna().all(),
        "Unexpected SPC export",
    )
    rows = d.iloc[2:-1]
    cols = ["observation_id", "subfile", "dye_type", "color", "brand", "sample_id"]
    m = rows.iloc[:, 1:7].set_axis(cols, axis=1)
    _check(not rows.iloc[:, 1:-1].isna().any().any(), "Incomplete hair spectrum")
    return [_block("hair", rows.iloc[:, 7:-1], d.iloc[1, 7:-1], m)]


def _soil(paths):
    d = pd.read_csv(paths[0]).set_index("Label", verify_integrity=True)
    copies = d.index.str.endswith(" - Copy")
    for key in d.index[copies]:
        _check(
            d.loc[key].equals(d.loc[key.removesuffix(" - Copy")]),
            "Conflicting duplicate",
        )
    d = d[~copies]
    m = d.iloc[:, :3].reset_index().rename(columns={"Label": "observation_id"})
    m["sample_id"] = m.Color + "_" + m.Soil
    return [_block("burial", d.iloc[:, 3:], d.columns[3:], m)]


def _fabric(paths):
    blocks = []
    controls = {}
    for path in paths:
        d = pd.read_csv(path, skiprows=8, dtype=str)
        _check(d.iloc[:, 2].equals(d.iloc[:, 3]), "Fabric class disagreement")
        d = d.drop_duplicates()
        records = []
        values = []
        axis = d.columns[4:-1]
        for r in d.itertuples(index=False, name=None):
            code, medium, week = r[2].split("_")
            dye = {"mag": "magenta", "blue": "blue"}[code]
            key = "scan_" + r[1]
            x = np.asarray(r[4:-1], float)
            if week == "0":
                if medium == "ocean":
                    _check(
                        np.array_equal(controls.pop(key), x),
                        "Mismatched shared control",
                    )
                    continue
                controls[key] = x
                medium = "control"
            values.append(x)
            if medium == "control" and r[1] in ("36831", "36832"):
                key = dye + "_" + key
                dye = "unresolved"
            records.append(
                {
                    "observation_id": key,
                    "sample_id": dye + "_" + medium,
                    "dye": None if dye == "unresolved" else dye,
                    "medium": medium,
                    "week": int(week),
                }
            )
        blocks.append(
            _block(code + "_" + d.iloc[0, 2].split("_")[1], values, axis, records)
        )
    _check(
        not controls
        and len(set().union(*(set(b[3].observation_id) for b in blocks)))
        == sum(len(b[3]) for b in blocks),
        "Ambiguous fabric scan",
    )
    return blocks


def _redye(paths):
    blocks = []
    for j, path in enumerate(paths):
        d = pd.read_csv(path, skiprows=8, dtype=str)
        _check(d.iloc[:, 2].equals(d.iloc[:, 3]), "Contradictory textile labels")
        x = d.iloc[:, 4:-1].to_numpy(float)
        axis = np.asarray(d.columns[4:-1], float)
        m = []
        for k, r in d.iterrows():
            code = r.iloc[2]
            if code.startswith("rredye"):
                first, second = "red", code[6:]
            elif code.endswith("behrwhite"):
                first, second = (
                    {"r": "red", "w": "white", "g": "green"}[code[0]],
                    "behr_white",
                )
            else:
                first, second = code, "none"
            if pd.notna(r.iloc[1]):
                key = "scan_" + r.iloc[1]
            else:
                original = blocks[0]
                _check(
                    np.array_equal(axis, original[2][: len(axis)]),
                    "Changed textile grid",
                )
                dist = cdist(
                    x[k : k + 1], original[1][:, : len(axis)], metric="cosine"
                )[0]
                (ix,) = np.flatnonzero(dist < 1e-10)
                _check(original[3].iloc[ix].sample_id == code, "Wrong painted sample")
                key = original[3].iloc[ix].observation_id
            m.append(
                {
                    "observation_id": key,
                    "sample_id": code,
                    "underlying": first,
                    "overlay": second,
                }
            )
        blocks.append(_block(["table_one", "table_two"][j], x, axis, m))
    return blocks


def _group(groups, prefix, axis, x, row):
    data = groups.setdefault(prefix, {})
    grid = np.asarray(axis, float)
    group = data.setdefault(grid.tobytes(), (grid, [], []))
    group[1].append(x)
    group[2].append(row)


def _packs(groups):
    return [
        _block(f"{prefix}_{j:02d}", x, a, m)
        for prefix, sets in groups.items()
        for j, (a, x, m) in enumerate(sets.values(), 1)
    ]


def _adenine(paths):
    table = pd.read_csv(paths[1], dtype=str, keep_default_na=False, na_values=["NA"])
    groups = {}
    metadata = []
    with ZipFile(paths[0]) as z:
        names = {n for n in _members(z, 150_000_000) if n.endswith(".txt")}
        for lab, substrate, laser, method, code, role, dose, batch, rep in table.iloc[
            :, :9
        ].itertuples(index=False, name=None):
            _check(method == substrate + "@" + laser, "Laser code")
            stem = f"{lab}_{substrate}_{laser}_{code}_{batch}"
            key = stem + ("_" + rep if pd.notna(rep) and rep else "")
            name = f"Dataset/{key}.txt"
            names.remove(name)
            grid, signal = np.loadtxt(io.BytesIO(z.read(name)), unpack=True)
            row = {
                "observation_id": key,
                "sample_id": stem,
                "lab": lab,
                "substrate": substrate,
                "laser_nm": int(laser),
                "method_code": method,
                "standard_code": code,
                "source_role": role,
                "conc": float(dose),
                "batch": "batch_" + batch,
                "replica": rep,
            }
            metadata.append(row)
            _group(groups, "native", grid, signal, row)
        _check(not names, "Unpaired native spectrum")
    return _packs(groups) + [
        _block("common", table.iloc[:, 9:], table.columns[9:], metadata)
    ]


def _uric(paths):
    groups = {}
    with ZipFile(paths[0]) as z:
        for name in _members(z, 35_000_000):
            if not name.endswith(".txt") or name.endswith("read me.txt"):
                continue
            axis, signal = np.loadtxt(io.BytesIO(z.read(name)), unpack=True)
            parts = PurePosixPath(name).parts
            figure = parts[1]
            subject = "/".join(parts[2:-1])
            duration = re.search(r"(\d+(?:\.\d+)?)min", subject)
            level = re.search(r"^(\d+(?:\.\d+)?)uM/", subject)
            reagent = next(
                (v for v in ("4ATP", "CV", "MB", "R6G", "UA") if v in subject.upper()),
                None,
            )
            row = {
                "observation_id": name,
                "sample_id": str(PurePosixPath(name).parent),
                "figure": figure,
                "reagent_code": reagent,
                "duration_min": float(duration[1]) if duration else None,
                "nominal_uM": float(level[1]) if level else None,
            }
            _group(groups, "baseline", axis, signal, row)
    return _packs(groups)


def _betalactams(paths):
    groups = {}
    previous = {}
    with ZipFile(paths[0]) as z:
        for name in _members(z):
            file = PurePosixPath(name)
            if name.endswith("Powder.csv"):
                drug = file.stem.removesuffix("Powder")
                d = pd.read_csv(
                    io.BytesIO(z.read(name)), header=None, skiprows=3, encoding="latin1"
                )
                for axis, cols, laser in [
                    (0, [1, 2], 1064),
                    (0, [3, 4], 785),
                    (5, [6, 7], 532),
                    (8, [9, 10], 633),
                ]:
                    for col in cols:
                        # Keep labelled intensity channels only, never the SG trace.
                        if not d[axis].isna().equals(d[col].isna()):
                            continue
                        frame = d[[axis, col]].dropna()
                        row = {
                            "observation_id": f"{file.stem}_column_{col + 1}",
                            "sample_id": drug + "_powder",
                            "drug": drug,
                            "laser_nm": laser,
                        }
                        _group(
                            groups,
                            "powder",
                            frame[axis],
                            frame[col].to_numpy(float),
                            row,
                        )
            elif "/colloids/" in name and name.endswith(".csv"):
                axis, signal = np.loadtxt(
                    io.BytesIO(z.read(name)), delimiter=",", unpack=True
                )
                row = {
                    "observation_id": file.name,
                    "sample_id": file.stem,
                    "colloid": file.stem.removesuffix("NP"),
                }
                _group(groups, "uv", axis, signal, row)
            elif name.endswith(".asc"):
                raw = z.read(name)
                if file.name.endswith("50umx50um-ND2.asc"):
                    _check(len(raw.splitlines()) == 9, "Unexpected matrix export")
                    continue
                axis, signal = np.loadtxt(
                    io.BytesIO(raw.replace(b",", b".")), unpack=True
                )
                if "SemNp" in file.stem:
                    if file.name in previous:
                        _check(
                            np.array_equal(signal, previous[file.name]),
                            "Conflicting reference",
                        )
                        continue
                    previous[file.name] = signal
                drug = (
                    "Meropenem" if file.stem.startswith("Meropenem") else "Ampicilina"
                )
                metal = next(k for k in ("SemNp", "Co", "Cu", "V") if k in file.stem)
                row = {
                    "observation_id": file.name,
                    "sample_id": drug + "_" + metal,
                    "drug": drug,
                    "colloid": metal,
                }
                _group(groups, "sers", axis, signal, row)
            elif "/AmpBi/" in name and name.endswith(".csv") and "Correcao" not in name:
                axis, signal = np.loadtxt(
                    io.BytesIO(z.read(name)), delimiter=",", unpack=True
                )
                metal = "Bi" if "BiNp" in file.name else "unspecified"
                row = {
                    "observation_id": file.name,
                    "sample_id": "Ampicilina_" + metal,
                    "drug": "Ampicilina",
                    "colloid": None if metal == "unspecified" else metal,
                }
                _group(groups, "sers", axis, signal, row)
    return _packs(groups)


def read(paths, layout):
    return {
        "glehnia_counterfeits": _glehnia,
        "locust_hemolymph": _locust,
        "hair_burial": _soil,
        "hair_colorants_spc": _hair,
        "cotton_immersion": _fabric,
        "cotton_redye": _redye,
        "adenine_interlab": _adenine,
        "uric_coadsorption": _uric,
        "betalactam_raman": _betalactams,
    }[layout](paths)
