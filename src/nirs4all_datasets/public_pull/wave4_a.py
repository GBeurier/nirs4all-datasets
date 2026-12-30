"""Measured soil and vegetation exports with native preparation and field identities."""

from __future__ import annotations

import hashlib
from pathlib import Path
from typing import cast

import numpy as np
import pandas as pd


def _check(condition, what):
    if not condition:
        raise ValueError(what)


def _block(name, x, grid, meta):
    x = np.asarray(x, dtype=float)
    a = np.asarray(grid, dtype=float)
    meta = meta.reset_index(drop=True)
    _check(
        x.shape == (len(meta), len(a)) and (np.all(np.diff(a) > 0) or np.all(np.diff(a) < 0)),
        "invalid axis or data dimensions",
    )
    _check(
        np.isfinite(a).all() and np.isfinite(x).any(axis=1).all(),
        "missing spectrum or coordinate",
    )
    _check(
        meta.observation_id.notna().all() and meta.observation_id.is_unique,
        "invalid observation keys",
    )
    return name, x, a, meta


def _dtpa(paths):
    book = pd.read_excel(next(p for p in paths if p.suffix == ".xlsx"), sheet_name=None, header=None)
    blocks = []
    for symbol in ("Cu", "Fe", "Mg", "Zn"):
        t = book[symbol]
        _check(
            t.shape == (192 if symbol == "Zn" else 181, 1558) and t.iat[0, 0] == symbol + "_mg_kg",
            "assay sheet",
        )
        a = book["Wavelengths"].iloc[1:, 0].to_numpy(float)
        _check(
            np.array_equal(a.round(), t.iloc[0, 1:].to_numpy(float)),
            "wavenumber headers",
        )
        x = t.iloc[1:, 1:].to_numpy(float)
        m = pd.DataFrame(
            {
                "observation_id": [f"{symbol}:{r}" for r in range(2, len(t) + 1)],
                "element": symbol,
                "curve_group": [hashlib.sha256(r.astype("<f8").tobytes()).hexdigest() for r in x],
                symbol + "_mg_kg": t.iloc[1:, 0].to_numpy(float),
            }
        )
        blocks.append(_block(symbol.lower(), x, a, m))
    _check(
        len(set().union(*(set(b[3].curve_group) for b in blocks))) == 243,
        "changed spectral overlap",
    )
    return blocks


def _poplar(paths):
    tables = pd.read_excel(paths[0], sheet_name=None)
    facts = tables["Soil samples"].set_index("COD_ELE", verify_integrity=True)
    t = tables["Vis-NIR"]
    horizons = []
    for site, r in facts.iterrows():
        for h in range(1, int(r.LAYER) + 1):
            row = {
                "observation_id": site.replace("_", "-") + f"-{h}",
                "site": site,
                "horizon": h,
                "depth_cm": r[f"DEPTH_{h}"],
                "LAYER": r.LAYER,
                "MAX_DEPTH": r.MAX_DEPTH,
                "WT_TEMP": str(r.WT_TEMP) if pd.notna(r.WT_TEMP) else None,
                "WT_PERM": str(r.WT_PERM) if pd.notna(r.WT_PERM) else None,
                "sampling_date": r.DATA,
                "irrigation": str(r.IRRIG).upper(),
                "longitude": r.longitude,
                "latitude": r.latitude,
            }
            row.update({s: r[f"{s}_{h}"] for s in ("CLAY", "SILT_F", "SILT_C", "SAND_F", "SAND_C")})
            if h == 1:
                row.update(
                    {
                        k: r[k]
                        for k in (
                            "CaCO3",
                            "N_NH4",
                            "N_NO3",
                            "P_P2O5",
                            "MAT_ORG",
                            "C_SOIL",
                            "pH",
                        )
                    }
                )
            horizons.append(row)
    m = pd.DataFrame({"observation_id": t.COD_ELE}).merge(pd.DataFrame(horizons), how="left", validate="1:1")
    _check(
        len(facts) == 137 and len(horizons) == 355 and len(m) == 300 and m.site.count() == 291,
        "horizon key coverage",
    )
    return [_block("soil_library", t.iloc[:, 1:], t.columns[1:], m)]


def _technosols(paths):
    blocks = []
    for p in paths:
        t = pd.read_csv(p)
        m = t.iloc[:, :28].rename(columns={"pH H2O": "pH_H2O", "pH KCl": "pH_KCl"}).copy()
        _check(
            len(t) == 120 and m.area.value_counts().to_dict() == {"s2": 40, "s10": 40, "s40": 40} and m.id.str.split("-").str[0].str.lower().eq(m.area).all(),
            "tailings area",
        )
        m["observation_id"] = m["sample_id"] = m.id
        m["years_of_accumulation"] = m.area.str[1:].astype(int)
        m[m.columns[2:28]] = m.iloc[:, 2:28].astype(float)
        blocks.append(_block(p.stem, t.iloc[:, 28:], t.columns[28:], m))
    _check(
        blocks[0][3].sort_values("id").reset_index(drop=True).equals(blocks[1][3].sort_values("id").reset_index(drop=True)),
        "inconsistent soil chemistry",
    )
    return blocks


def _preparations(paths):
    data = {"vis_nir": [], "atr": []}
    for path in paths:
        texture = path.stem.split("_")[-1]
        mode = "atr" if "MIR" in path.stem else "vis_nir"
        for title, t in pd.read_excel(path, sheet_name=None, header=None).items():
            if mode == "atr":
                t = t.T
            _check(
                list(t.iloc[0, :4]) == ["Sample ID", "N g.Kg-¹", "P mg.dm-³", "K mmolc.dm-³"] and len(t) == 101,
                "preparation references",
            )
            temp, mesh = title.replace("°", "").split("C-")
            m = pd.DataFrame(
                t.iloc[1:, :4].to_numpy(float),
                columns=["id", "N_reported", "P_reported", "potassium"],
            )
            m["texture"] = texture
            m["drying_c"] = float(temp)
            m["sieve_mm"] = float(mesh.removesuffix("mm"))
            m["sample_id"] = texture + ":" + m.id.astype(int).astype(str)
            m["observation_id"] = mode + ":" + m.sample_id + ":" + title
            m["sheet"] = title
            data[mode].append((t.iloc[1:, 4:].to_numpy(float), t.iloc[0, 4:].to_numpy(float), m))
    out = []
    for mode, groups in data.items():
        grid = groups[0][1]
        _check(
            len(groups) == 12 and all(np.array_equal(r[1], grid) for r in groups),
            "inconsistent preparation grid",
        )
        meta = pd.concat([r[2] for r in groups], ignore_index=True)
        _check(
            meta.groupby("sample_id").size().eq(6).all() and not meta.duplicated(["sample_id", "drying_c", "sieve_mm"]).any(),
            "missing preparation",
        )
        _check(
            meta.groupby("sample_id")[["P_reported", "N_reported", "potassium"]].nunique().eq(1).all().all(),
            "inconsistent preparation references",
        )
        out.append(_block(mode, np.vstack([r[0] for r in groups]), grid, meta))
    v, a = (b[3].drop_duplicates("sample_id").set_index("sample_id").sort_index() for b in out)
    _check(
        v[["N_reported", "potassium"]].equals(a[["N_reported", "potassium"]]) and set(v.index[v.P_reported != a.P_reported]) == {f"Clayey:{k}" for k in range(1, 6)},
        "reference disagreement",
    )
    for *_, m in out:
        m["P_available"] = m.P_reported.mask(m.sample_id.isin(v.index[v.P_reported != a.P_reported]))
    return out


def _profiles(paths):
    blocks = []
    for p in paths:
        t = pd.read_csv(p)
        k = t.columns.get_loc("band1")
        _check(list(t.columns[k:]) == [f"band{i}" for i in range(1, 257)], "profile bands")
        m = t.iloc[:, :k].copy()
        name = p.stem.split("_")[0].lower()
        m["sample_id"] = "profile:" + m["sample"].astype(str)
        m["observation_id"] = name + ":" + m.sample_id
        blocks.append(_block(name, t.iloc[:, k:], np.arange(1, 257), m))
    a, b = (pd.DataFrame(x, index=m["sample"]).sort_index() for _, x, _, m in blocks)
    _check(
        len(a) == 200 and a.index.equals(b.index) and set(a.index[(a != b).any(axis=1)]) == {22, 276, 299, 322},
        "unexpected profile differences",
    )
    return blocks


def _oasis(paths):
    x = pd.read_excel(next(p for p in paths if p.name.startswith("Soil")))
    _check(
        x.shape == (82, 2151) and np.array_equal(x.columns, np.arange(350, 2501)),
        "VNIR table",
    )
    return [
        _block(
            "soil",
            x,
            x.columns,
            pd.DataFrame({"observation_id": [f"sheet1:{r}" for r in range(2, 84)]}),
        )
    ]


def _wheat(paths):
    keys = ["year", "replication", "precedent", "plot", "water", "genotype", "nitrogen"]
    grain = ["grain_yield", "grain_C", "grain_N", "grain_CN", "N_output"]
    stages = {}
    finals = []
    auxiliary = []
    for path in paths:
        for title, t in pd.read_excel(path, sheet_name=None).items():
            if title == "Key":
                continue
            t = t.dropna(how="all")
            fields = t.iloc[:, :8].drop(columns="Part plant").copy()
            fields.columns = keys
            for key in ["year", "plot", "replication"]:
                fields[key] = fields[key].astype(int)
            _check(
                not fields.duplicated().any() and not fields.isna().any().any(),
                "duplicate or missing plot key",
            )
            stage = title.split("_")[-1]
            if title.startswith("Reflectance"):
                _check(
                    t["Part plant"].eq("Canopy").all() and list(t.columns[8:]) == list(range(339, 1075)),
                    "wheat reflectance grid",
                )
                stages[stage] = (fields, t.iloc[:, 8:].to_numpy(float))
                continue
            if title.startswith("Grain"):
                labels = grain
            elif title in ("Spikes", "Stem & leaves", "Total biomass"):
                prefix = {
                    "Spikes": "spike",
                    "Stem & leaves": "stem_leaf",
                    "Total biomass": "total",
                }[title]
                labels = [prefix + "_" + k for k in ("biomass", "C", "N", "CN", "N_uptake")]
            else:
                labels = {
                    "Temperature": [
                        "canopy_temperature",
                        "dry_temperature",
                        "wet_temperature",
                    ],
                    "Dualex": ["Chl", "Flav", "Anth", "NBI"],
                    "GreenSeeker": ["ndvi"],
                }[title.split("_")[0]]
            fields[labels] = t.iloc[:, 8:].to_numpy(float)
            if stage.startswith("GS"):
                auxiliary.append((stage, fields))
            else:
                finals.append(fields)
    _check(
        len(stages) == 5 and len(finals) == 4 and len(auxiliary) == 9,
        "wheat components",
    )
    frames = []
    values = []
    universe = set(map(tuple, finals[0][keys].values))
    _check(
        len(universe) == 192 and all(set(map(tuple, t[keys].values)) == universe for t in finals + [r[1] for r in auxiliary]),
        "inconsistent plot design",
    )
    for stage, (m, x) in stages.items():
        _check(set(map(tuple, m[keys].values)) <= universe, "unknown plot")
        for t in finals + [f for s, f in auxiliary if s == stage]:
            m = m.merge(t, on=keys, validate="1:1", how="left")
        m["sample_id"] = m.year.astype(str) + ":plot:" + m["plot"].astype(str)
        m["stage"] = stage
        m["observation_id"] = m.sample_id + ":" + stage
        valid = np.isfinite(x).any(axis=1)
        _check(
            (~valid).sum() == (9 if stage == "GS32" else 0),
            "missing canopy observations",
        )
        frames.append(m.loc[valid])
        values.append(x[valid])
    return [
        _block(
            "canopy",
            np.vstack(values),
            np.arange(339, 1075),
            pd.concat(frames, ignore_index=True),
        )
    ]


def _peat(paths):
    blocks = []
    for p in paths:
        t = pd.read_csv(p, skiprows=3, low_memory=False)
        m = t.iloc[:, :30].rename(columns={"PFT_lichens": "PFT_lichen"}).copy()
        m["observation_id"] = m["sample_id"] = m.Plot_ID
        m[m.columns[13:29]] = m.iloc[:, 13:29].astype(float)
        _check(
            m.Site.nunique() == 13 and len(m) == 446 and m.iloc[:, 18:29].sum(axis=1).eq(100).all(),
            "plot coverage",
        )
        _check(
            m.SWIR_class.value_counts().to_dict() == {0: 371, 1: 23, 2: 52},
            "SWIR flags",
        )
        blocks.append(
            _block(
                "smoothed" if "smoothed" in p.name else "raw",
                t.iloc[:, 30:],
                t.columns[30:].str[2:],
                m,
            )
        )
    _check(
        blocks[0][3].set_index("Plot_ID").sort_index().equals(blocks[1][3].set_index("Plot_ID").sort_index()),
        "peatland metadata",
    )
    return blocks


def _leaves(paths):
    tissue, full, test, anatomy, bio, category = (pd.read_csv(p, sep="\t") for p in paths)
    _check(len(tissue) == 70 and len(full) == 1095 and len(test) == 233, "leaf tables")
    full = full.loc[~full.iloc[:, 13:].isna().all(axis=1)]
    m = full.iloc[:, :13].rename(columns={"Leaf type": "leaf_type", "Needle age": "needle_age"}).copy()
    m["observation_id"] = ["survey:" + str(i + 2) for i in m.index]
    m["taxon"] = m.Species.str.replace("Scleromorphic_HY_", "Ficus_", regex=False)
    m = m.reset_index(drop=True)
    for t, cols in (
        (anatomy, anatomy.columns[9:]),
        (bio, bio.columns[8:]),
        (category, ["Anth_category"]),
    ):
        # Day, species and individual meter readings at the precision of the survey.
        positions = []
        for r in t.itertuples(index=False):
            match = m.Year.eq(r.Year) & m.DOY.eq(r.DOY) & m.taxon.eq(r.Species)
            for k in ("CCMCFR", "Dxvalues", "SPADvalues"):
                match &= np.isclose(m[k], getattr(r, k), atol=0.005001, rtol=0, equal_nan=True)
            _check(match.sum() == 1, "ambiguous meter fingerprint")
            positions.append(match.idxmax())
            if "TotalChl_ugcm2" in t:
                _check(
                    abs(m.loc[positions[-1], "TotalChl_ugcm2"] - r.TotalChl_ugcm2) <= 0.0051,
                    "leaf assay mismatch",
                )
        _check(len(set(positions)) == len(t), "nonunique meter match")
        subset = t[list(cols)].copy()
        subset.index = positions
        m = m.join(subset, validate="1:1")
    # The tissue table lacks meter readings. Cross-check the 16 laminar
    # entries against the linked mass per area and the anatomical subset.
    subset = tissue.loc[tissue.Anatomy.eq("Laminar")]
    positions = []
    for r in subset.itertuples(index=False):
        match = m.Year.eq(r.Year) & m.DOY.eq(r.DOY) & m.taxon.eq(r.Species) & (m.LMA_gcm2 * 1000).round(4).eq(r.LMA_mgcm2)
        _check(
            match.sum() == 1 and m.loc[match, "Leaf_Thickness_um"].notna().all(),
            "unresolved leaf anatomy fingerprint",
        )
        positions.append(match.idxmax())
    _check(
        len(set(positions)) == len(subset) == 16
        and np.allclose(
            subset.Mesophyll_area_fraction + subset.Non_photos_area_fraction,
            1,
            atol=1e-8,
            rtol=0,
        ),
        "invalid leaf tissue fractions",
    )
    fractions = subset[["Mesophyll_area_fraction", "Non_photos_area_fraction", "Photo_NonPhoto_ratio"]].copy()
    fractions.index = positions
    m = m.join(fractions, validate="1:1")
    test_meta = test.iloc[:, :10].rename(columns={"Leaf type": "leaf_type"}).copy()
    test_meta["observation_id"] = ["validation:" + str(i + 2) for i in test_meta.index]
    _check(
        len(m) == 193 and m.LMA_gcm2.count() == 193 and m.Leaf_Thickness_um.count() == 60,
        "leaf match counts",
    )
    return [
        _block("survey", full.iloc[:, 13:], full.columns[13:].str[1:], m),
        _block("validation", test.iloc[:, 10:], test.columns[10:].str[1:], test_meta),
    ]


def _shallots(paths):
    tables = pd.read_excel(next(p for p in paths if p.suffix == ".xlsx"), sheet_name=None, header=None)
    d = dict(tables["Information"].iloc[:, [1, 3]].dropna().to_numpy())
    t = tables["Biochem data + RAW absorbance"].dropna(how="all")
    m = t.iloc[1:, :8].copy()
    m.columns = [
        "treatment",
        "number",
        "flavonoids",
        "phenolics",
        "quercetin",
        "kaempferol",
        "IC50",
        "AEAC",
    ]
    m[m.columns[2:]] = m.iloc[:, 2:].astype(float)
    m["number"] = m.number.astype(int)
    _check(
        set(m.number) == set(range(1, 145)) and m.groupby("treatment").size().eq(12).all(),
        "shallot design",
    )
    cultivar, watering = m.treatment.str.split(".", regex=False, expand=True).values.T
    cultivar = pd.Series(cultivar, index=m.index)
    watering = pd.Series(watering, index=m.index)
    m["cultivar"] = cultivar.map(d)
    m["watering"] = watering.map(d)
    _check(
        m.cultivar.nunique() == 3 and m.watering.nunique() == 4 and (watering == "T" + (((m.number - 1) // 36) + 1).astype(str)).all(),
        "shallot codebook",
    )
    m["observation_id"] = m["sample_id"] = "shallot:" + m.number.astype(str)
    return [_block("bulbs", t.iloc[1:, 8:], t.iloc[0, 8:], m)]


def _film(paths):
    ref = pd.read_excel(
        next(p for p in paths if p.name.startswith("Reference")),
        sheet_name="Custom_ Ext Data Soil",
    )
    labs = ref.iloc[:, 14:].astype(float).copy()
    labs.columns = [
        "DOC",
        "acidity",
        "Al",
        "Ca",
        "H",
        "Mg",
        "K",
        "Na",
        "LOI",
        "pH_CaCl2",
        "pH_water",
        "moisture",
        "total_carbon",
        "total_nitrogen",
    ]
    labs["sample_id"] = ref.Depth
    labs["client"] = ref.Client_Sample_ID
    labs["site"] = ref["Site ID"]
    labs["horizon"] = ref.Horizon
    out = []
    for p in paths:
        if p.name.startswith(("Direct", "Indirect")):
            t = pd.read_excel(p, sheet_name="Combined_data")
            t = t.loc[t.Sample_Name.str.endswith(".asp")]
            m = pd.DataFrame({"observation_id": t.Sample_Name})
            m["sample_id"] = t.Sample_Name.str.extract(r"^\d+-(138a EFG\d+(?:-\d+)?)\s*(?:plastic)?-\d+\.asp$", expand=False)
            _check(
                set(m.sample_id) == set(labs.sample_id) and m.groupby("sample_id").size().eq(5).all(),
                "soil scan identifiers",
            )
            m = m.merge(labs, on="sample_id", validate="m:1", how="left")
            out.append(_block(p.stem.split()[0].lower(), t.iloc[:, 1:1799], t.columns[1:1799], m))
    t = pd.read_csv(next(p for p in paths if p.suffix == ".csv"), skiprows=7)
    _check(
        len(t) == 3 and np.allclose(t.iloc[:2, 1:].mean(axis=0), t.iloc[2, 1:], rtol=0, atol=2e-9),
        "FEP film mean",
    )
    out.append(
        _block(
            "film",
            t.iloc[:2, 1:],
            t.columns[1:],
            pd.DataFrame({"observation_id": ["film:9", "film:10"]}),
        )
    )
    return out


def _charcoal(paths):
    tables = pd.read_excel(paths[0], sheet_name=None)
    q = tables["Charcoal quality"]
    q.columns = [
        "species",
        "short_log",
        "moisture",
        "volatiles",
        "ash",
        "fixed_carbon",
        "apparent_density",
    ]
    b = tables["Wood basic density"]
    b.columns = ["species", "short_log", "wood_density"]
    t = tables["Charcoal spectra"]
    m = t.iloc[:, :3].copy()
    m.columns = ["species", "short_log", "piece"]
    for frame in (m, q, b):
        frame["species"] = frame.species.str.strip()
    b["species"] = b.species.replace(
        {
            "D. excelsa": "Dinizia excelsa",
            "T. guianensis": "Tapirira guianensis",
            "B. gaudichaudii": "Brosimum gaudichaudii",
            "S. guianensis": "Simaba guianensis",
            "P. suaveolens": "Pseudopiptadenia suaveolens",
            "Caryocar sp.2": "Caryocar sp. 2",
            "Caryocar sp.1": "Caryocar sp. 1",
        }
    )
    keys = ["species", "short_log"]
    _check(len(q) == 69 and m.groupby(keys).size().eq(10).all(), "charcoal logs")
    for ref in (q, b):
        m = m.merge(ref, on=keys, how="left", validate="m:1")
    _check(
        m.moisture.count() == 690 and m.wood_density.count() == 610 and np.allclose(m.volatiles + m.ash + m.fixed_carbon, 100),
        "charcoal coverage or mass balance",
    )
    m["sample_id"] = m.species + ":" + m.short_log.astype(str)
    m["observation_id"] = m.sample_id + ":" + m.piece.astype(str)
    return [_block("charcoal", t.iloc[:, 3:], t.columns[3:], m)]


_READERS = {
    "dtpa_soil_metals": _dtpa,
    "italian_poplar_soils": _poplar,
    "brejui_technosols": _technosols,
    "npk_preparations": _preparations,
    "profile_imaging_swir": _profiles,
    "oasis_soil_vnir": _oasis,
    "spanish_wheat_canopy": _wheat,
    "peatland_reflectance": _peat,
    "laminar_chlorophyll": _leaves,
    "shallot_water_stress": _shallots,
    "soil_fep_film": _film,
    "amazon_charcoal": _charcoal,
}


def read(paths: list[Path], layout: str) -> list[tuple[str, np.ndarray, np.ndarray, pd.DataFrame]]:
    """Read the selected, hash-pinned export without changing axes or fitting models."""
    return cast(list[tuple[str, np.ndarray, np.ndarray, pd.DataFrame]], _READERS[layout](paths))
