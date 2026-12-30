"""Measured workbook layouts. Keep observation grain and source masks."""

from __future__ import annotations

from pathlib import Path
from typing import cast

import numpy as np
import pandas as pd


def _need(condition, reason):
    if not condition:
        raise ValueError(reason)


def _sheet(file, name=0):
    return pd.read_excel(file, sheet_name=name, header=None, keep_default_na=False).replace("", np.nan)


def _block(name, x, axis, labels):
    frame = pd.DataFrame(labels).reset_index(drop=True)
    data = np.asarray(x, dtype=float)
    grid = np.asarray(axis, dtype=float)
    _need(data.shape == (len(frame), len(grid)), "Misaligned table")
    _need(
        frame.observation_id.notna().all() and frame.observation_id.is_unique,
        "Ambiguous observation",
    )
    _need(np.all(np.diff(grid) > 0) or np.all(np.diff(grid) < 0), "Non-monotone axis")
    return name, data, grid, frame


def _run_links(columns, runs):
    expected = {f"Run{n:02d}_rep{r}": n for n in range(1, 29) for r in range(1, 4)}
    _need(
        len(columns) == len(expected) and set(columns) == set(expected),
        "Incorrect CCD replicates",
    )
    _need(
        runs.index.is_unique and set(runs.index) == set(expected.values()),
        "Incorrect CCD runs",
    )
    labels = runs.loc[[expected[c] for c in columns]].copy()
    labels["observation_id"] = columns
    labels["sample_id"] = [c.split("_")[0] for c in columns]
    return labels


def _hesperidin(paths):
    t = _sheet(paths[0], "CCD_data").iloc[1:].astype(float).set_index(0)
    t.columns = [
        "mass_g",
        "extraction_minutes",
        "extraction_ph",
        "neutralisation_ph",
        "corrected_yield",
    ]
    s = _sheet(paths[1], "FTIR-spectra_28_runs")
    return [
        _block(
            "atr",
            s.iloc[1:, 1:].T,
            s.iloc[1:, 0],
            _run_links(s.iloc[0, 1:].tolist(), t),
        )
    ]


def _pulp_links(refs, codes, analytes):
    """Use a sample-level assay only within one concordant workbook group."""
    direct = refs.loc[~refs.index.duplicated(keep=False)]
    groups = {}
    for key, group in refs.groupby(refs.index.str.split(".", regex=False).str[0]):
        values = group[analytes].to_numpy(dtype=float)
        ok = group[["wood_type", "batch"]].nunique(dropna=False).eq(1).all()
        same = np.allclose(values, values[0], rtol=1e-10, atol=1e-10, equal_nan=True)
        groups[key] = (group.sort_index(), bool(ok and same))
    labels = direct.reindex(codes).reset_index()
    labels["pulp_code"] = [s.split(".")[0].split()[0] for s in codes]
    ref_codes, links, concordance = [], [], []
    for row, (code, key) in enumerate(zip(codes, labels.pulp_code, strict=True)):
        _need(key in groups, "Unknown pulp")
        group, ok = groups[key]
        concordance.append("consistent" if ok else "mixed")
        if code in direct.index:
            ref_codes.append(code)
            links.append("exact")
        else:
            _need(ok, "Conflicting pulp assays")
            # Lexical first representative after checking every replicate.
            labels.loc[row, refs.columns] = group.iloc[0]
            ref_codes.append(group.index[0])
            links.append("pulp")
    labels["reference_code"] = ref_codes
    labels["reference_basis"] = links
    labels["pulp_concordance"] = concordance
    return labels


def _pulp(paths):
    out = []
    analytes = [
        "carboxylic_acids",
        "sugars",
        "alcohols",
        "fatty_acids",
        "stearic_acid",
        "triterpenoids_prenols",
        "betulinol",
        "triglycerides",
        "steryl_esters",
        "other_esters",
        "other",
        "small_molecules",
        "short_gc",
        "long_gc",
        "total_gc",
        "gravimetric",
    ]
    for j, (file, mode) in enumerate(zip(paths, ("nir", "raman"), strict=True)):
        with pd.ExcelFile(file) as book:
            refs = _sheet(book, "extractive contents").iloc[2 - j :].dropna(axis=1, how="all").copy()
            refs.columns = ["wood_type", "batch", "code", *analytes]
            refs[analytes] = refs[analytes].astype(float)
            refs = refs.set_index("code")
            initial = set()
            for k, view in enumerate(("raw", "derivative", "snv", "combined", "filtered")):
                t = _sheet(book, k + 2).dropna(how="all")
                codes = t.iloc[2:, 0].tolist()
                if k == 0:
                    initial = set(codes)
                    _need(
                        len(initial) == [432, 198][j] and len(initial - set(refs.index)) == [1, 25][j],
                        "Pulp reference coverage",
                    )
                _need(
                    set(codes) == initial if k < 4 else set(codes) < initial,
                    "Unexpected selection",
                )
                labels = _pulp_links(refs, codes, analytes)
                labels["observation_id"] = [mode + "_" + s for s in codes]
                out.append(_block(mode + "_" + view, t.iloc[2:, 1:], t.iloc[1, 1:], labels))
    return out


def _blend(paths):
    t = _sheet(paths[0], "Sheet1")
    labels = t.iloc[1:, [0, 1, 2, 3, 4, 5, 131, 132, 134]].copy()
    labels.columns = [
        "trial",
        "minutes",
        "nominal_pct",
        "label",
        "configuration",
        "observation_id",
        "serial",
        "temperature",
        "timestamp",
    ]
    labels["nominal_pct"] = labels.nominal_pct.astype(float)
    _need(
        (labels.label.str.rstrip("%").astype(float) == labels.nominal_pct).all(),
        "Concentration label",
    )
    _need(
        labels.groupby("trial").configuration.nunique().eq(1).all() and labels.groupby(["configuration", "nominal_pct"]).ngroups == 12,
        "Invalid process design",
    )
    _need(
        labels.minutes.between(10, 15).all() and labels.timestamp.is_unique,
        "Ambiguous sample times",
    )
    labels["speed_rpm"] = labels.configuration.map({"X1": 27, "X2": 27, "X3": 13.5, "X4": 13.5})
    labels["batch_kg"] = labels.configuration.map({"X1": 0.5, "X2": 1, "X3": 0.5, "X4": 1})
    _need(labels.speed_rpm.notna().all(), "Unknown process configuration")
    return [_block("nir", t.iloc[1:, 6:131], t.iloc[0, 6:131], labels)]


def _phbv(paths):
    out = []
    for name in ("DA", "DB", "DC", "DD"):
        t = _sheet(paths[1], name)
        order = [
            "Fructose",
            "u_Fructose",
            "Propionic Acid",
            "u_Propionic Acid",
            "NH4Cl",
            "u_NH4Cl",
        ]
        if name == "DA":
            order = order[::2]
        n = len(order)
        _need(t.iloc[1, :n].tolist() == order, "Unexpected assay columns")
        labels = t.iloc[2:, :n].astype(float)
        labels.columns = [s.lower().replace(" ", "_") for s in order]
        labels["series"] = name
        labels["observation_id"] = [f"{name}_{r + 1}" for r in labels.index]
        out.append(_block(name.lower(), t.iloc[2:, n:], t.iloc[1, n:], labels))
    return out


def _peg(paths):
    out = []
    for n, key in enumerate(["normalized", "processed"]):
        t = _sheet(paths[0], n)
        names = t.iloc[1:, 0]
        labels = names.str.extract(r"^PEG(?P<grade>\d{2})k \((?P<subset>calibration|validation/test)\)$")
        _need(
            labels.notna().all().all() and labels.groupby("grade").subset.nunique().eq(2).all(),
            "PEG groups",
        )
        labels["nominal_mass"] = labels.pop("grade").astype(float)
        labels["observation_id"] = names
        out.append(_block(key, t.iloc[1:, 1:], t.iloc[0, 1:], labels))
    _need(
        set(out[0][3].observation_id) == set(out[1][3].observation_id),
        "Unpaired PEG views",
    )
    return out


def _urban(paths):
    out = []
    for file, name in zip(paths[:4], ["sediments", "storm_03_06", "storm_18_10", "suspended"], strict=True):
        t = pd.read_excel(file, header=None, keep_default_na=False, dtype=object).replace("", np.nan)
        labels = {
            "observation_id": [f"{name}_{n}" for n in range(2, t.shape[1] + 1)],
            "particle_label": t.iloc[0, 1:].astype(str).tolist(),
            "collection": name,
        }
        out.append(_block(name, t.iloc[1:, 1:].T, t.iloc[1:, 0], labels))
    uv = pd.read_csv(paths[4], sep=";")
    _need(uv.iloc[:, 0].duplicated().any(), "Review revised UV film grid")
    return out


def _snow(paths):
    t = _sheet(paths[0], "Ark1")
    labels = t.iloc[1:, :9].copy()
    labels.columns = [
        "code",
        "genus",
        "species",
        "isolate",
        "medium",
        "temperature",
        "conditions",
        "br",
        "tr",
    ]
    _need(
        labels.isolate.nunique() == 45 and labels.groupby("isolate")[["genus"]].nunique().eq(1).all().all(),
        "Isolate collision",
    )
    labels["sample_id"] = "isolate_" + labels.isolate.astype(str)
    labels["observation_id"] = [f"{c}_{r + 1}" for r, c in labels.code.items()]
    return [_block("ftir", t.iloc[1:, 9:], t.iloc[0, 9:], labels)]


def _sites(paths):
    sites = pd.read_csv(paths[0], encoding="latin1", dtype=str)
    sites = sites.set_index(sites["Site Code"].str.lower(), verify_integrity=True)
    groups = {}
    with pd.ExcelFile(paths[1]) as book:
        for name in book.sheet_names:
            code, date = name.split()
            t = _sheet(book, name).iloc[1:, :3].dropna(how="all")
            key = code.lower()
            m = {"observation_id": name, "site": code, "sheet_date": date}
            if key in sites.index:
                site = sites.loc[key]
                m.update(
                    table_date=site["Sampling date"],
                    reported_device=site["Spectrometer model"],
                )
            groups.setdefault(tuple(t.iloc[:, 0]), []).append((t.iloc[:, 1], m))
    _need(sum(map(len, groups.values())) == 40, "Unexpected site count")
    return [_block(f"mean_{len(a)}", np.vstack([x for x, _ in rows]), a, [m for _, m in rows]) for a, rows in groups.items()]


def _calibrated_overlap(processed, native):
    """Check all contiguous offsets without fitting or altering the intensities."""

    def centered_diff(x, order):
        delta = np.diff(x, n=order, axis=1)
        delta -= delta.mean(axis=1, keepdims=True)
        return delta / np.linalg.norm(delta, axis=1, keepdims=True)

    for order in (1, 2):
        ref = centered_diff(processed, order)
        scores = np.column_stack([np.sum(ref * centered_diff(native[:, k : k + 1397], order), axis=1) for k in range(5)])
        _need(
            np.isfinite(scores).all() and np.all(scores[:, 4] > 0.98) and np.all(scores[:, 4, None] > scores[:, :4]),
            "Unconfirmed Raman overlap",
        )
    return native[:, 4:]


def _immune(paths):
    from scipy.io import loadmat

    out = []
    for file, name in zip(paths, ["processed", "calibrated"], strict=True):
        d = loadmat(file, simplify_cells=True)
        treatment = np.char.strip(d["treatment"])
        _need(set(treatment) == {"PHA", "U"} and len(treatment) == 219, "Cell treatments")
        labels = {
            "observation_id": [f"{name}_{n + 1}" for n in range(len(treatment))],
            "treatment": treatment,
        }
        if name == "processed":
            out.append(_block(name, d["spectra"], d["wavenumber"], labels))
        else:
            _need(
                d["spectra"].shape == (219, 1401) and len(d["wavenumber"]) == 1397,
                "Review revised calibration grid",
            )
    _need(np.array_equal(out[0][3].treatment, treatment), "Changed treatment order")
    _need(
        np.array_equal(d["wavenumber"], np.arange(404, 1801)) and np.array_equal(d["wavenumber"], out[0][2]),
        "Different supplied Raman shifts",
    )
    overlap = _calibrated_overlap(out[0][1], d["spectra"])
    # The two views reuse the reading keys. They do not identify donors.
    out.append(_block("calibrated_overlap", overlap, d["wavenumber"], out[0][3]))
    return out


def _bath(file, name, sheet, row, col, end, kind):
    t = _sheet(file, sheet)
    keys = t.iloc[row, col + 1 : end].tolist()
    labels = {"observation_id": keys, "preparation": keys, "family": kind}
    return _block(name, t.iloc[row + 1 :, col + 1 : end].T, t.iloc[row + 1 :, col], labels)


def _carbyne(paths):
    t = _sheet(paths[0], "Figure 1b")
    out = [
        _block(
            "figure_1b",
            t.iloc[1:, 7:9].T,
            t.iloc[1:, 6],
            {"observation_id": t.iloc[0, 7:9].tolist()},
        )
    ]
    for letter in "abcd":
        name = "support_1" + letter
        t = _sheet(paths[0], "Supporting figure 1" + letter)
        out.append(_block(name, t.iloc[1:, 1:2].T, t.iloc[1:, 0], {"observation_id": [name]}))
    # Published views share intensities but use different shift columns.
    # Retain exactly those contiguous pairs with a reported abscissa.
    for figure, lengths in (("1c", (1555, 160)), ("2", (1720, 115))):
        t = _sheet(paths[0], "Figure " + figure).iloc[1:, :3].replace("--", np.nan)
        for column, count in enumerate(lengths, 1):
            pairs = t.iloc[:, [0, column]].astype(float).dropna()
            name = "figure_" + figure + "_" + "bc"[column - 1]
            _need(
                len(pairs) == count and np.all(np.diff(pairs.index) == 1),
                "Unexpected Raman figure interval",
            )
            out.append(
                _block(
                    name,
                    pairs.iloc[:, 1:2].T,
                    pairs.iloc[:, 0],
                    {"observation_id": [name]},
                )
            )
    return out


def read(paths: list[Path], layout: str) -> list:
    """Decode verified raw tables in manifest order without refitting curves."""
    if layout == "pani_bath":
        return [_bath(paths[0], name, k, 0, 0, 4, "pani" if k < 2 else "membrane") for k, name in enumerate(["uv_vis", "ftir_pani", "ftir_membrane"])]
    if layout == "microfibres_bath":
        return [
            _bath(paths[0], "cake", 0, 1, 0, 7, "cake"),
            _bath(paths[0], "materials", 0, 1, 8, 13, "materials"),
        ]
    if layout == "sameer_ftir":
        import xlrd

        sh = xlrd.open_workbook(paths[0]).sheet_by_name("A10")
        _need(sh.row_values(4) == ["cm-1", "%T"], "FTIR header")
        return [
            _block(
                "ftir",
                [sh.col_values(1, 5)],
                sh.col_values(0, 5),
                {"observation_id": ["A10"]},
            )
        ]
    readers = {
        "kraft_pulp": _pulp,
        "hesperidin_atr": _hesperidin,
        "powder_blend": _blend,
        "phbv_atr": _phbv,
        "peg_raman": _peg,
        "urban_pe": _urban,
        "snow_bacteria": _snow,
        "icos_understory": _sites,
        "immune_raman": _immune,
        "carbyne_raman": _carbyne,
    }
    return cast(list, readers[layout](paths))
