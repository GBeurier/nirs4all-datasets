"""Instrument-specific readers for published material and plant spectral collections."""

import re
from pathlib import Path
from typing import cast
from zipfile import ZipFile

import numpy as np
import pandas as pd


def _check(test, reason):
    if not test:
        raise ValueError(reason)


def _packs(rows):
    grouped = {}
    seen = set()
    for title, axis, y, item in rows:
        key = (title, item["observation_id"])
        _check(key not in seen, "Duplicate reading key")
        seen.add(key)
        axis = np.asarray(axis, dtype=float)
        y = np.asarray(y, dtype=float)
        _check(axis.shape == y.shape and y.ndim == 1 and len(y) > 1, "Channel shape")
        _check(
            np.isfinite(axis).all()
            and (np.all(np.diff(axis) < 0) or np.all(np.diff(axis) > 0)),
            "Invalid grid",
        )
        groups = grouped.setdefault(title, {})
        data = groups.setdefault(axis.tobytes(), (axis, [], []))
        data[1].append(y)
        data[2].append(item)
    return [
        (
            f"{title}_{k}" if len(groups) > 1 else title,
            np.stack(x),
            a,
            pd.DataFrame(items),
        )
        for title, groups in grouped.items()
        for k, (a, x, items) in enumerate(groups.values(), 1)
    ]


def _native(name, payload):
    from nirs4all_formats import open_bytes

    (record,) = open_bytes(name, payload)
    key, signal = next(iter(record["signals"].items()))
    return (
        key,
        np.asarray(signal["axis"]["values"]),
        np.asarray(signal["values"]),
        record["metadata"],
    )


def _cells(paths):
    for p in paths:
        key, axis, y, m = _native("sample.0", p.read_bytes())
        label = m["bruker_opus_history"][0].split("\t")[2]
        exp, group, tech = re.fullmatch(r"([123])-(CONT|NS)-([123])\.0", label).groups()
        params = next(
            x["parameters"]
            for x in m["bruker_opus_params"].values()
            if x["label"] == "Sample Origin Parameters"
        )
        _check(
            params["SNM"] == label[:-2] and key == "absorbance",
            "Inconsistent cell sample",
        )
        yield (
            "atr",
            axis,
            y,
            {
                "observation_id": label[:-2],
                "sample_id": f"{exp}-{group}",
                "trial": "run_" + exp,
                "treatment": group,
                "aliquot": "rep_" + tech,
            },
        )


def _membranes(paths):
    for p in paths:
        _check(p.stem in ("Chit", "Chit-LAC"), "Unrecognised membrane")
        _, axis, y, _ = _native(p.name, p.read_bytes())
        yield "ftir", axis, y, {"observation_id": p.stem, "treatment": p.stem}


def _heritage(paths):
    for p in paths:
        data = p.read_bytes()
        k, axis, y, _ = _native(p.name, data)
        tag = re.search(r" (KKT|ATR|log refl|ER)(?:\.[01])?$", p.stem, re.IGNORECASE)
        mode = tag[1].lower().replace(" ", "_") if tag else "er"
        material = re.sub(r"\.[01]\.?$", "", p.stem[: tag.start()] if tag else p.stem)
        opus = data.startswith(b"\x0a\x0a\xfe\xfe")
        if mode == "er" and (not opus or k != "reflectance"):
            mode = "uncertain"
        elif mode != "er" and k == "reflectance":
            mode = "conflict"
        yield (
            mode,
            axis,
            y,
            {
                "observation_id": p.name,
                "material_label": material,
                "file_mode": tag[1] if tag else "unspecified",
                "data_kind": k if opus else "text",
                "negative_channels": float((y < 0).sum()),
            },
        )


def _batch(paths):
    with ZipFile(paths[0]) as z:
        for name in z.namelist():
            if name.endswith(".spa"):
                _, run, phase, file = Path(name).parts
                key, a, x, m = _native(name, z.read(name))
                _check(key == "absorbance", "Unexpected batch signal")
                yield (
                    "reference" if run == "references_for_MCR" else phase,
                    a,
                    x,
                    {
                        "observation_id": run + "_" + phase + "_" + file,
                        "series": run,
                        "compartment": phase,
                        "scans": float(m["scan_count"]),
                        "omnic_seconds": float(m["omnic_timestamp_seconds"]),
                    },
                )
            elif name.endswith(".csv"):
                profile = np.loadtxt(z.open(name), delimiter=",")
                _check(
                    profile.shape in ((15, 39), (15, 59))
                    and np.all(np.diff(profile[-1]) > 0),
                    "Kinetic time keys",
                )


def _pellets(paths):
    table = pd.read_excel(paths[4], sheet_name="Spectra").to_numpy(float)
    with ZipFile(paths[1]) as z:
        for n in z.namelist():
            if n.endswith(".SPA"):
                rep, form = re.fullmatch(
                    r"EEOCM_FTIR_rep([12])_(raw_%T|processed_Abs)\.SPA", n
                ).groups()
                k, a, x, _ = _native(n, z.read(n))
                raw = form == "raw_%T"
                _check(
                    k == ("transmittance" if raw else "absorbance"),
                    "Invalid pellet signal",
                )
                _check(
                    np.allclose(table[:, 0], a, rtol=0, atol=0.00005),
                    "Axis disagrees with pellet table",
                )
                _check(
                    np.allclose(
                        table[:, int(rep) + (0 if raw else 2)],
                        x,
                        rtol=0,
                        atol=0.000051 if raw else 0.00000051,
                    ),
                    "Replicate disagrees with pellet table",
                )
                yield (
                    k,
                    a,
                    x,
                    {
                        "observation_id": "pellet_" + rep,
                        "sample_id": "EEOCM",
                        "replicate": "rep_" + rep,
                    },
                )


def _spe(payload):
    # This release consists of single-row, signed 32-bit WinSpec exports.
    _check(
        len(payload) == 9460
        and payload[42:44] == b"\x3c\x05"
        and payload[108:110] == payload[656:658] == b"\x01\x00",
        "Unexpected excipient frame",
    )
    return np.frombuffer(payload, dtype="<i4", offset=4100).astype(float)


def _excipients(paths):
    book = {}
    for pos, p in enumerate(paths):
        with ZipFile(p) as z:
            seen = set()
            for n in z.namelist():
                if n.endswith("/"):
                    continue
                q = Path(n)
                label, system = q.stem.rsplit("_", 1)
                no = int(label.split("_")[0])
                cat = q.parent.name.split("_", 1)[1]
                _check(
                    system == ("FT-Raman" if pos < 2 else "LF-785") and no not in seen,
                    "Excipient key",
                )
                seen.add(no)
                meta = {"observation_id": label, "sample_id": label, "category": cat}
                data = z.read(n)
                if pos == 0:
                    k, a, x, _ = _native(n, data)
                    _check(k == "raman", "Expected Raman data")
                    book[no] = [meta, a, x]
                    yield "ft_raman", a, x, meta
                else:
                    _check(book[no][0] == meta, "Excipient label mismatch")
                    if pos == 2:
                        y = _spe(data)
                        book[no].append(y)
                        yield "lf_pixel", np.arange(1, 1341), y, meta
                    else:
                        _, a, x, _ = _native(n, data)
                        if pos == 1:
                            _check(
                                np.array_equal(x, book[no][2])
                                and np.allclose(a, book[no][1], atol=1e-8, rtol=0),
                                "FT-Raman copy mismatch",
                            )
                        else:
                            _check(
                                np.array_equal(x[[0, -1]], book[no][3][[-1, 0]]),
                                "SPE and SPC endpoints disagree",
                            )
                            yield "lf_spc", a, x, meta
            _check(seen == set(range(1, 76)), "Excipient coverage")


def _beijing(paths):
    from openpyxl import load_workbook

    for p in paths[1:]:
        data = load_workbook(p, read_only=True, data_only=True)
        values = np.array(list(data.worksheets[0].values), dtype=float)
        data.close()
        _check(
            values.shape == (2001, 854)
            and np.array_equal(values[:, 0], np.arange(400, 2401)),
            "Unexpected Beijing columns",
        )
        view = p.stem.lower()
        for col, row in enumerate(values[:, 1:].T, 2):
            yield (
                view,
                values[:, 0],
                row,
                {
                    "observation_id": view + "_" + str(col),
                    "worksheet_column": float(col),
                },
            )


def _igneous(paths):
    # A reversible micrometre-to-nanometre conversion, without resampling.
    for p in (paths[0], paths[13]):
        for key, data in pd.read_excel(p, header=None, sheet_name=None).items():
            _check(
                "μm" in data.iloc[0, 0] and "REFF" in data.iloc[0, 1],
                "Missing rock header",
            )
            axis = data.iloc[2:, 0].to_numpy(float) * 1000
            for col in range(1, 5):
                if p == paths[0]:
                    rock, prep = key, data.iloc[1, col]
                else:
                    rock, prep = data.iloc[1, col].lower(), "unpolished"
                yield (
                    "reff",
                    axis,
                    data.iloc[2:, col].to_numpy(float),
                    {
                        "observation_id": rock + "_" + prep,
                        "lithology": rock,
                        "preparation": prep,
                    },
                )


_OXIDES = ["sio2", "tio2", "al2o3", "cr2o3", "feo", "mno", "mgo", "cao", "na2o", "k2o"]


def _meteorite(paths):
    profiles = pd.read_excel(paths[2], header=None)
    for col in range(1, 7):
        _check(profiles.iloc[0, col] == col, "V-NIR code")
        yield (
            "profile",
            profiles.iloc[1:, 0],
            profiles.iloc[1:, col],
            {"observation_id": f"profile_{col}", "phase": "rock"},
        )
    import xlrd

    sheet = xlrd.open_workbook(str(paths[1])).sheet_by_index(0)
    _check(
        [s.strip().lower() for s in sheet.row_values(2)[1:11]] == _OXIDES,
        "Unrecognised oxides",
    )
    epma = {
        int(sheet.cell_value(i, 0)): sheet.row_values(i)
        for i in range(3, sheet.nrows - 1)
    }
    _check(len(epma) == sheet.nrows - 4 == 32, "EPMA keys")
    for pos, phase in ((4, "spinel"), (0, "olivine"), (9, "pyroxene")):
        data = pd.read_excel(paths[pos], header=None)
        for j in range(0, data.shape[1], 2):
            number = int(re.fullmatch(r"Point (\d+)", data.iloc[0, j])[1])
            _check(
                tuple(data.iloc[1, j : j + 2]) == ("Raman Shift", "Intensity"),
                "Raman header",
            )
            part = data.iloc[2:, j : j + 2].dropna(how="all").to_numpy(float)
            a, x = part.T
            meta = {"observation_id": f"{phase}_{number}", "phase": phase}
            if phase == "olivine":
                row = epma[number]
                for peak in row[-2:]:
                    window = np.abs(a - peak) <= 7
                    _check(
                        abs(a[window][x[window].argmax()] - peak) <= 3,
                        "Peak differs from EPMA linkage table",
                    )
                bd = []
                for oxide, v in zip(_OXIDES, row[1:11], strict=True):
                    if str(v).strip() == "b. d.":
                        bd.append(oxide)
                        v = np.nan
                    meta[oxide] = float(v)
                meta["below_detection"] = " ".join(bd) or "none"
            yield phase, a, x, meta


_READERS = {
    "caco_nigella_atr": (_cells, 18),
    "chitin_laccase_ftir": (_membranes, 2),
    "heritage_stones_ftir": (_heritage, 192),
    "ferrierite_operando": (_batch, 386),
    "eeocm_pellets": (_pellets, 4),
    "excipient_raman": (_excipients, 225),
    "beijing_leaf_optics": (_beijing, 1706),
    "igneous_rock_reff": (_igneous, 56),
    "lunar_nwa12279": (_meteorite, 99),
}


def _ftir_figures(paths):
    rows = {}
    for p in paths:
        fig = re.search(r"Figure(\d+)_", p.name)[1]
        for k, t in pd.read_excel(p, header=None, sheet_name=None).items():
            _check(tuple(t.iloc[1]) == ("cm-1", "%T"), "Unrecognised FTIR export")
            x = t.iloc[2:].to_numpy(dtype=float)
            label = t.iloc[0, 1].split(" By ")[0]
            key = x.tobytes()
            if key not in rows:
                rows[key] = x, k, [], []
            _check(rows[key][1] == k, "Ambiguous FTIR sheet identity")
            rows[key][2].append(fig)
            rows[key][3].append(label)
    for x, k, figs, labels in rows.values():
        yield (
            "ftir",
            x[:, 0],
            x[:, 1],
            {
                "observation_id": "ftpo_" + k,
                "figures": " ".join(figs),
                "header_labels": " / ".join(dict.fromkeys(labels)),
            },
        )


_READERS["ftpo_lorber_ftir"] = (_ftir_figures, 52)


def read(paths: list[Path], layout: str) -> list:
    """Read the fixed release and preserve acquisition keys and declared views."""
    reader, n = _READERS[layout]
    blocks = _packs(reader(paths))
    _check(sum(len(x) for _, x, _, _ in blocks) == n, "Incomplete collection")
    return cast(list, blocks)
