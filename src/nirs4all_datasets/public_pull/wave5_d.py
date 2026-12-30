"""Native spectra of materials, including repeated acquisitions and reference libraries."""

from __future__ import annotations

import io
import re
import tarfile
from pathlib import Path
from zipfile import ZipFile

import numpy as np
import pandas as pd


def _need(ok, message):
    if not ok:
        raise ValueError(message)


def _block(name, x, axis, metadata):
    x, a = np.asarray(x, float), np.asarray(axis, float)
    m = pd.DataFrame(metadata).reset_index(drop=True)
    _need(x.shape == (len(m), len(a)) and len(m) and len(a) > 1, "Invalid dimensions")
    _need(np.isfinite(x).all() and np.isfinite(a).all(), "Incomplete spectra")
    _need((np.diff(a) > 0).all() or (np.diff(a) < 0).all(), "Ambiguous spectral order")
    _need(
        m.observation_id.is_unique
        and m[["observation_id", "sample_id"]].notna().all().all(),
        "Invalid identifiers",
    )
    return name, x, a, m


def _members(z, limit=400_000_000):
    entries = z.infolist()
    _need(
        len(entries) <= 10000 and sum(e.file_size for e in entries) <= limit,
        "Unexpected archive size",
    )
    names = [e.filename for e in entries if not e.is_dir()]
    _need(len(names) == len(set(names)), "Duplicate archive member")
    for n in names:
        _need(not re.search(r"(^/|\\|:|(^|/)\.\.(/|$))", n), "Unsafe member")
    return sorted(names)


def _wood(path, properties):
    t = pd.read_excel(path, sheet_name="Spectral dataset", engine="openpyxl")
    m = t.iloc[:, :5].copy()
    _need(
        list(m)
        == ["Sequence", "Species", "Surface", "Spectra acquisition route", "Log"],
        "Unknown wood layout",
    )
    m.columns = ["sequence", "species", "surface", "route", "log"]
    m["species"] = m.species.str.strip()
    m["observation_id"] = "wood_" + m.sequence.astype(str)
    m["sample_id"] = m.species + "_" + m.log.astype(str)
    if properties:
        p = pd.read_excel(
            path, sheet_name="Phisical properties of wood", engine="openpyxl"
        )
        _need(
            list(p)
            == [
                "Species",
                "Log",
                "Moisture content (%, wet basis)",
                "Basic density (g cm-3)",
            ],
            "Unknown reference fields",
        )
        p.columns = ["reference_species", "log", "moisture_wet", "basic_density"]
        taxa = m.species.unique()

        def expand(key):
            hits = [
                s for s in taxa if s == key or s[0] + ". " + s.split(" ", 1)[1] == key
            ]
            _need(len(hits) <= 1, "Ambiguous taxon")
            return hits[0] if hits else None

        p["species"] = p.reference_species.str.strip().map(expand)
        m = m.merge(
            p, on=["species", "log"], how="left", validate="many_to_one", sort=False
        )
    return [_block("sphere", t.iloc[:, 5:], t.columns[5:], m)]


def _biochar(path):
    t = pd.read_excel(path, sheet_name="Datasets Raw", engine="openpyxl")
    m = t.iloc[:, :7].copy()
    _need(
        [" ".join(s.split()) for s in m]
        == [
            "No",
            "pH",
            "Electrical conductivity (mS/cm)",
            "Volatile Matter (%)",
            "Ash (%)",
            "Fixed Carbon (%)",
            "Biochars Feedstock",
        ],
        "Unknown biochar references",
    )
    m.columns = [
        "number",
        "ph",
        "conductivity",
        "volatile_reported",
        "ash_reported",
        "fixed_carbon_reported",
        "feedstock",
    ]
    m["observation_id"] = "char_" + m.number.astype(str)
    m["sample_id"] = m.feedstock
    return [_block("biochar", t.iloc[:, 7:], t.columns[7:], m)]


def _envi(p):
    with p.open(encoding="ascii") as f:
        _need(next(f).startswith("ENVI ASCII Plot File"), "Unknown ASCII format")
        labels = []
        for line in f:
            if not line.startswith("Column "):
                break
            prefix, label = line.strip().split(": ")
            _need(prefix == f"Column {len(labels) + 1}", "Inconsistent ENVI columns")
            labels.append(label)
        _need(
            labels[0] == "X Axis" and len(set(labels)) == len(labels),
            "Ambiguous columns",
        )
        data = (
            np.loadtxt(p, skiprows=1 + len(labels))
            if line.strip()
            else pd.read_csv(
                f, sep="\t", header=None, float_precision="round_trip"
            ).to_numpy(float)
        )
    _need(data.shape[1] == len(labels), "Misaligned labels")
    return labels[1:], data[:, 0], data[:, 1:].T


def _powders(paths):
    blocks = []
    for p in paths[:6]:
        labels, a, x = _envi(p)
        m = pd.Series(labels).str.extract(
            r"^([A-Za-z]+)(\d+\.\d+)([abcd])([1-5])~~(\d+)$"
        )
        _need(m.notna().all().all(), "Unknown powder ID")
        m.columns = ["mineral", "moisture", "series", "repeat", "export_number"]
        m["moisture"] = m.moisture.astype(float)
        m["sample_id"] = m.mineral
        m["observation_id"] = labels
        _need(
            m.mineral.nunique() == 1
            and not m.duplicated(["moisture", "series", "repeat"]).any(),
            "Duplicate condition",
        )
        blocks.append(_block(m.mineral.iat[0].lower(), x, a, m))
    return blocks


def _zenith(paths):
    for i, j in [(0, 5), (2, 3), (4, 6)]:
        _need(
            paths[i].read_bytes() == paths[j].read_bytes(), "Divergent library copies"
        )
    labels, a, x = _envi(paths[2])
    m = pd.Series(labels).str.extract(r"^([a-z]+)_(\d+)_([1-5])$")
    m.columns = ["mineral", "zenith", "repeat"]
    m["sample_id"] = m.mineral
    m["observation_id"] = labels
    m["zenith"] = m.zenith.astype(int)
    # Kaolinite is empty from 450 nm onward. Retain all measured points.
    k = m.mineral.eq("kao").to_numpy()
    _need(np.array_equal(np.isnan(x), k[:, None] & (a >= 450)), "Changed support")
    return [
        _block("pure", x[~k], a, m[~k]),
        _block("kao", x[k][:, a < 450], a[a < 450], m[k]),
    ]


def _grains(paths):
    t = pd.read_csv(paths[1], float_precision="round_trip")
    p = pd.read_csv(paths[0]).set_index("pkey", verify_integrity=True)
    keys = t.columns[1:]
    _need(set(keys) == set(p.index) and keys.is_unique, "Unmatched fractions")
    m = p.loc[keys].copy()
    m.columns = ["mineral", "size_fraction"]
    m["observation_id"] = keys
    m["sample_id"] = m.mineral
    # Extra diopside values have no exported shift. Never extrapolate it.
    keep = t.pkey.notna()
    return [_block("grains", t.loc[keep, keys].to_numpy().T, t.pkey[keep], m)]


def _glass(paths):
    refs = pd.read_csv(paths[0], float_precision="round_trip").set_index(
        "Name", verify_integrity=True
    )
    groups = {}
    seen = set()
    with tarfile.open(paths[1], "r:gz") as z:
        for member in z:
            if member.isdir() and member.name == "spectra":
                continue
            _need(
                member.isfile()
                and re.fullmatch(r"spectra/\w+\.txt", member.name)
                and member.size < 1_000_000,
                "Unexpected glass member",
            )
            key = Path(member.name).name
            _need(key in refs.index and key not in seen, "Unknown glass or duplicate")
            seen.add(key)
            a, y = np.loadtxt(z.extractfile(member)).T
            row = refs.loc[key]
            product, water = row["Glass Product"], float(row["Water, wt%"])
            item = {
                "observation_id": key,
                "sample_id": f"{product}_{water}",
                "product": product,
                "water": water,
            }
            groups.setdefault(a.tobytes(), []).append((y, item))
    _need(seen == set(refs.index), "Missing glass")
    return [
        _block(
            f"glass_{j:02}",
            [y for y, _ in rows],
            np.frombuffer(k, float),
            [m for _, m in rows],
        )
        for j, (k, rows) in enumerate(groups.items(), 1)
    ]


def _lignin(path):
    with ZipFile(path) as z:
        names = [n for n in _members(z) if re.fullmatch(r"FTIR/Char\d+\.CSV", n)]
        curves = [np.loadtxt(io.BytesIO(z.read(n)), delimiter=",") for n in names]
    a = curves[0][:, 0]
    _need(all(np.array_equal(c[:, 0], a) for c in curves), "FTIR grid mismatch")
    m = [
        {
            "observation_id": n,
            "sample_id": Path(n).stem,
            "temperature": int(Path(n).stem[4:]),
        }
        for n in names
    ]
    return [_block("ftir", [c[:, 1] for c in curves], a, m)]


def _mixture(key, view, label):
    # A separate unnumbered control has no equivalent mean in the library.
    if key == "V_control":
        substrate, polymer, level = "V", None, np.nan
    else:
        substrate, polymer, code = key.split("_")
        level = float(code.replace("X", "."))
    return {
        "observation_id": view + "_" + label,
        "sample_id": key,
        "substrate": substrate or None,
        "polymer": polymer or None,
        "mass_fraction": level,
        "representation": view,
    }


def _holt(paths):
    import nirs4all_formats as fmt

    rows = []
    with ZipFile(paths[0]) as z:
        names = _members(z)
        x = None
        for j, n in enumerate(names):
            _need(n.endswith(".asd"), "Unexpected ASD file")
            (rec,) = fmt.open_bytes(n, z.read(n))
            s = rec["signals"]["reflectance"]
            coords = np.asarray(s["axis"]["values"], float)
            if x is None:
                axis = coords
                x = np.empty((len(names), len(axis)))
            _need(
                s["axis"]["unit"] == "nm" and np.array_equal(axis, coords),
                "Changed ASD grid",
            )
            # Preserve the exported primary channel, without an implicit white division.
            x[j] = np.asarray(s["values"]).reshape(-1)
            key, repeat = Path(n).stem.rsplit("_", 1)
            meta = rec["metadata"]["asd"]
            rows.append(
                dict(
                    _mixture(key, "asd", n),
                    repeat=repeat,
                    local_time=meta["acquisition_time"]["local"],
                    instrument_number=meta["instrument_number"],
                    integration_ms=meta["integration_time_ms"],
                    scans=meta["sample_count"],
                    white_scans=meta["reference_count"],
                    dark_scans=meta["dark_current_count"],
                )
            )
    blocks = [_block("asd", x, axis, rows)]
    combinations = {r["sample_id"] for r in rows} - {"V_control"}
    for view, p in zip(
        ("absorption", "derivative1", "derivative2", "reflectance"),
        paths[1:5],
        strict=True,
    ):
        t = pd.read_csv(p, float_precision="round_trip")
        keys = t.columns[1:]
        _need(
            set(keys) == combinations and t.columns[0] == "wavelength",
            "Unknown mixture combination",
        )
        blocks.append(
            _block(
                view,
                t.iloc[:, 1:].to_numpy().T,
                t.wavelength,
                [_mixture(k, view, k) for k in keys],
            )
        )
    header = paths[5].read_text()

    def field(name):
        return [
            v.strip()
            for v in re.search(name + r"\s*=\s*\{([^}]+)\}", header)[1].split(",")
        ]

    envi = np.fromfile(paths[6], "<f4").reshape(len(keys), -1)
    _need(
        field("spectra names") == list(keys)
        and np.array_equal(np.array(field("wavelength"), float), blocks[-1][2])
        and np.array_equal(envi, blocks[-1][1].astype("<f4")),
        "ENVI library mismatch",
    )
    return blocks


def _trace(paths):
    import openpyxl

    blocks = []
    for p, view in zip(
        paths[:4], ("macro", "validation2", "validation3", "validation1"), strict=True
    ):
        w = openpyxl.load_workbook(p, read_only=True, data_only=True)
        try:
            rows = w["insert your data here"].iter_rows(
                min_row=3, min_col=6, max_col=405, values_only=True
            )
            labels = next(rows)[1::2]
            fields = next(rows)
            table = np.asarray(list(rows), float)
        finally:
            w.close()
        groups = {}
        for j, key in enumerate(labels):
            a, x = table[:, 2 * j : 2 * j + 2].T
            if key is None:
                _need(
                    (np.isnan(a).all() and np.isnan(x).all())
                    or (
                        view == "validation3"
                        and j in {68, 83}
                        and np.array_equal(a[np.isfinite(a)], np.arange(599, 499, -1))
                        and np.isfinite(x).sum() == 100
                    ),
                    "Unlabelled signal",
                )
                continue
            _need(
                fields[2 * j : 2 * j + 2] == ("ṽ /cm-1", "T")
                and np.array_equal(np.isnan(a), np.isnan(x)),
                "Unpaired IR channels",
            )
            indices = np.flatnonzero(np.isfinite(a))
            _need(
                len(indices) > 0 and np.array_equal(indices, np.arange(len(indices))),
                "Interrupted IR signal",
            )
            a, x = a[indices], x[indices]
            key = key.strip()
            lab = re.match(r"^\(([A-Z])\) ", key)
            item = re.sub(r"^\([A-Z]\) ", "", key).replace("non PET", "non-PET")
            label = (
                "non-PET"
                if item.startswith("non-PET ")
                else "PET"
                if item.startswith("PET ")
                else None
            )
            # Group potential reuse across files, without asserting a physical pairing.
            group = (
                " ".join(item.removeprefix("non-PET ").split())
                if item.startswith(("non-PET HO", "non-PET CA"))
                else " ".join(item.split())
            )
            meta = {
                "observation_id": f"{view}_{j + 1}",
                "sample_id": group,
                "input_label": key,
                "laboratory_code": lab[1] if lab else None,
                "pet_class": label,
                "series": view,
                "pair_number": j + 1,
            }
            groups.setdefault(a.tobytes(), []).append((x, meta))
        for raw, items in groups.items():
            a = np.frombuffer(raw, float)
            blocks.append(
                _block(
                    f"{view}_{len(a)}", [x for x, _ in items], a, [m for _, m in items]
                )
            )
    return blocks


def _raman_item(j, n):
    stem = Path(n).stem
    series = ("f2", "f3", "f4", "f5", "s1", "s2", "s3")[j]
    mode = Path(n).parent.name or series
    level = speed = np.nan
    polymer = None
    if j == 0:
        polymer = re.search(r"\b(PET|PE|PP)\b", stem)[1]
        sample = "pure_" + polymer
    elif j == 1:
        polymer = "PE"
        sample = "hdpe_oil" if "black" in stem else "hdpe_white"
    elif j == 2:
        polymer = "PE"
        sample = "mdpe_powder"
        level = int(re.search(r"[+-]\d+", stem)[0])
    elif j == 3:
        sample = "shampoo"
        speed = float(stem.split()[0])
    else:
        # Keep collection groups conservative, especially for moving vs static copies.
        sample = series
        if j == 4 and re.search(r"hdpe (engine )?oil bottle", stem, re.IGNORECASE):
            sample = "hdpe_oil"
    return {
        "observation_id": series + "_" + n,
        "sample_id": sample,
        "polymer": polymer,
        "mode": mode,
        "laser_nm": 532.0 if n.endswith(".txt") else 248.6,
        "height_code": level,
        "speed_ms": speed,
        "member": n,
    }


def _black(paths):
    blocks = []
    for j, (p, series) in enumerate(
        zip(paths, ("f2", "f3", "f4", "f5", "s1", "s2", "s3"), strict=True)
    ):
        groups = {}
        with ZipFile(p) as z:
            for n in _members(z, 10_000_000):
                if not n.endswith((".asc", ".txt")):
                    continue
                a, y = np.loadtxt(io.BytesIO(z.read(n))).T
                groups.setdefault(a.tobytes(), []).append((y, _raman_item(j, n)))
        for raw, items in groups.items():
            a = np.frombuffer(raw, float)
            blocks.append(
                _block(
                    f"{series}_{len(a)}",
                    [y for y, _ in items],
                    a,
                    [m for _, m in items],
                )
            )
    return blocks


def read(paths, layout):
    paths = list(map(Path, paths))
    readers = {
        "plastic_mixtures": lambda: _holt(paths),
        "plastic_trace": lambda: _trace(paths),
        "black_raman": lambda: _black(paths),
        "wood_density": lambda: _wood(paths[0], True),
        "wood_species": lambda: _wood(paths[0], False),
        "biochar_residues": lambda: _biochar(paths[1]),
        "mineral_water": lambda: _powders(paths),
        "mineral_zenith": lambda: _zenith(paths),
        "silicate_grains": lambda: _grains(paths),
        "hydrous_glass": lambda: _glass(paths),
        "lignin_char": lambda: _lignin(paths[0]),
    }
    _need(layout in readers, "Unsupported materials layout")
    return readers[layout]()
