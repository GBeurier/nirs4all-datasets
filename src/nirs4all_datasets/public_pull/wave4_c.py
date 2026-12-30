"""Independent spectral views of biological materials and laboratory standards."""

from __future__ import annotations

import hashlib
from collections import Counter
from pathlib import Path
from typing import cast

import numpy as np
import pandas as pd


def _check(condition, reason):
    if not condition:
        raise ValueError(reason)


def _block(name, x, axis, m):
    x = np.asarray(x, float)
    a = np.asarray(axis, float)
    _check(
        x.shape == (len(m), len(a))
        and np.isfinite(a).all()
        and (np.all(np.diff(a) > 0) or np.all(np.diff(a) < 0)),
        "matrix dimensions or axis",
    )
    _check(
        m.observation_id.notna().all() and m.observation_id.is_unique,
        "observation identity",
    )
    return name, x, a, m.reset_index(drop=True)


def _curve(r):
    return hashlib.sha256(np.asarray(r, dtype="<f8").tobytes()).hexdigest()


def _acetyl(paths):
    ref = pd.read_csv(paths[0], sep=";", na_values=["-"])
    ref.columns = [
        "sample_id",
        "preparation",
        "fungus",
        "tube",
        "position",
        "initial_mass",
        "modified_mass",
        "wet_mass",
        "decayed_mass",
        "acetyl",
    ]
    blocks = []
    for prefix, name in (("Preprocessed", "processed"), ("Unprocessed", "raw")):
        spectra = []
        columns = []
        grid = None
        for path in paths:
            if path.name.startswith(prefix):
                t = pd.read_csv(path, sep=";", header=None, low_memory=False)
                a = t.iloc[1:, 0].to_numpy(float)
                _check(grid is None or np.array_equal(a, grid), "wood axes")
                grid = a
                columns.extend(t.iloc[0, 1:].tolist())
                spectra.append(t.iloc[1:, 1:].to_numpy(float).T)
        _check(
            Counter(Counter(columns).values()) == {3: 89, 2: 1}
            and set(columns) == set(ref.loc[ref.acetyl.notna(), "sample_id"]),
            "wood sample membership",
        )
        m = pd.DataFrame({"sample_id": columns}).merge(
            ref, on="sample_id", validate="m:1", how="left"
        )
        m["occurrence"] = m.groupby("sample_id").cumcount() + 1
        m["observation_id"] = name + ":" + m.sample_id + ":" + m.occurrence.astype(str)
        blocks.append(_block(name, np.vstack(spectra), grid, m))
    _check(
        blocks[0][3].sample_id.equals(blocks[1][3].sample_id),
        "unpaired specimen groups",
    )
    return blocks


def _water(paths):
    out = []
    for path in paths:
        t = pd.read_csv(path, sep=";")
        m = t.iloc[:, :14].copy()
        m.columns = [
            "water",
            "spectrum",
            "step_no",
            "series",
            "experiment",
            "meas_sample",
            "EDTA",
            "EBT",
            "metal",
            "nanoparticles",
            "laser",
            "power_setting",
            "integration_s",
            "averaged",
        ]
        m["power_setting"] = m.power_setting.astype(str)
        laser = str(m.laser.iat[0])
        _check(
            m.laser.nunique() == 1
            and laser in path.name
            and len(m) == 432
            and m.spectrum.is_unique,
            "laser and spectral identifiers",
        )
        _check(
            m.groupby(["experiment", "series"]).size().eq(18).all()
            and not m.duplicated(["experiment", "series", "EDTA"]).any(),
            "titration series",
        )
        _check((m.metal.eq(0) == m.series.eq("D")).all(), "blank titration")
        m["sample_id"] = m.experiment + ":" + m.series + ":" + m.EDTA.astype(str)
        m["observation_id"] = laser + ":" + m.spectrum
        out.append(_block("sers_" + laser, t.iloc[:, 14:], t.columns[14:], m))
    left, right = (
        b[3].set_index("sample_id").sort_index().iloc[:, [0, *range(2, 10)]]
        for b in out
    )
    _check(left.equals(right), "unmatched titration descriptors")
    return out


def _sphagnum(paths):
    _check(len(paths) == 4, "expected archived and revised sphagnum views")
    archived = {}
    out = []
    for path in paths:
        revised = "_V3" in path.name
        name = "smoothed" if "smoothed" in path.name else "raw"
        t = pd.read_csv(path, skiprows=3)
        k = t.columns.get_loc("wl350")
        axis = t.columns[k:].str.removeprefix("wl").astype(float)
        x = t.iloc[:, k:].to_numpy(float)
        m = t.iloc[:, :k].copy()
        _check(
            np.array_equal(axis, np.arange(350, 2501))
            and len(m) == 360
            and m.Species.nunique() == 9,
            "sphagnum axes or species",
        )
        keys = Counter(zip(m.Species, map(_curve, x), strict=True))
        if not revised:
            archived[name] = keys
            continue
        _check(
            keys == archived[name] and m.Moisture_percent.between(0, 100).all(),
            "changed spectra or invalid moisture",
        )
        m["sample_id"] = m.Species.str.replace(" ", "_") + "_" + m.Sample_ID.astype(str)
        m = m.rename(columns={"Sample_ID": "specimen_number"})
        duplicated = pd.Series(list(map(_curve, x))).duplicated(keep=False)
        _check(duplicated.sum() == 4, "ambiguous moss readings")
        m["verified_moisture"] = m.Moisture_percent.mask(duplicated)
        _check(
            m.sample_id.nunique() == 90
            and m.groupby("sample_id").Time.nunique().eq(4).all()
            and (m.Sample == m.sample_id + "_" + m.Time).all(),
            "invalid moss key",
        )
        m["observation_id"] = m.Sample
        m["curve_group"] = list(map(_curve, x))
        # A digest is specific to one spectral view.
        m = m.rename(columns={"curve_group": name + "_group"})
        out.append(_block(name, x, axis, m))
    left, right = (b[3] for b in out)
    _check(
        left.iloc[:, :-1]
        .set_index("Sample")
        .sort_index()
        .equals(right.iloc[:, :-1].set_index("Sample").sort_index()),
        "moss descriptors disagree",
    )
    for m in (left, right):
        for other in (left, right):
            if other is m:
                continue
            for key in ("raw_group", "smoothed_group"):
                if key not in m:
                    m[key] = m.Sample.map(other.set_index("Sample")[key])
    return out


def _tilden(paths):
    out = []
    for path in paths:
        t = pd.read_csv(path)
        cr = "continuum" in path.name
        k = t.columns.get_loc("Species") + 1
        m = t[["CFP_Region", "OTU", "Species"]].copy()
        _check(
            len(t) == 631
            and m.CFP_Region.nunique() == 12
            and m.Species.nunique() == 518,
            "unexpected regional inventory",
        )
        m["observation_id"] = m.CFP_Region + "|" + m.OTU + "|" + m.Species
        out.append(
            _block(
                "continuum" if cr else "corrected",
                t.iloc[:, k:],
                t.columns[k:].str.removeprefix("X_"),
                m,
            )
        )
    _check(
        set(out[0][3].observation_id) == set(out[1][3].observation_id),
        "unpaired regional means",
    )
    return out


def _broadleaves(paths):
    samples = pd.read_csv(next(p for p in paths if p.name == "samples.csv"), sep=";")
    keys = ["species", "tree_nr", "crown_position", "sample_nr"]
    _check(
        not samples.duplicated(keys).any()
        and len(samples) == 192
        and samples.groupby(keys[:3]).size().eq(3).all(),
        "leaf inventory",
    )
    out = []
    for path in paths:
        if path.name == "samples.csv":
            continue
        t = pd.read_csv(path)
        _check(
            t.shape == (192, 2151)
            and list(t.columns) == [f"wl{v}" for v in range(350, 2501)],
            "leaf spectral membership",
        )
        # No sample key in the spectrum tables and no documented ordering guarantee.
        m = pd.DataFrame(
            {"observation_id": [f"{path.stem}:{j}" for j in range(2, len(t) + 2)]}
        )
        out.append(_block(path.stem, t, t.columns.str.removeprefix("wl"), m))
    return out


def _dye(paths):
    t = pd.read_csv(paths[0], keep_default_na=False)
    if "Mix" in t:
        _check(
            len(t) == 2617 and t.ID.str.startswith("synD").sum() == 17,
            "DyeSPY material classes",
        )
        t = t.loc[~t.ID.str.startswith("synD")].reset_index(drop=True)
        a = (
            t.loc[t.ID == "NRs"]
            .drop(columns=["ID", "Mix"])
            .sort_values("Label")
            .reset_index(drop=True)
        )
        b = (
            t.loc[t.ID == "AuNRs"]
            .drop(columns=["ID", "Mix"])
            .sort_values("Label")
            .reset_index(drop=True)
        )
        _check(len(a) == 5 and a.equals(b), "control aliases")
        t = t.loc[t.ID != "AuNRs"].reset_index(drop=True)
        m = t.iloc[:, :3].copy()
        m["material"] = np.select(
            [m.ID.str.startswith(k) for k in ("aD", "sD", "hD")]
            + [
                m.ID.str.fullmatch("[A-Z]{1,2}"),
                m.ID.str.fullmatch("[A-Z]{3}"),
                m.ID.isin(["AuNRs", "NRs", "Hair Control"]),
            ],
            [
                "prepared",
                "solution",
                "on_hair",
                "short_code",
                "combined_code",
                "control",
            ],
            default="time_series",
        )
        m["formulation"] = m.ID.str.extract(r"^[ash](D\d+)$", expand=False)
        _check(m.formulation.nunique() == 60, "commercial identifiers")
        m["observation_id"] = "dye:" + m.ID + ":" + m.Label
    else:
        _check(
            len(t) == 1713
            and t.Brand.nunique() == 4
            and set(t.Type) == {"Perm", "Demi", "Semi"},
            "hair colour classes",
        )
        m = t.iloc[:, :4].copy()
        m["observation_id"] = "brand:" + m.Label
    x = t.iloc[:, -1340:].to_numpy(float)
    m["curve_group"] = list(map(_curve, x))
    return [_block("sers", x, t.columns[-1340:], m)]


def _invertebrates(paths):
    t = pd.read_csv(
        next(p for p in paths if p.name == "FTIR.csv"), keep_default_na=False
    )
    m = t.iloc[:, :6].copy()
    fields = m.SampleName.str.split("_", expand=True)
    _check(
        set(m.Treatment) == {"High", "None"}
        and m.Group.nunique() == 8
        and len(m) == 123,
        "grazing design",
    )
    _check(
        fields[1].eq(m.Treatment).all()
        and fields[2].eq(m.Camera.astype(str)).all()
        and fields[3].eq(m.Year.astype(str)).all(),
        "grazing identity",
    )
    m["grazing"] = m.Treatment.map({"High": "high", "None": "no_livestock"})
    m["Treatment"] = "code:" + m.Treatment
    m["observation_id"] = m.SampleName
    m["location_year"] = (
        m.Block
        + ":"
        + m.grazing
        + ":"
        + m.Camera.astype(str)
        + ":"
        + m.Year.astype(str)
    )
    _check(not m.duplicated(["location_year", "Group"]).any(), "duplicate group")
    return [_block("ftir", t.iloc[:, 6:], t.columns[6:], m)]


def _waste(paths):
    sheets = {}
    for path in paths:
        t = pd.read_csv(path, sep=";").dropna(axis=1, how="all")
        t = t.rename(
            columns={
                "Sample code": "observation_id",
                "Mois (%)": "moisture",
                "PCN (J/g)": "pcn_reported",
            }
        ).set_index("observation_id", verify_integrity=True)
        sheets[
            path.stem.split("_")[0] if "Lab" in path.name else path.stem.split("_")[1]
        ] = t
    field, subset, lab = (sheets[k] for k in ("Tot", "Red", "DT-Lab"))
    _check(
        len(subset) == 640 and field.loc[subset.index].equals(subset[field.columns]),
        "mismatched field subset",
    )
    field = field.join(subset[["moisture", "pcn_reported"]], how="left", validate="1:1")
    out = []
    for name, t in (("field", field), ("lab", lab)):
        k = t.columns.get_loc("908.1")
        m = (
            t.iloc[:, :k].copy()
            if name == "lab"
            else t.iloc[:, [0, 1, 2, -2, -1]].copy()
        )
        m = m.reset_index()
        fields = m.observation_id.str.replace(" ", "").str.split("-", expand=True)
        m["sample_id"] = fields[0] + "-" + fields[1]
        m["scan"] = fields.iloc[:, -1].str.removesuffix(".sam").astype(int)
        if name == "lab":
            m["aliquot"] = fields[2]
        _check(
            (fields[0] == "S" + m.lot.astype(str)).all()
            and m.sample_id.nunique() == (64 if name == "lab" else 384),
            "wood increment identifiers",
        )
        m["pcn_reported"] = m.pcn_reported.astype(float)
        m["net_calorific"] = m.pcn_reported.mask(m.sample_id.isin(["S8-14", "S8-7"]))
        out.append(_block(name, t.iloc[:, k : k + 125], t.columns[k : k + 125], m))
    a, b = (
        r[3]
        .groupby("sample_id")[["moisture", "net_calorific"]]
        .mean()
        .dropna(subset=["moisture"])
        for r in out
    )
    _check(
        a.index.equals(b.index)
        and a.net_calorific.equals(b.net_calorific)
        and (a.moisture - b.moisture).abs().max() <= 0.005001,
        "inconsistent laboratory references",
    )
    return out


def _pressed(paths):
    t = pd.read_csv(paths[0])
    _check(t.shape == (243, 229), "pressed soil groups")
    return [
        _block(
            "means",
            t.iloc[:, 1:],
            t.columns[1:],
            pd.DataFrame({"observation_id": t.sample_id}),
        )
    ]


def _smoke(paths):
    t = pd.read_csv(next(p for p in paths if p.name == "Mean_Spectra.csv"))
    values = []
    meta = []
    grid = None
    for (phase, fuel), d in t.groupby(["Phase", "Fuel Type"], sort=False):
        a = d.iloc[:, 2].to_numpy(float)
        _check(grid is None or np.array_equal(grid, a), "fuel wavenumbers")
        grid = a
        values.append(d["mean"].to_numpy(float))
        meta.append(
            {"observation_id": fuel + ":" + phase, "fuel": fuel, "phase": phase}
        )
    _check(len(meta) == 9, "fuel and phase combinations")
    return [_block("means", values, grid, pd.DataFrame(meta))]


def _astragalus(paths):
    out = []
    for path in paths:
        t = pd.read_csv(path)
        mode = "raman" if path.name == "7044.txt" else "uv"
        axis = t.columns[1:].astype(float)
        _check(
            np.array_equal(
                axis,
                np.arange(100, 4280, 2) if mode == "raman" else np.arange(200, 801),
            ),
            "radix spectral axis",
        )
        _check(
            t.Label.value_counts().to_dict() == {0: 10, 1: 10, 2: 10, 3: 10},
            "province membership",
        )
        m = pd.DataFrame(
            {
                "observation_id": [f"{mode}:{j}" for j in range(2, 42)],
                "code": t.Label,
                "origin": t.Label.map(
                    {0: "Inner Mongolia", 1: "Sichuan", 2: "Shanxi", 3: "Gansu"}
                ),
            }
        )
        out.append(_block(mode, t.iloc[:, 1:], axis, m))
    return out


_READERS = {
    "acetylated_pine_decay": _acetyl,
    "water_titration_sers": _water,
    "boreal_sphagnum_optics": _sphagnum,
    "tilden_leaf_means": _tilden,
    "finland_broadleaf_views": _broadleaves,
    "dyespy_sers": _dye,
    "hair_brand_sers": _dye,
    "grazing_invertebrates": _invertebrates,
    "waste_wood_italy": _waste,
    "pressed_soil_means": _pressed,
    "household_fuel_ftir": _smoke,
    "astragalus_raman_uv": _astragalus,
}


def read(
    paths: list[Path], layout: str
) -> list[tuple[str, np.ndarray, np.ndarray, pd.DataFrame]]:
    """Read pinned CSV exports, retaining native keys, codes and measurement grids."""
    return cast(list[tuple[str, np.ndarray, np.ndarray, pd.DataFrame]], _READERS[layout](paths))
