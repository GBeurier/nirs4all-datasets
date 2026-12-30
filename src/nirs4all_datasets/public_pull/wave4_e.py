"""Series grouped strictly by native grid, with links across views and conditions."""

import hashlib
import re
from collections import defaultdict
from io import BytesIO, StringIO
from pathlib import Path
from typing import cast
from zipfile import ZipFile

import numpy as np
import pandas as pd


def _check(test, reason):
    if not test:
        raise ValueError(reason)


def _packs(rows):
    groups = defaultdict(dict)
    keys = set()
    for title, axis, y, row in rows:
        a = np.asarray(axis, float)
        x = np.asarray(y, float)
        _check(
            x.shape == a.shape and a.ndim == 1 and np.isfinite(a).all() and (np.all(np.diff(a) > 0) or np.all(np.diff(a) < 0)),
            "Grid or shape mismatch",
        )
        key = (title, row["observation_id"])
        _check(key not in keys, "Duplicate source key")
        keys.add(key)
        _, values, labels = groups[title].setdefault(a.tobytes(), (a, [], []))
        values.append(x)
        labels.append(row)
    return [(f"{key}_{j}" if len(views) > 1 else key, np.stack(x), a, pd.DataFrame(labels)) for key, views in groups.items() for j, (a, x, labels) in enumerate(views.values(), 1)]


def _regolith(paths):
    for p in paths:
        mineral, lo, hi, void, mode = p.stem.split("_")
        _check(
            mineral in ("OLV", "PYX") and mode in ("r", "a", "sae"),
            "Unrecognised material code",
        )
        head = p.read_bytes().splitlines()[0]
        refl = mode == "r"
        _check(
            (b"Wavelength (micron)" if refl else b"Wavenumber (cm-1)") in head,
            "Inconsistent mineral axis",
        )
        a, x, error = np.loadtxt(p, skiprows=1).T
        _check(np.isfinite(error).all(), "Uncertainty column")
        yield (
            {"a": "ambient", "r": "wavelength", "sae": "asteroid"}[mode],
            a * 1000 if refl else a,
            x,
            {
                "observation_id": p.stem,
                "material": mineral,
                "sieve_um": f"{lo}-{hi}",
                "porosity": float(void),
                "preparation": p.stem.rsplit("_", 1)[0],
            },
        )


def _organic(paths):
    keys = defaultdict(dict)
    for p in paths:
        material, form = re.fullmatch(r"Raman spectrum_532nm_(.+)_(baseline corrected|raw) data", p.stem).groups()
        a, x = np.loadtxt(p).T
        _check(form not in keys[material], "Duplicate Raman view")
        keys[material][form] = a
        yield (
            "raw" if form == "raw" else "corrected",
            a,
            x,
            {
                "observation_id": material,
                "material": material.removesuffix("_H2O2"),
                "treatment": "H2O2" if material.endswith("_H2O2") else "original",
            },
        )
    _check(
        len(keys) == 21 and all(np.array_equal(v["raw"], v["baseline corrected"]) for v in keys.values()),
        "Unmatched baseline grid",
    )


def _ev(paths):
    from nirs4all_formats import open_bytes

    for p in paths:
        (r,) = open_bytes("sample.0", p.read_bytes())
        mode, sig = next(iter(r["signals"].items()))
        _check(
            p.name in r["metadata"]["bruker_opus_history"][0],
            "Conflicting EV export names",
        )
        origin, heat, rep = re.fullmatch(r"(HEPG2|HEK293|EPI|PBS)( EV 60 deg)?_0?([123])(?:_.*)?", p.stem).groups()
        _check(
            mode == ("absorbance" if origin == "PBS" else "atr"),
            "Unexpected buffer or EV signal",
        )
        yield (
            mode,
            sig["axis"]["values"],
            sig["values"],
            {
                "observation_id": p.stem,
                "source_group": origin,
                "tagged_temperature": 60.0 if heat else np.nan,
                "read_code": "rep_" + rep,
            },
        )


def _serum(paths):
    # Recover TXT precision by *all* four keys. The tabular export is rounded.
    rows = pd.read_csv(paths[-2], dtype=str, keep_default_na=False)
    _check(
        list(rows.columns[:4]) == ["acquisition_date", "substrate_batch", "class", "sample_code"],
        "Serum keys",
    )
    axis = np.asarray(rows.columns[4:], float)
    with ZipFile(paths[-1]) as z:
        lookup = set(z.namelist())
        digests = set()
        for date, batch, kind, code, *values in rows.itertuples(index=False, name=None):
            member = f"{date}_batch-{batch}_{kind}_{code}.txt"
            _check(member in lookup, "Serum alignment")
            lookup.remove(member)
            raw = z.read(member)
            digests.add(hashlib.sha256(raw).digest())
            a, x = np.loadtxt(BytesIO(raw)).T
            _check(
                np.allclose(a, axis, atol=0.050001, rtol=0) and np.allclose(x, np.asarray(values, float), atol=0.500001, rtol=0),
                "Serum profile mismatch",
            )
            yield (
                "sers",
                a,
                x,
                {
                    "observation_id": member[:-4],
                    "sample_id": f"{kind}_{code}",
                    "cohort": kind,
                    "acquisition": "day_" + date,
                    "substrate": batch,
                },
            )
        _check(
            not lookup and all(hashlib.sha256(p.read_bytes()).digest() in digests for p in paths[:-2]),
            "Unreconciled serum files",
        )


def _ice(paths):
    index = defaultdict(set)
    for p in paths:
        group, form = p.stem.split(", ")
        temp, mix = group.split(" K ")
        _check(form in ("raw", "corrected"), "Ice view")
        index[group].add(form)
        a, x = np.loadtxt(p, delimiter=",").T
        yield (
            form,
            a,
            x,
            {"observation_id": group, "mixture": mix, "temperature_k": float(temp)},
        )
    _check(len(index) == 12 and all(len(v) == 2 for v in index.values()), "Ice pairs")


_GLASS = ["na2o", "mgo", "al2o3", "sio2", "p2o5", "k2o", "cao", "tio2", "mno", "feo"]


def _glass(paths):
    chemistry = {}
    for p in paths:
        if p.suffix == ".xlsx":
            key = p.stem.removesuffix("_SEM")
            sheet = pd.read_excel(p, header=None)
            mapping = {str(a).lower(): b for a, b in sheet.iloc[2:].itertuples(index=False, name=None)}
            _check(
                key not in chemistry and len(mapping) == 14 and mapping["so3"] == mapping["nio"] == "n.d.",
                "Chemistry key",
            )
            chemistry[key] = mapping
    fractions = defaultdict(set)
    for p in paths:
        if p.suffix == ".txt":
            number, rock, size, temp, _, _ = p.stem.split("_")
            text = p.read_text(encoding="latin1")
            header, data = text.split("#Wavenumber")
            key = number + "_" + rock
            _check(
                header.splitlines()[1].strip() == number and header.splitlines()[2].strip() == rock and key in chemistry,
                "Glass identity",
            )
            fields = {v[0].strip(): v[1].strip() for v in (line.split("\t") for line in header.split("### Background")[0].splitlines()) if len(v) > 1}
            _check(
                size == fields["Grainsize"] and float(temp) == float(fields["Temperature"]),
                "Fraction identity",
            )
            fractions[key].add(size)
            a, wave, x = np.loadtxt(StringIO(data), skiprows=1).T
            _check(np.allclose(wave, 10000 / a, rtol=0, atol=0.000001), "Glass axes")
            row = {
                "observation_id": f"glass_{number}_{size}",
                "sample_id": "glass_" + number,
                "glass": rock,
                "fraction_um": size,
                "temperature_c": float(temp),
                "c2o3_reported": str(chemistry[key]["c2o3"]),
            }
            for name in _GLASS:
                raw = chemistry[key][name]
                row[name] = np.nan if raw == "n.d." else float(raw)
            yield "diffuse", a, x, row
    _check(
        set(fractions) == set(chemistry) and all(len(v) == 4 for v in fractions.values()),
        "Orphan glass",
    )


def _chlorides(paths):
    for p in paths:
        if p.stem.endswith("_fit"):
            # Derived fits have their own calculated channels.
            _check(np.loadtxt(p).shape == (1024, 4), "Changed fit layout")
        elif p.stem.startswith("RT"):
            a, total, *x = np.loadtxt(p, skiprows=10).T
            err = total - np.sum(x, axis=0)
            _check(np.nanmax(abs(err)) == 0, "RT sum disagreement")
            pol = p.stem.split("_")[1]
            for j, y in enumerate([total, *x]):
                yield (
                    "wavenumber" if j else "reported_sum",
                    a,
                    y,
                    {
                        "observation_id": f"rt_{pol}_{j}",
                        "compound": "K2ReCl6",
                        "temperature_k": np.nan,
                        "polarisation": pol,
                    },
                )
        else:
            t = pd.read_csv(p, sep="\t")
            _check(t.columns[0] == "Energy", "Energy heading")
            for c in t.columns[1:]:
                if p.stem == "K2SnCl6":
                    compound = "K2SnCl6"
                    pol = c.removeprefix("c_")
                    temp = np.nan
                else:
                    compound = "K2ReCl6"
                    pol = "par" if p.stem == "Parallel" else "crossed"
                    _check(c[0] == pol[0], "Polarisation alignment")
                    temp = float(c[1:-1].strip())
                yield (
                    "energy",
                    t.Energy,
                    t[c],
                    {
                        "observation_id": p.stem + "_" + c,
                        "compound": compound,
                        "temperature_k": temp,
                        "polarisation": pol,
                    },
                )


def _order(paths):
    by_name = {p.name: p for p in paths}
    t = pd.read_csv(by_name["data tr-raman.txt"])
    long_path = by_name["data tr-raman_5 K_long dynamics.txt"]
    _check(
        long_path.read_bytes() == by_name["oscillation map long.txt"].read_bytes(),
        "Divergent long delay views",
    )
    explicit = [float(v.removeprefix("RamanShift_cm-1_")) for v in t.columns[1:]]
    q = pd.read_csv(long_path)
    _check(
        t.columns[0] == "Delay_ps" and np.allclose(t.to_numpy(float), q.to_numpy(float), rtol=0, atol=2e-12) and np.array_equal(explicit, np.asarray(q.columns[1:], float)),
        "Delay map disagreement",
    )
    # Four two-picosecond traces reappear in the wider, keyed fluence map.
    anti = pd.read_csv(by_name["fluence_antistokes.txt"], skiprows=1)
    axis = anti.columns[1:].to_numpy(float)
    codes = {18: 18.5, 46: 46.2, 130: 138.9, 230: 231.5}
    _check(anti.shape == (8, 1341) and anti.iloc[:, 0].is_unique, "Anti-Stokes map keys")
    for row in anti.to_numpy(float):
        if row[0] not in codes.values():
            yield (
                "anti_fluence",
                axis,
                row[1:],
                {
                    "observation_id": f"anti_fluence_{row[0]:g}",
                    "series": "anti_fluence",
                    "delay_ps": np.nan,
                    "nominal_fluence": row[0],
                },
            )
    for p in paths:
        m = re.fullmatch(r"(Anti-Stokes|Stokes)_(\d+)uJcm-2", p.stem)
        if m:
            series, fluence = m.groups()
            raw = pd.read_csv(p, skiprows=3, na_values=["--"])
            data = raw.dropna(subset=["Unnamed: 0"])
            for c in data.columns[1:]:
                delay = float(c.removesuffix(" ps"))
                _check(data[c].notna().all(), "Unkeyed shift")
                if series == "Anti-Stokes" and delay == 2:
                    trace = raw[c].dropna().to_numpy(float)
                    wide = anti.loc[anti.iloc[:, 0] == codes[int(fluence)]].iloc[0, 1:].to_numpy(float)
                    start = len(axis) - len(trace)
                    _check(
                        start in (0, 386) and np.array_equal(trace, wide[start:]) and np.array_equal(axis[start : start + len(data)], data.iloc[:, 0]),
                        "Unverified anti-Stokes overlap",
                    )
                    yield (
                        "anti_fluence",
                        axis,
                        wide,
                        {
                            "observation_id": p.stem + "_" + c,
                            "series": series,
                            "delay_ps": delay,
                            "nominal_fluence": float(fluence),
                        },
                    )
                    continue
                yield (
                    "stokes" if series == "Stokes" else "anti",
                    data.iloc[:, 0],
                    data[c],
                    {
                        "observation_id": p.stem + "_" + c,
                        "series": series,
                        "delay_ps": delay,
                        "nominal_fluence": float(fluence),
                    },
                )
        elif p.name in ("LF-5K.txt", "HF-5K.txt", "data tr-raman.txt"):
            table = t if p.name == "data tr-raman.txt" else pd.read_csv(p, skiprows=3 if p.name == "LF-5K.txt" else 0)
            a = explicit if table is t else np.asarray(table.columns[1:], float)
            series = "long" if table is t else p.stem[:2]
            for row in table.to_numpy(float):
                yield (
                    series.lower(),
                    a,
                    row[1:],
                    {
                        "observation_id": f"{series}_{row[0]:g}",
                        "series": series,
                        "delay_ps": row[0],
                        "nominal_fluence": np.nan,
                    },
                )
        elif p.name in (
            "Fluence Stokes.txt",
            "pol-depend Raman Static.txt",
            "static_stok_temperature.txt",
        ):
            kind = {
                "Fluence Stokes.txt": "fluence",
                "pol-depend Raman Static.txt": "static_pol",
                "static_stok_temperature.txt": "static_temp",
            }[p.name]
            data = pd.read_csv(p, skiprows=int(kind == "static_temp"))
            for c in data.columns[1:]:
                yield (
                    kind,
                    data.iloc[:, 0],
                    data[c],
                    {
                        "observation_id": f"{kind}_{c}",
                        "series": kind,
                        "delay_ps": np.nan,
                        "nominal_fluence": float(c) if kind == "fluence" else np.nan,
                    },
                )


def _cspp(paths):
    with ZipFile(paths[-1]) as z:
        for p, fig in zip(paths[:5], (2, 4, 5, 6, 7), strict=True):
            table = pd.read_csv(p, dtype=str, keep_default_na=False)
            spectral = table.columns.str.fullmatch(r"-?\d+(?:\.\d+)?")
            a = table.columns[spectral].to_numpy(float)
            x = table.loc[:, spectral].to_numpy(float)
            keys = table.loc[:, ~spectral]
            files = defaultdict(list)
            for n in z.namelist():
                if n.startswith(f"Figure {fig}/") and n.endswith(".txt"):
                    b = z.read(n)
                    _check(
                        b"Raman Shift;" in b and b"Dark Subtracted #1;" in b,
                        "SERS header",
                    )
                    wa, y = np.loadtxt(
                        BytesIO(b.replace(b",", b".")),
                        delimiter=";",
                        skiprows=89,
                        usecols=(3, 7),
                    ).T
                    _check(np.allclose(a, wa, rtol=0, atol=2e-11), "CSPP grid")
                    files[y.tobytes()].append(Path(n).stem)
            records = {}
            for y, meta in zip(x, keys.to_dict("records"), strict=True):
                key = y.tobytes()
                _check(key in files, "CSPP source mismatch")
                ix = meta.pop("Unnamed: 0")
                meta.pop("X1", None)
                if key in records:
                    _check(
                        records[key][1] == meta,
                        "Duplicate profile with conflicting support",
                    )
                    records[key][0].append(ix)
                else:
                    records[key] = ([ix], meta, y)
            _check(files.keys() == records.keys(), "Unmatched CSPP file")
            for k, (rows, meta, y) in records.items():
                _check(len(rows) == len(files[k]), "CSPP count mismatch")
                label = "_".join(sorted(files[k]))
                item = {
                    "observation_id": f"f{fig}_{label}",
                    "figure": f"fig{fig}",
                    "csv_keys": "_".join(rows),
                }
                item.update({"protocol_" + field.lower(): v for field, v in meta.items()})
                item["spike_um"] = float(meta["conc"].removesuffix("uM")) if "conc" in meta else np.nan
                yield f"fig{fig}", a, y, item


def _fibres(paths):
    for p in paths:
        a, x = np.loadtxt(p, delimiter=",").T
        yield "ftir", a, x, {"observation_id": p.stem, "composition": p.stem}


def _polymer(paths):
    seen = set()
    for p in paths:
        a, x = np.loadtxt(p, delimiter=";", skiprows=1).T
        material = p.stem.removeprefix("FT-IR ").split(" sample")[0]
        _check(x.tobytes() not in seen, "Duplicate polymer curve")
        seen.add(x.tobytes())
        yield "ftir", a, x, {"observation_id": p.stem, "material": material}


_READERS = {
    "martin_regolith": (_regolith, 37),
    "sludge_material_raman": (_organic, 42),
    "ev_temperature_atr": (_ev, 21),
    "serum_cohort_sers": (_serum, 144),
    "methane_ice_ftir": (_ice, 24),
    "volcanic_glass_mir": (_glass, 20),
    "stein_chloride_raman": (_chlorides, 60),
    "exciton_phonon_raman": (_order, 177),
    "silver_paper_sers": (_cspp, 527),
    "textile_composition_ftir": (_fibres, 13),
    "rex_pet_products": (_polymer, 6),
}


def read(paths: list[Path], layout: str) -> list:
    """Verify source identities and retain each distinct signal and grid."""
    fn, expected = _READERS[layout]
    out = _packs(fn(paths))
    _check(sum(len(x) for _, x, _, _ in out) == expected, "Series count")
    return cast(list, out)


def _violet(paths):
    for p, power, zone in zip(paths, (10.0, 10.0, 100.0, 100.0), ("SERS", "Si", "SERS", "Si"), strict=True):
        _check(("siPart" in p.name) == (zone == "Si"), "Bath substrate mismatch")
        a, x = np.loadtxt(p).T
        _check((len(a) == 1001) == (power == 10.0), "Bath exposure mismatch")
        yield (
            "violet",
            a,
            x,
            {
                "observation_id": f"{zone}_{int(power)}",
                "region": zone,
                "power_percent": power,
            },
        )


_READERS["bath_violet_sers"] = (_violet, 4)
