"""Experimental IR and Raman series with explicit source keys."""

import io
import re
from pathlib import Path, PurePosixPath
from zipfile import ZipFile

import numpy as np
import pandas as pd
from scipy.io import loadmat


def _check(test, reason):
    if not test:
        raise ValueError(reason)


def _block(name, x, axis, meta):
    m = pd.DataFrame(meta).reset_index(drop=True)
    a = np.asarray(axis, float)
    x = np.asarray(x, float)
    _check(
        x.shape == (len(m), len(a))
        and m.observation_id.is_unique
        and not m[["sample_id", "observation_id"]].isna().any().any(),
        "Ambiguous observation",
    )
    _check(
        len(a) > 1
        and np.isfinite(a).all()
        and (np.all(np.diff(a) > 0) or np.all(np.diff(a) < 0)),
        "Invalid axis",
    )
    _check(
        not np.isinf(x).any() and np.isfinite(x).any(axis=1).all(), "Missing spectra"
    )
    return name, x, a, m


def _members(z, limit=250_000_000):
    names = z.namelist()
    _check(
        len(names) == len(set(names)) <= 20000
        and sum(m.file_size for m in z.filelist) <= limit,
        "Archive budget",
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


def _aerosol(paths):
    (path,) = paths
    doses = {}
    with open(path, encoding="utf-8-sig") as src:
        for line in src:
            if not line.startswith("#"):
                break
            if "=" in line:
                key, value = line[1:].split("=")
                _check(key.strip() not in doses, "Duplicate thickness key")
                doses[key.strip()] = float(value)
    d = pd.read_csv(path, comment="#", skipinitialspace=True)
    ids = d.columns[1:]
    _check(
        set(ids) == set(doses) and d.columns[0] == "Wavenumbers", "Thickness mismatch"
    )
    return [
        _block(
            "deposits",
            d.iloc[:, 1:].T,
            d.Wavenumbers,
            {
                "observation_id": ids,
                "sample_id": ids,
                "thickness_cm": [doses[k] for k in ids],
            },
        )
    ]


def _ice(paths):
    result = []
    for key, p in zip(("h2co", "co2"), paths[:2], strict=True):
        df = pd.read_csv(p, dtype=str, sep=";", na_values="NAN")
        bands = df.loc[df.Wavenumber.notna()]
        x = bands.filter(regex=r"^Absorbance_\d+$")
        _check(
            list(x) == [f"Absorbance_{j}" for j in range(len(x.columns))],
            "Absorbance sequence",
        )
        meta = [
            {"observation_id": f"{key}_{col}", "sample_id": key, "ice": key}
            for col in x
        ]
        result.append(_block(key, x.T, bands.Wavenumber, meta))
    return result


def _oxygen(paths):
    result = []
    for p in paths:
        name = Path(p).stem.removesuffix("_IR")
        with open(p) as src:
            key, *times = src.readline().strip().split("\t")
            _check(key == "# Wavenumber", "Missing time header")
            matrix = np.loadtxt(src)
        meta = [
            {"observation_id": f"{name}_t{t}", "sample_id": name, "minutes": int(t)}
            for t in times
        ]
        result.append(_block(name, matrix[:, 1:].T, matrix[:, 0], meta))
    return result


def _titration(paths):
    result = []
    for key, name, p in zip(
        ("protein", "surfactant"),
        ("prtntitrationnewwvcorr", "surftitrationnewwvcorr"),
        paths[4:6],
        strict=True,
    ):
        array = loadmat(p, variable_names=[name])[name]
        meta = [
            {
                "observation_id": f"{key}_c{j + 2}",
                "sample_id": key,
                "source_column": j + 2,
            }
            for j in range(array.shape[1] - 1)
        ]
        result.append(_block(key, array[:, 1:].T, array[:, 0], meta))
    return result


def _bones(paths):
    (p,) = paths
    d = pd.read_csv(p, header=None, nrows=8, index_col=0, dtype=str).T
    matrix = np.loadtxt(p, skiprows=8, delimiter=",")
    _check(
        (d.Spectrum.str.split("_").str[0] == d["sample"]).all()
        and d.Units.eq("a.u.").all(),
        "Bone label mismatch",
    )
    d = d.rename(columns={"sample": "sample_id", "bone type": "bone_type"})
    d["observation_id"] = d.bone + "_" + d.Spectrum
    _check(
        d.groupby("sample_id")[["age", "sex", "pathology"]].nunique().le(1).all().all(),
        "Inconsistent mouse",
    )
    d["age"] = pd.to_numeric(d.age)
    return [_block("bones", matrix[:, 1:].T, matrix[:, 0], d)]


def _nutrients(paths):
    series = {}
    grid = None
    with ZipFile(paths[0]) as z:
        for n in _members(z):
            if "/Raman_Raw_SpectraData/" not in n or not n.endswith("_overtime.mat"):
                continue
            d = loadmat(io.BytesIO(z.read(n)))
            axis = d["wavenumbersS"].ravel()
            _check(
                grid is None or np.array_equal(grid, axis), "Raman grid disagreement"
            )
            grid = axis
            for key, values in d.items():
                if key.startswith("_") or key == "wavenumbersS":
                    continue
                treatment, t = key.split("_")
                for j, v in enumerate(values, 1):
                    code = f"{key}_r{j}"
                    row = series.setdefault(
                        v.tobytes(),
                        (
                            v,
                            {
                                "observation_id": code,
                                "sample_id": key,
                                "treatment": treatment,
                                "minutes": float(t),
                                "origins": [],
                            },
                        ),
                    )[1]
                    _check(row["treatment"] == treatment, "Duplicate across media")
                    row["origins"].append(code)
                    if row["minutes"] != int(t):
                        row["minutes"] = np.nan
                        row["sample_id"] = treatment + "_ambiguous"
    vectors, meta = zip(*series.values(), strict=True)
    for r in meta:
        r["origins"] = " | ".join(r["origins"])
    return [_block("cytoplasm", np.vstack(vectors), grid, meta)]


def _beverage(paths):
    d = pd.read_csv(paths[0], float_precision="round_trip")
    x = d.iloc[:, :-2]
    _check(list(x) == [f"Band_{j + 1}" for j in range(x.shape[1])], "Band order")
    m = (
        d[["class label", "Time"]]
        .rename(columns={"class label": "beverage_code", "Time": "time_code"})
        .copy()
    )
    m["observation_id"] = [f"row_{j + 2}" for j in d.index]
    m["sample_id"] = (
        "class_" + m.beverage_code.astype(str) + "_time_" + m.time_code.astype(str)
    )
    dupe = x.duplicated(keep=False)
    groups = {}
    for j in d.index[dupe]:
        groups.setdefault(x.iloc[j].values.tobytes(), []).append(j)
    for group in groups.values():
        for k in ("beverage_code", "time_code"):
            if m.loc[group, k].nunique() > 1:
                m[k] = m[k].astype(float)
                m.loc[group, k] = np.nan
        m.loc[group, "sample_id"] = "shared_" + str(group[0] + 2)
    return [_block("pixels", x, np.arange(1, x.shape[1] + 1), m)]


def read(paths, layout):
    return {
        "aerosol_deposition": _aerosol,
        "irradiated_ices": _ice,
        "oxygen_ice_series": _oxygen,
        "protein_titration": _titration,
        "murine_bones": _bones,
        "cell_nutrients": _nutrients,
        "urine_spikes": _urine,
        "weathered_particles": _weathered,
        "marine_flights": _flights,
        "droplet_maps": _maps,
        "sugar_scans": _sugars,
        "plastic_fractions": _particles,
        "beverage_stains": _beverage,
    }[layout](paths)


def _maps(paths):
    import nirs4all_formats as fmt

    result = []
    with ZipFile(paths[0]) as z:
        for n in _members(z):
            if not n.endswith(".wdf"):
                continue
            code, rep = re.findall(r"\d+", Path(n).name)
            variant = "wide" if Path(n).stem.startswith("map_") else "short"
            name = f"{variant}_{code}_{rep}"
            rows = fmt.open_bytes(Path(n).name, z.read(n))
            signals = [r["signals"]["raw_counts"] for r in rows]
            a = signals[0]["axis"]["values"]
            _check(
                all(
                    s["axis"]["values"] == a and s["axis"]["unit"] == "cm-1"
                    for s in signals
                ),
                "Map axis mismatch",
            )
            m = [
                {
                    "observation_id": f"{name}_{j}",
                    "sample_id": "mix_" + code,
                    "treatment": "mix_" + code,
                    "replicate": rep,
                    "map_name": name,
                    "x_um": r["metadata"]["spatial_x"],
                    "y_um": r["metadata"]["spatial_y"],
                }
                for j, r in enumerate(rows)
            ]
            result.append(_block(name, [s["values"] for s in signals], a, m))
    return result


def _sugars(paths):
    base = "Raw data/Experimental data from sugar mixtures/Raw data files/"
    fields = ["Sucrose", "Fructose", "Maltose", "Glucose", "Water"]
    result = []
    with ZipFile(paths[0]) as z:
        names = _members(z, 7_000_000_000)
        for tag, tail in [("standard", ""), ("fast", "_Fast")]:
            prefix = base + "Sugar_Concentration_Test" + tail
            files = [
                prefix + "_ALL_" + kind + ".csv" for kind in ("metadata", "spectra")
            ]
            _check(
                all(n in names and z.getinfo(n).file_size < 100_000_000 for n in files),
                "Invalid aggregate file",
            )
            with z.open(files[0]) as f:
                labels = pd.read_csv(f).set_index("filename", verify_integrity=True)
            with z.open(files[1]) as f:
                d = pd.read_csv(f, index_col="Wavenumber [cm-1]")
            _check(set(labels.index) == set(d.columns), "Measurement mismatch")
            m = labels.loc[d.columns].rename(
                columns={s + " [ul]": s.lower() + "_ul" for s in fields}
            )
            m["sample_id"] = m.row + m.col.astype(str) + "_" + m.plate.astype(str)
            _check(
                (m.filter(regex="_ul$").sum(axis=1) == m["Total Volume [ul]"]).all(),
                "Invalid volumes",
            )
            m["observation_id"] = m.index
            result.append(_block(tag, d.T, d.index, m))
    return result


def _particles(paths):
    result = []
    for name, p in zip(
        ("pvc", "library", "hdpe"), (paths[0], paths[1], paths[3]), strict=True
    ):
        f = pd.read_csv(p, dtype={"measurement_id": str})
        fields = ["plastic_type", "color", "fraction", "measurement_id"]
        w = f.pivot(index=fields, columns="wavelength", values="reflectance")
        _check(w.notna().all().all(), "Incomplete scans")
        m = w.index.to_frame(index=False)
        m["sample_id"] = m[fields[:3]].agg("_".join, axis=1)
        m["observation_id"] = name + "_" + m.sample_id + "_" + m.measurement_id
        result.append(_block(name, w, w.columns, m))
    return result


def _flights(paths):
    from PIL import Image

    result = []
    p = {Path(item).stem: item for item in paths}
    for campaign in ("Apr22", "7Feb24", "21Feb24"):
        indices = []
        m = []
        with ZipFile(p["masks_" + campaign]) as z:
            shape = None
            for n in _members(z, 900_000_000):
                if not re.match("0[12356]_", n):
                    continue
                with Image.open(z.open(n)) as image:
                    _check(
                        image.mode == "L" and (shape is None or image.size == shape),
                        "Mask geometry",
                    )
                    shape = image.size
                    idx = np.flatnonzero(np.asarray(image) == 255)
                _check(len(idx) > 0, "Empty mask")
                indices.append(idx)
                code = Path(n).stem[3:]
                m.append(
                    {
                        "observation_id": campaign + "_" + code,
                        "sample_id": campaign,
                        "polymer": code,
                        "mask_pixels": len(idx),
                    }
                )
        all_idx, cnt = np.unique(np.concatenate(indices), return_counts=True)
        indices = [
            np.setdiff1d(ix, all_idx[cnt > 1], assume_unique=True) for ix in indices
        ]
        for row, ix in zip(m, indices, strict=True):
            _check(len(ix) > 0, "Empty exclusive mask")
            row["overlap_removed"] = row["mask_pixels"] - len(ix)
            row["mask_pixels"] = len(ix)
        channels = {}
        with ZipFile(p["cube_" + campaign]) as z:
            for n in _members(z, 4_200_000_000):
                wave = int(Path(n).stem[-4:])
                if wave < 940:
                    continue
                with Image.open(z.open(n)) as image:
                    _check(
                        image.mode == "L"
                        and image.size == shape
                        and wave not in channels,
                        "Cube geometry",
                    )
                    flat = np.asarray(image).ravel()
                    channels[wave] = [flat[idx].mean() for idx in indices]
        axis = list(range(940, 1701, 10))
        _check(sorted(channels) == axis, "Missing cube bands")
        result.append(
            _block(
                "flight_" + campaign, np.array([channels[w] for w in axis]).T, axis, m
            )
        )
    return result


def _weathered(paths):
    table = next(p for p in paths if Path(p).name == "content.xlsx")
    labels = {}
    for key, kind, _, included, _, remarks in pd.read_excel(
        table, header=None
    ).itertuples(index=False, name=None):
        if re.fullmatch(r"(?:wea|sta)-\d+", str(key)):
            _check(key not in labels, "Duplicate type")
            labels[key] = {
                "polymer": np.nan if kind == "/" else kind,
                "reference_set": included.lower(),
                "identification": remarks,
            }
    groups = {}
    for p in paths:
        if Path(p).suffix != ".txt":
            continue
        key = Path(p).stem
        axis, y = np.loadtxt(p, unpack=True)
        name = f"raman_{len(axis)}_{round(axis[0] * 100)}"
        grid, values, meta = groups.setdefault(name, (axis, [], []))
        _check(np.allclose(axis, grid, rtol=0, atol=2e-10), "Wavenumber grid mismatch")
        values.append(y)
        meta.append(
            dict(
                observation_id=key,
                sample_id=key,
                origin=key.split("-")[0],
                **labels.pop(key),
            )
        )
    _check(not labels, "Missing microplastic record")
    return [_block(name, x, a, m) for name, (a, x, m) in groups.items()]


def _urine(paths):
    refs = {}
    with ZipFile(paths[0]) as z:
        names = _members(z)
        for n in names:
            if not n.endswith(".xlsx"):
                continue
            rows = pd.read_excel(io.BytesIO(z.read(n)), header=None)
            schema = {
                4: [(0, 3, None)],
                3: [],
                11: [(6, None, 10)],
                14: [(0, 3, 5), (8, 10, 13)],
            }
            for start, b, g in schema[rows.shape[1]]:
                for r in rows.itertuples(index=False, name=None):
                    if pd.isna(r[start]):
                        continue
                    key = r[start].strip()
                    _check(key not in refs, "Duplicate reference")
                    refs[key] = (
                        np.nan if b is None else float(r[b]),
                        np.nan if g is None else float(r[g]),
                    )
        grid = None
        meta = []
        values = []
        for n in names:
            if not n.lower().endswith(".csv"):
                continue
            key = Path(n).stem
            group = Path(n).parent.name
            a, y = np.loadtxt(z.open(n), delimiter=",", skiprows=2, unpack=True)
            _check(grid is None or np.array_equal(grid, a), "Urine axis mismatch")
            grid = a
            values.append(y)
            b, g = refs.get(key, (np.nan, np.nan))
            if group == "Ur_BSA_A4 Repeat":
                b = float(re.fullmatch(r"BSA_(\d+)ppm_A4\d+[a-z]", key)[1])
            ppm = re.search(r"_(\d+)ppm_", key)
            if ppm and float(ppm[1]) not in (b, g):
                b, g = np.nan, np.nan
            meta.append(
                {
                    "observation_id": key,
                    "sample_id": group,
                    "bsa_ppm": b,
                    "glucose_ppm": g,
                }
            )
    return [_block("urine", values, grid, meta)]
