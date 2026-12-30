"""Public readers for experimental materials and reference spectra."""

import re

import numpy as np
import pandas as pd


def _block(name, x, axis, m):
    m = pd.DataFrame(m).reset_index(drop=True)
    if "sample_id" not in m:
        m["sample_id"] = m["observation_id"]
    axis = np.asarray(axis, float)
    x = np.asarray(x, float)
    if (
        m.observation_id.duplicated().any()
        or m.isna().any().any()
        or x.shape != (len(m), len(axis))
        or not np.isfinite(x).all()
        or not np.isfinite(axis).all()
        or len(axis) < 2
        or not (np.all(np.diff(axis) > 0) or np.all(np.diff(axis) < 0))
    ):
        raise ValueError(f"Invalid spectral table {name}")
    return name, x, axis, m


def _charcoal(p):
    with p.open(encoding="utf-8-sig") as f:
        labels = f.readline().rstrip().split("\t")
        if labels[:4] != ["Event", "Sample label", "Temperature [deg C]", "Species"]:
            raise ValueError("Unexpected charcoal columns")
        a = np.array([int(re.fullmatch(r"(\d+) \[1/cm\]", s)[1]) for s in labels[4:]])
        table = pd.read_csv(f, sep="\t", header=None, float_precision="round_trip")
    m = table.iloc[:, :4].copy()
    m.columns = ["event", "observation_id", "temperature_c", "taxon"]
    m["sample_id"] = m.taxon + "|" + m.temperature_c.astype(str)
    if (np.diff(a) < 0).any() or not m.temperature_c.isin(range(200, 701, 100)).all():
        raise ValueError("Invalid charcoal axis or treatment")
    repeated = np.r_[False, np.diff(a) == 0]
    x = table.iloc[:, 4:].to_numpy(dtype=float)
    return [
        _block(k, x[:, mask], a[mask], m)
        for k, mask in [("first", ~repeated), ("second", repeated)]
    ]


def _ilmenite(paths):
    ref = pd.read_csv(paths[0], dtype={"pkey": str}).set_index(
        "pkey", verify_integrity=True
    )
    sp = pd.read_csv(paths[1], index_col="pkey", float_precision="round_trip")
    if (
        set(ref.index) != set(sp.columns)
        or not (ref["%ilmenite"] + ref["%geikielite"] == 100).all()
    ):
        raise ValueError("Unmatched or inconsistent vial compositions")
    m = ref.loc[sp.columns].copy()
    m.columns = ["vial", "ilmenite_pct", "geikielite_pct"]
    m["observation_id"] = m.index
    return [_block("raman", sp.T, sp.index, m)]


def _binder(paths):
    def csv(j):
        return pd.read_csv(paths[j], sep=";", decimal=",", float_precision="round_trip")

    keys = ["Lepiszcze", "Sample"]
    spec = csv(2)
    wide = spec.pivot(index=keys, columns="wavenumber", values="absorbance")
    ref = csv(4)
    cross = csv(0)[keys + list(ref.columns[1:-2])]
    if not ref.Lepiszcze.is_unique or len(wide) != len(cross):
        raise ValueError("Ambiguous binder key")
    m = (
        wide.index.to_frame(index=False)
        .merge(cross, on=keys, how="left", validate="1:1")
        .merge(ref, on=list(ref.columns[:-2]), how="left", validate="m:1")
    )
    m["observation_id"] = m.Lepiszcze.astype(str) + "|" + m.Sample.astype(str)
    m["sample_id"] = m.Lepiszcze.astype(str)
    return [_block("ftir", wide, wide.columns, m)]


def _lignin(p):
    obs, bm = pd.read_excel(
        p, sheet_name=["PLA_OBS", "PLA_OBSBM8"], header=None
    ).values()
    t = obs.iloc[3:].replace("--", np.nan).dropna(how="all").to_numpy(float)
    z = bm.iloc[3:].to_numpy(float)
    if not (z[:, ::2] == t[:, 0:1]).all() or not np.array_equal(t[:, 1], z[:, 1]):
        raise ValueError("Inconsistent axes or PLA control")
    labels = list(obs.iloc[2, 1:]) + list(bm.iloc[2, 3::2])
    amounts = [0.0] + [float(re.search(r"([\d.]+)%", s)[1]) for s in labels[1:]]
    return [
        _block(
            "ftir",
            np.column_stack((t[:, 1:], z[:, 3::2])).T,
            t[:, 0],
            {
                "observation_id": labels,
                "fraction_pct": amounts,
                "series": ["PLA"] + ["OBS"] * 3 + ["OBSBM8"] * 3,
            },
        )
    ]


def read(paths, layout):
    """Read the selected layout without interpolation or signal corrections."""
    if layout == "charcoal_furnace":
        return _charcoal(paths[1])
    if layout == "ilmenite_vials":
        return _ilmenite(paths)
    if layout == "rap_binders":
        return _binder(paths)
    if layout == "pla_lignin":
        return _lignin(paths[0])
    if layout == "chitosan_peg":
        t = pd.read_excel(paths[0], sheet_name="Biocomposites")
        blocks = []
        for k, j, n in [("ch", 0, 1), ("cha", 3, 1), ("b1_7", 6, 7), ("b8_13", 15, 6)]:
            v = t.iloc[:, j : j + n + 1].dropna(how="all")
            blocks.append(
                _block(
                    k,
                    v.iloc[:, 1:].T,
                    v.iloc[:, 0],
                    {"observation_id": list(v.columns[1:])},
                )
            )
        return blocks
    if layout == "bosentan_mill":
        with paths[0].open() as f:
            next(f)
            if next(f).strip() != "cm-1":
                raise ValueError("Missing wavenumber unit")
            labels = next(f).split()
            t = np.loadtxt(f)
        return [
            _block(
                "atr",
                t[:, 1:].T,
                t[:, 0],
                {
                    "observation_id": [f"column_{j}" for j in range(2, 6)],
                    "label_hint": labels,
                },
            )
        ]
    if layout == "carp_collagen":
        t = pd.read_excel(paths[0], sheet_name="Worksheet", header=None)
        if t.iloc[18, 0] != "XYDATA":
            raise ValueError("Missing spectrum")
        v = t.iloc[19 : 19 + int(t.iloc[14, 1])].copy()
        bad = v.iloc[:, 0].astype(str).str.fullmatch(r"\d{2}\.\d{3}\.\d{3}")
        if bad.sum() != 4 or not v.loc[bad, 1].eq(10).all():
            raise ValueError("Unexpected malformed records")
        v = v.loc[~bad].to_numpy(float)
        return [_block("atr", v[:, 1:2].T, v[:, 0], {"observation_id": ["Worksheet"]})]
    if layout == "lightning_raman":
        return _lightning(paths[0])
    if layout == "atr_pairs":
        return _pairs(paths[0])
    if layout in ("straw_atr", "pill_atr"):
        return _manap(paths, layout)
    if layout == "weathered_wpc":
        return _weather(paths[0])
    if layout == "helicity_raman":
        ts = pd.read_excel(paths[0], sheet_name=["Fig2c", "Fig2e"], header=None)
        return [
            _block(
                k.lower(),
                v.iloc[3:, 1:].T,
                v.iloc[3:, 0],
                {
                    "observation_id": [k + "|" + s for s in v.iloc[2, 1:]],
                    "polarization": v.iloc[2, 1:].tolist(),
                    "sample_id": [k, k],
                },
            )
            for k, v in ts.items()
        ]

    if layout == "coffee_husk":
        out = []
        for j, k in [(2, "husk"), (4, "lignin")]:
            t = pd.read_excel(_rar(paths[j]), sheet_name="Sheet1")
            out.append(
                _block(
                    k,
                    t[["Transmittance (%)"]].T,
                    t["Wavenumber (cm-1)"],
                    {"observation_id": [k]},
                )
            )
        return out
    if layout == "textile_ma":
        t = pd.read_excel(paths[2], sheet_name="Sheet1", header=None, nrows=7003)
        out = []
        for j in range(0, 10, 2):
            v = t.iloc[2:, j : j + 2].dropna(subset=[j])
            out.append(
                _block(
                    "pair_" + str(j // 2 + 1),
                    v.iloc[:, 1:].T,
                    v.iloc[:, 0],
                    {"observation_id": [t.iloc[0, j]]},
                )
            )
        return out
    if layout == "afm_polymers":
        out = []
        for name, j, k in [
            ("hifax", 0, 7),
            ("exxon", 3, 6),
            ("hh", 4, 1),
            ("mt", 5, 2),
        ]:
            a, x = np.loadtxt(paths[k]).T
            out.append(
                _block(
                    "atr_" + name,
                    x[None, :],
                    a,
                    {"observation_id": ["atr_" + name], "sample_id": [name]},
                )
            )
            out.append(_afm(paths[j], name))
        return out

    raise ValueError(layout)


def _lightning(path):
    groups = {}
    for sheet, t in pd.read_excel(path, sheet_name=None, header=None).items():
        if t.empty:
            continue
        row = next(i for i in range(12) if "v" in t.iloc[i].tolist())
        for j, s in enumerate(t.iloc[row]):
            if s != "v":
                continue
            if str(t.iloc[row, j + 1]).strip() != "Iobs":
                raise ValueError("Missing raw Raman intensity")
            key = t.iloc[row - 1, j].strip()
            mineral, current, particle, point = re.fullmatch(
                r"([A-Za-z]+)(25|40) R(\d+)(?:\.(\d+))?", key
            ).groups()
            m = {
                "observation_id": key,
                "sample_id": key.split(".")[0],
                "mineral": sheet.split()[0],
                "current_ka": int(current),
                "particle": particle,
                "spot": point or "unspecified",
                "mineral_code": mineral,
            }
            a, x = t.iloc[row + 1 :, j : j + 2].dropna(how="all").to_numpy(float).T
            groups.setdefault(tuple(a), []).append((x, m))
    return [
        _block(f"grid_{j}", [x for x, m in rows], a, [m for x, m in rows])
        for j, (a, rows) in enumerate(groups.items(), 1)
    ]


def _pairs(path):
    ab, tr, keys, groups = [], [], [], []
    axis = None
    for sheet, t in pd.read_excel(path, header=None, sheet_name=None).items():
        t = t.dropna(how="all").dropna(axis=1, how="all")
        vals = t.iloc[3:]
        vals = vals.loc[
            pd.to_numeric(vals.iloc[:, 0], errors="coerce").notna()
        ].to_numpy(float)
        for j in range(0, t.shape[1], 3):
            if t.iloc[2, j : j + 3].nunique() != 1 or t.iloc[0, j : j + 3].tolist() != [
                "Número de Onda",
                "Absorbância",
                "Transmitância",
            ]:
                raise ValueError("Misaligned infrared triplet")
            if axis is None:
                axis = vals[:, j]
            if not np.array_equal(axis, vals[:, j]):
                raise ValueError("Distinct axes")
            keys.append(t.iloc[2, j])
            groups.append(sheet)
            ab.append(vals[:, j + 1])
            tr.append(vals[:, j + 2])
    m = {"observation_id": keys, "sample_id": groups}
    return [_block("absorbance", ab, axis, m), _block("transmission", tr, axis, m)]


def _manap(paths, layout):
    import nirs4all_formats as fmt

    records = (
        [(0, "straw", "straw")]
        if layout == "straw_atr"
        else [
            (2, "pill_1", "pill"),
            (6, "pill_2", "pill"),
            (0, "pill_3", "pill"),
            (1, "caffeine", "caffeine"),
        ]
    )
    blocks = []
    for j, key, group in records:
        (rec,) = fmt.open_bytes("sample.dx", paths[j].read_bytes())
        s = rec["signals"]["signal"]
        x = np.asarray(s["values"]).reshape(1, -1)
        blocks.append(
            _block(
                key,
                x,
                s["axis"]["values"],
                {"observation_id": [key], "sample_id": [group]},
            )
        )
    return blocks


def _weather(p):
    groups = {}
    seen = set()
    for sheet, t in pd.read_excel(p, sheet_name=None, header=None).items():
        material, n, _ = sheet.split()
        a = t.iloc[2:, 0].to_numpy(float)
        for j, side in enumerate(t.iloc[1, 1:], 1):
            x = t.iloc[2:, j].to_numpy(float)
            token = (material, side, x.tobytes())
            if side == "Initial" and token in seen:
                continue
            seen.add(token)
            m = {
                "observation_id": sheet + "|" + side,
                "sample_id": material,
                "side": side,
                "years": 0 if side == "Initial" else int(n),
            }
            groups.setdefault(tuple(a), []).append((x, m))
    return [
        _block(f"grid_{j}", [x for x, m in rows], a, [m for x, m in rows])
        for j, (a, rows) in enumerate(groups.items(), 1)
    ]


def _afm(p, name):
    import base64
    import gzip
    from xml.etree import ElementTree

    parser = ElementTree.XMLPullParser(events=["end"])
    spectra = []
    rows = []
    total = 0
    axis = None
    with gzip.open(p) as stream:
        while chunk := stream.read(65536):
            total += len(chunk)
            if total > 100000000:
                raise ValueError("AXZ size exceeds reader limit")
            parser.feed(chunk)
            for _, e in parser.read_events():
                if e.tag.endswith("HeightMap"):
                    e.clear()
                if not e.tag.endswith("IRRenderedSpectra"):
                    continue
                (ch,) = e.findall("{*}DataChannels")
                if (
                    ch.get("Name") != "Tap IR Amp (mV)"
                    or float(e.findtext("{*}OffsetWavenumber")) != 0
                ):
                    raise ValueError("Unexpected IR channel")
                n = int(e.findtext("{*}DataPoints"))
                y = np.frombuffer(
                    base64.b64decode(ch.findtext("{*}SampleBase64"), validate=True),
                    dtype="<f4",
                )
                if len(y) != n:
                    raise ValueError("Wrong number of IR samples")
                a = float(ch.findtext("{*}Start")) + np.arange(n) * float(
                    ch.findtext("{*}Resolution")
                )
                if (
                    a[0] != float(e.findtext("{*}StartWavenumber"))
                    or a[-1] != float(e.findtext("{*}EndWavenumber"))
                    or (axis is not None and not np.array_equal(a, axis))
                ):
                    raise ValueError("Inconsistent IR grid")
                axis = a
                rows.append(
                    {
                        "observation_id": name + "|" + e.findtext("{*}Label"),
                        "sample_id": name,
                        "location_x": float(e.findtext("{*}Location/{*}X")),
                        "location_y": float(e.findtext("{*}Location/{*}Y")),
                        "coaverages": int(e.findtext("{*}CoAverages")),
                    }
                )
                spectra.append(y)
                e.clear()
    return _block("afm_" + name, spectra, axis, rows)


def _rar(p):
    import hashlib
    from ctypes import (
        CDLL,
        POINTER,
        byref,
        c_char_p,
        c_int,
        c_int64,
        c_size_t,
        c_ssize_t,
        c_void_p,
        create_string_buffer,
    )
    from io import BytesIO

    if p.stat().st_size > 1000000:
        raise ValueError("Unexpected coffee archive size")
    raw = p.read_bytes()
    if hashlib.sha256(raw).hexdigest() not in (
        "11e0742cb9b8b57d7e911a7eefd76d4ae2746065aed9d35c3bb81237a58d2199",
        "75286e8287f8c9a3cba542f825d408c5cb5c44b7116c2e42790517995a36045b",
    ):
        raise ValueError("Unexpected coffee archive version")
    from ctypes.util import find_library

    try:
        lib = CDLL(find_library("archive") or "libarchive.so.13")
    except OSError as exc:
        raise RuntimeError("Coffee RAR5 files require system libarchive with RAR5 support") from exc

    def fn(name, result, *args):
        operation = getattr(lib, "archive_" + name)
        operation.argtypes = args
        operation.restype = result
        return operation

    archive = fn("read_new", c_void_p)()
    if not archive:
        raise ValueError("Cannot allocate archive reader")
    try:
        if fn("read_support_format_rar5", c_int, c_void_p)(archive) != 0:
            raise ValueError("RAR5 unsupported")
        if (
            fn("read_open_memory", c_int, c_void_p, c_char_p, c_size_t)(
                archive, raw, len(raw)
            )
            != 0
        ):
            raise ValueError("Cannot read archive")
        entry = c_void_p()
        if (
            fn("read_next_header", c_int, c_void_p, POINTER(c_void_p))(
                archive, byref(entry)
            )
            != 0
        ):
            raise ValueError("No entry")
        name = fn("entry_pathname", c_char_p, c_void_p)(entry)
        size = fn("entry_size", c_int64, c_void_p)(entry)
        if not (name and name.endswith(b"/Data.xlsx") and 0 < size < 1000000):
            raise ValueError((name, size))
        data = create_string_buffer(size)
        if (
            fn("read_data", c_ssize_t, c_void_p, c_void_p, c_size_t)(
                archive, data, size
            )
            != size
        ):
            raise ValueError("Truncated workbook")
        return BytesIO(data.raw)
    finally:
        fn("read_free", c_int, c_void_p)(archive)
