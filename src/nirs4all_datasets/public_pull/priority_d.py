"""Measured tabular series. Keep each native signal scale and grid separate."""

import csv
import io
import re
import tarfile
from collections import defaultdict
from pathlib import Path, PurePosixPath
from zipfile import ZipFile

import numpy as np
import pandas as pd

MIR = {
    "kristianopel": 7,
    "cellulose_lacquer": 149,
    "dalecarlia": 18,
    "kiruna": 7,
    "boglosa": 62,
}
RAMAN = {"vasa_salts_1": 20, "vasa_salts_2": 36}
SCALE = {"cm-1,A": "abs", "cm-1,%R": "refl", "cm-1,%T": "trans"}


def _require(ok, why):
    if not ok:
        raise ValueError(why)


def _table(a, x, tag):
    a = np.asarray(a, dtype=float)
    x = np.asarray(x, dtype=float)
    _require(
        a.shape == x.shape
        and len(a) > 1
        and np.isfinite(a).all()
        and (np.all(np.diff(a) > 0) or np.all(np.diff(a) < 0))
        and np.isfinite(x).any()
        and not np.isinf(x).any(),
        "invalid axis or signal " + tag,
    )
    return a, x


def _emit(rows):
    groups = defaultdict(list)
    for tag, a, x, key, fields in rows:
        a, x = _table(a, x, tag)
        groups[tag, a.tobytes()].append((x, dict(observation_id=key, **fields)))
    counts = defaultdict(int)
    out = []
    for (tag, axis), series in groups.items():
        counts[tag] += 1
        name = tag if counts[tag] == 1 else tag + "_" + str(counts[tag])
        m = pd.DataFrame([v for _, v in series])
        _require(m.observation_id.is_unique, "duplicate native keys")
        out.append(
            (
                name,
                np.stack([x for x, _ in series]),
                np.frombuffer(axis, dtype="f8").copy(),
                m,
            )
        )
    return out


def _select(z, ext):
    infos = sorted(
        [
            m
            for m in z.infolist()
            if m.filename.lower().endswith(ext) and "__MACOSX" not in m.filename
        ],
        key=lambda m: m.filename,
    )
    _require(
        0 < len(infos) <= 600 and sum(t.file_size for t in infos) < 1_300_000_000,
        "invalid archive budget",
    )
    for t in infos:
        n = t.filename.replace("\\", "/")
        _require(
            t.file_size <= 25_000_000
            and not t.flag_bits & 1
            and not n.startswith("/")
            and ".." not in PurePosixPath(n).parts,
            "invalid member",
        )
    return [t.filename for t in infos]


def _raw(z, name):
    return z.read(name).decode("utf-8-sig")


def _two(text, start, delimiter=None):
    v = np.loadtxt(io.StringIO(text), delimiter=delimiter, skiprows=start, ndmin=2)
    _require(v.shape[1] == 2, "unexpected column count")
    return v[:, 0], v[:, 1]


def _museum(z, layout):
    if layout in MIR:
        names = _select(z, ".csv")
        _require(len(names) == MIR[layout], "different CSV population")
        for n in names:
            text = _raw(z, n)
            units = text.splitlines()[1].strip()
            _require(units in SCALE, "unlabelled FTIR signal")
            a, x = _two(text, 2, ",")
            yield (
                "ftir_" + SCALE[units] + "_" + str(len(a)),
                a,
                x,
                n,
                {"export_scale": units.split(",")[1]},
            )
    else:
        names = _select(z, ".txt")
        _require(
            len(names) == RAMAN[layout] + (layout == "vasa_salts_1"), "Raman population"
        )
        for n in names:
            if n.endswith("/66080_orange30%.txt"):
                text = _raw(z, n)
                _require(
                    text.splitlines()[96].startswith(
                        "Raman Shift ; Dark ; Reference ; Raw data"
                    ),
                    "alternate Raman header",
                )
                a, x, d = np.loadtxt(
                    io.StringIO(text.replace(",", ".")),
                    skiprows=97,
                    delimiter=";",
                    usecols=(0, 3, 4),
                    unpack=True,
                )
                for tag, v in [("raw_grid", x), ("dark_subtracted_grid", d)]:
                    yield tag, a, v, n, {"sample_id": "object_66080"}
                continue
            text = _raw(z, n)
            h = text.splitlines()
            _require(
                len(h) == 2137
                and h[3] == "model;BTC665N-785S-SYS"
                and h[88].split(";")[3:8]
                == [
                    "Raman Shift",
                    "Dark",
                    "Reference",
                    "Raw data #1",
                    "Dark Subtracted #1",
                ],
                "different Raman format",
            )
            a, x, d = np.loadtxt(
                io.StringIO(text.replace(",", ".")),
                skiprows=89,
                delimiter=";",
                usecols=(3, 6, 7),
                unpack=True,
            )
            match = re.search(r"[0-9]{5}", Path(n).stem)
            _require(match is not None, "specimen code")
            for tag, v in [("raw", x), ("dark_subtracted", d)]:
                yield tag, a, v, n, {"sample_id": "object_" + match.group()}


def _plants(z):
    names = _select(z, ".csv")
    _require(len(names) == 538, "vegetation scope")
    for n in names:
        text = _raw(z, n)
        key = Path(n).stem
        _require(
            text.splitlines()[0].strip() == key
            and text.splitlines()[1].strip() == "Wavelength [nm] Reflectance",
            "wrong leaf key/header",
        )
        a, x = _two(text, 2)
        _require(np.array_equal(a, np.arange(350, 2501)), "reflectance grid")
        yield (
            "reflectance",
            a,
            x,
            key,
            {"sample_id": re.sub("_[FB]$", "", key), "taxon_code": key.split("_")[0]},
        )


def _chips(z):
    names = _select(z, ".csv")
    log = pd.read_csv(
        io.BytesIO(z.read("HSI/Sample description.csv")), encoding="latin1", dtype=str
    ).set_index("Sample Name", verify_integrity=True)
    _require(len(log) == 18, "material count")
    seen = set()
    for n in names:
        if n == "HSI/Sample description.csv" or " background_" in n:
            continue
        key, band = Path(n).stem.rsplit("_", 1)
        _require(key in log.index, "unknown specimen " + key)
        _require((key, band) not in seen, "duplicate range")
        seen.add((key, band))
        text = _raw(z, n)
        _require(
            text.splitlines()[0] == "Wavelength,Mean Reflectance",
            "not a reflectance export",
        )
        a, x = _two(text, 1, ",")
        yield (
            {"VNIR+SWIR": "vnir_swir", "MWIR": "mwir", "LWIR": "lwir"}[band],
            a,
            x,
            key,
            {"sample_id": key, "material": log.at[key, "Material/Semiconductor"]},
        )
    _require(
        {k for k, _ in seen} == set(log.index) and len(seen) == 49,
        "unresolved materials",
    )


def _mineral(z):
    for n in _select(z, ".txt"):
        if "ancillary" in n:
            continue
        text = _raw(z, n)
        h = text.splitlines()
        _require(
            h[0].startswith("Name: ")
            and h[4].startswith("Particle Size: ")
            and h[5].startswith("Sample No.: ")
            and "micrometers" in h[14]
            and "percent" in h[15],
            "mineral schema",
        )
        a, x = _two(text, 21)
        key = Path(n).stem
        _require(
            len(a) == 7840 and key.split("-")[0] == h[5].split(": ")[1].strip(),
            "mineral ID",
        )
        yield (
            "published",
            a * 1000,
            x,
            key,
            {
                "sample_id": "nhm_" + key.split("-")[0],
                "mineral": h[0][6:].lower().strip(),
                "size_code": h[4].split(": ")[1].strip(),
            },
        )


def _ice(z):
    names = _select(z, ".csv")
    _require(len(names) == 23, "ice series")
    for n in names:
        d = pd.read_csv(io.BytesIO(z.read(n)), float_precision="round_trip")
        _require(d.columns[0] == "Wavenumber", "no native wavenumber")
        for j, label in enumerate(d.columns[1:], 1):
            if d.iloc[:, j].isna().all():
                _require(
                    n in {"Experiment_8_IR_data.csv", "Experiment_13_IR_data.csv"}
                    and label == "300K",
                    "unknown empty acquisition",
                )
                continue
            t = re.fullmatch(r"(\d+)\s*K", label.strip())
            dur = re.fullmatch(r"(\d+(?:\.\d+)?)\s*min", label.strip())
            yield (
                "series_" + str(len(d)),
                d.iloc[:, 0],
                d.iloc[:, j],
                f"{n}:{j}",
                {
                    "sample_id": Path(n).stem,
                    "condition_label": label,
                    "temperature_k": float(t[1]) if t else np.nan,
                    "exposure_min": float(dur[1]) if dur else np.nan,
                },
            )


def _methanol(z):
    names = _select(z, ".dat")
    _require(len(names) == 102, "ice series")
    for n in names:
        v = pd.read_csv(
            io.BytesIO(z.read(n)),
            sep="\t",
            skiprows=3,
            header=None,
            usecols=[6, 7],
            float_precision="round_trip",
        )
        with z.open(n) as stream:
            _require(
                stream.readline().split(b"\t")[7] == b"Transmittance Spectrum"
                and stream.readline().split(b"\t")[6] == b"Wavenumber cm-1"
                and stream.readline().split(b"\t")[7] == b"Ratio Data",
                "ratio column",
            )
        v = v.dropna(how="all")
        _require(
            v.iloc[-1].isna().iloc[0]
            and v.iloc[-1, 1] == 0
            and v.iloc[:-1, 0].notna().all(),
            "unexpected ratio padding",
        )
        v = v.iloc[:-1]
        t = re.search("_(10|120)K/", n)
        _require(t is not None, "temperature missing")
        yield (
            "ratio",
            v.iloc[:, 0],
            v.iloc[:, 1],
            n,
            {
                "sample_id": Path(n).stem.split("_")[0],
                "temperature_k": int(t[1]) if f"_{t[1]}K" in Path(n).stem else np.nan,
                "series": n.split("/")[0].rsplit("_", 1)[0],
            },
        )


def _other(z, layout):
    for n in _select(z, ".txt" if layout == "graphene_bias" else ".csv"):
        text = _raw(z, n)
        if layout == "graphene_bias":
            v = re.search(r"spectra (\d+)V(\d+)m?A_", n)
            _require(
                v and "Raman shift (cm-1)" in text.splitlines()[0], "bias spectrum"
            )
            a, x = _two(text, 1)
            yield "raman", a, x, Path(n).stem, {"bias_v": int(v[1])}
        else:
            _require(
                text.splitlines()[0]
                in ("Wavenumbers,Absorbance", "Wavenumbers [1/cm],Absorbance"),
                "absorbance header",
            )
            a, x = _two(text, 1, ",")
            yield (
                "atr_" + str(len(a)),
                a,
                x,
                n,
                {"session": n.split("/")[-2][:6], "liquid_name": Path(n).stem},
            )


def read(paths, layout):
    if layout == "coal_multiangle":
        return _coal_read(paths, layout)
    _require(len(paths) == 1, "one archive required")
    with ZipFile(paths[0]) as z:
        if layout in MIR or layout in RAMAN:
            return _emit(_museum(z, layout))
        if layout in {"graphene_bias", "liquid_atr"}:
            return _emit(_other(z, layout))
        op = {
            "montesinho": _plants,
            "semiconductor_means": _chips,
            "mineral_vtir": _mineral,
            "ice_ir_series": _ice,
            "methanol_ices": _methanol,
        }[layout]
        return _emit(op(z))


_ICA = ("Fcad", "Vad", "Aad", "Mad")
_XRF = ("SiO2", "Al2O3", "Fe2O3", "K2O", "MgO", "Na2O", "CaO", "Substrate")
_FIELDS = (
    "light_deg",
    "light_dm",
    "detector_deg",
    "detector_dm",
    "azimuth_deg",
    "granularity",
)
_HEADER = (
    "Light source angles/Degree",
    "Light source distance/dm",
    "Detection angles/Degree",
    "Detection distance/dm",
    "Detection azimuth angles/Degree",
    "Granularity/mm",
    "Wavelength/nm",
)


def _members(path):
    if path.stat().st_size > 110_000_000:
        raise ValueError("Compressed archive too large")
    seen = set()
    total = 0
    with tarfile.open(path, mode="r|gz") as archive:
        for member in archive:
            parts = member.name.split("/")
            total += member.size
            if (
                member.name in seen
                or len(seen) >= 100
                or parts[0] != "Spectroscopy dataset"
                or any(k in ("", ".", "..") or "\\" in k or ":" in k for k in parts)
                or len(parts) > 3
                or member.size < 0
                or member.size > 10_000_000
                or total > 190_000_000
            ):
                raise ValueError("Unexpected archive member")
            seen.add(member.name)
            if member.isdir() and len(parts) <= 2 and member.size == 0:
                continue
            if (
                member.type not in (tarfile.REGTYPE, tarfile.AREGTYPE)
                or member.sparse
                or len(parts) != 3
            ):
                raise ValueError("Unexpected archive member type")
            _, folder, name = parts
            stem = PurePosixPath(name).stem
            if folder == "Picture" and name.endswith(".jpg"):
                continue
            if folder == "Analysis" and name == "XRD.csv":
                continue
            if not (
                (
                    folder == "Documentation"
                    and name.endswith(".txt")
                    and member.size <= 8192
                )
                or (
                    folder == "Analysis"
                    and name in ("ICA.csv", "XRF.csv")
                    and member.size <= 16384
                )
                or (folder == "Spectrum" and name.endswith(".csv"))
            ):
                raise ValueError("Unknown file in archive")
            with archive.extractfile(member) as f:
                yield folder, stem, f.read(member.size)


def _key(s):
    return " ".join(s.casefold().split()).replace("- ", "-")


def _assays(data, cols):
    rows = csv.DictReader(data.decode("ascii").splitlines())
    if rows.fieldnames != ["Type", *cols]:
        raise ValueError("Unknown analysis schema")
    out = {}
    for row in rows:
        if not any(row.values()):
            continue
        key = _key(row["Type"])
        if not key or key in out:
            raise ValueError("Ambiguous analysis type")
        out[key] = {k: float(row[k]) for k in cols if row[k] != "-"}
    return out


def _reference(doc, name, table, cols):
    declared = {}
    for pair in doc[name].split(";"):
        k, v = pair.split()
        if not v.endswith("%") or k.casefold() in declared:
            raise ValueError("Invalid reference")
        declared[k.casefold()] = float(v[:-1])
    selected = {k: declared[k.casefold()] for k in cols if k.casefold() in declared}
    # A conflict quarantines the entire assay. An unconfirmed entry stays missing.
    conflict = any(table[k] != v for k, v in selected.items() if k in table)
    return {
        k: (np.nan if conflict or k not in selected else table.get(k, np.nan))
        for k in cols
    }


def _spectra(stem, data):
    f = io.BytesIO(data)
    header = list(csv.reader(f.readline().decode("ascii") for _ in range(7)))
    if (
        tuple(r[0] for r in header) != _HEADER
        or len({len(r) for r in header}) != 1
        or any(header[-1][1:])
    ):
        raise ValueError("Invalid geometry header")
    values = np.loadtxt(f, delimiter=",", ndmin=2)
    if (
        values.shape[1] != len(header[0])
        or not np.isfinite(values).all()
        or not (np.diff(values[:, 0]) > 0).all()
    ):
        raise ValueError("Invalid spectral grid")
    m = pd.DataFrame({k: r[1:] for k, r in zip(_FIELDS, header[:6], strict=True)})
    for k in _FIELDS[:-1]:
        m[k] = pd.to_numeric(m[k], errors="raise")
    m["observation_id"] = [f"{stem}|column_{j}" for j in range(2, len(m) + 2)]
    m["sample_id"] = stem
    return values[:, 0], values[:, 1:].T, m


def _coal_read(paths, layout):
    """Match the file stem to its documentation and only then to assay Type."""
    if layout != "coal_multiangle" or len(paths) != 1:
        raise ValueError("Unexpected layout")
    docs = {}
    spectra = {}
    tables = {}
    for folder, stem, data in _members(paths[0]):
        if folder == "Spectrum":
            spectra[stem] = _spectra(stem, data)
        elif folder == "Documentation":
            pairs = [r.split(":", 1) for r in data.decode("ascii").splitlines()]
            doc = dict(pairs)
            if len(doc) != len(pairs):
                raise ValueError("Duplicate documentation field")
            docs[stem] = doc
        else:
            tables[stem] = _assays(data, _ICA if stem == "ICA" else _XRF)
    if not docs or docs.keys() != spectra.keys():
        raise ValueError("Unmatched documentation")
    keys = {stem: _key(doc["Type"]) for stem, doc in docs.items()}
    coal = {keys[k] for k, v in docs.items() if "ICA" in v}
    if (
        len(set(keys.values())) != len(keys)
        or set(keys.values()) != tables["XRF"].keys()
        or coal != tables["ICA"].keys()
    ):
        raise ValueError("Unmatched assay type")
    arrays = []
    frames = []
    axis = None
    for stem, (a, x, m) in spectra.items():
        doc = docs[stem]
        key = keys[stem]
        if _key("1/3 coking coal" if stem == "0.3 coking coal" else stem) != key:
            raise ValueError("Contradictory sample name")
        if axis is not None and not np.array_equal(a, axis):
            raise ValueError("Distinct grids")
        axis = a
        m["material_type"] = doc["Type"]
        m["base_type"] = doc["Base type"]
        m["producer"] = " ".join(doc["Producer"].split())
        m["spectrograph"] = doc["Spectrograph"]
        m[list(_ICA)] = np.nan
        for name, cols in [("ICA", _ICA), ("XRF", _XRF)]:
            if name in doc:
                for k, v in _reference(doc, name, tables[name][key], cols).items():
                    m[k] = v
        frames.append(m)
        arrays.append(x)
    return [
        ("reflectance", np.vstack(arrays), axis, pd.concat(frames, ignore_index=True))
    ]
