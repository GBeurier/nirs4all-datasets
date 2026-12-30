"""Readers for field measurements and laboratory samples."""

from __future__ import annotations

import io
import re
import zipfile

import numpy as np
import pandas as pd


def _csv(path, **kw):
    return pd.read_csv(path, float_precision="round_trip", **kw)


def _block(name, data, axis, meta):
    x = np.asarray(data, dtype=float)
    a = np.asarray(axis, dtype=float)
    if (
        x.shape != (len(meta), len(a))
        or len(a) < 2
        or not (np.all(np.diff(a) > 0) or np.all(np.diff(a) < 0))
    ):
        raise ValueError(f"{name}: inconsistent spectral grid")
    if not np.isfinite(a).all() or np.isinf(x).any() or np.isnan(x).all(axis=1).any():
        raise ValueError(f"{name}: invalid spectrum")
    if (
        not meta.observation_id.is_unique
        or meta[["observation_id", "sample_id"]].isna().any().any()
    ):
        raise ValueError(f"{name}: invalid identifiers")
    return name, x, a, meta.reset_index(drop=True)


def _nanhu(paths):
    d = _csv(paths[2], encoding="gbk")
    if list(d.columns[:2]) != ["采样地点", "全氮"]:
        raise ValueError("Unexpected Nanhu headers")
    keys = [f"nanhu_{r}" for r in range(2, len(d) + 2)]
    meta = pd.DataFrame(
        {
            "observation_id": keys,
            "sample_id": keys,
            "locality": d.iloc[:, 0],
            "total_nitrogen": d.iloc[:, 1],
        }
    )
    return [_block("nanhu", d.iloc[:, 2:], d.columns[2:], meta)]


def _lichens(paths):
    d = _csv(paths[0], comment="#")
    meta = d.Lichen_sample.str.extract(
        r"^(?P<taxon>.+)_(?P<condition>fresh|dry)_(?P<number>[0-9]+)$"
    )
    meta["observation_id"] = d.Lichen_sample
    meta["sample_id"] = meta.taxon + "_" + meta.number
    if (
        meta.isna().any().any()
        or not meta.groupby("sample_id").condition.nunique().eq(2).all()
    ):
        raise ValueError("Unpaired lichen identifiers")
    return [
        _block("reflectance", d.iloc[:, 1:], d.columns[1:].str.removeprefix("wl"), meta)
    ]


def _forest(paths):
    q = _csv(paths[0])
    plots = _csv(paths[4])[["Plot_ID", "Site", "Site_type", "Date"]]
    result = []
    for j, name, width in [(6, "raw", 2), (2, "smoothed", 3)]:
        d = _csv(paths[j])
        meta = d.iloc[:, :width].merge(
            q, on=["Plot_ID", "Quadrat_ID"], how="left", validate="1:1", indicator=True
        )
        if not meta.pop("_merge").eq("both").all() or len(q) != len(d):
            raise ValueError("Inconsistent quadrat keys")
        meta = meta.merge(plots, on="Plot_ID", how="left", validate="m:1")
        if meta.Site.isna().any():
            raise ValueError("Unmapped plot")
        meta["sample_id"] = meta.Plot_ID + "_" + meta.Quadrat_ID
        meta["observation_id"] = name + "_" + meta.sample_id
        result.append(
            _block(
                name, d.iloc[:, width:], d.columns[width:].str.removeprefix("wl"), meta
            )
        )
    return result


def _spuikom(paths):
    result = []
    tables = {p.name: p for p in paths}
    if len(paths) != len(tables) or len(tables) != 3:
        raise ValueError("Incomplete PANGAEA series")
    for lo, hi in [(350, 1000), (1001, 1750), (1751, 2500)]:
        name = f"reflectance_{lo}_{hi}"
        raw = tables[f"Garaba-etal_2021_{lo}-{hi}.tab"].read_bytes()
        d = _csv(io.BytesIO(raw.split(b"*/", 1)[1]), sep="\t")
        axis = [
            int(re.fullmatch(r"Refl \(raw at (\d+) nm\)", s)[1]) for s in d.columns[8:]
        ]
        if axis != list(range(lo, hi + 1)):
            raise ValueError("Unexpected PANGAEA grid")
        m = d.iloc[:, :8].copy()
        m.columns = [
            "label",
            "image",
            "material_state",
            "condition",
            "date_time",
            "latitude",
            "longitude",
            "height_m",
        ]
        m["sample_id"] = m.label.str.replace(
            r"^(PET_Bottles|LDPE_PMD)_.*$", r"\1", regex=True
        )
        m["observation_id"] = [f"{name}_{r}" for r in range(1, len(m) + 1)]
        result.append(_block(name, d.iloc[:, 8:], axis, m))
    return result


def read(paths, layout):
    return {
        "nanhu_soils": _nanhu,
        "boreal_lichens": _lichens,
        "forest_floor": _forest,
        "spuikom": _spuikom,
        "wheat_salinity": _salinity,
        "tree_scattering": _trees,
        "zlatia_wheat": _wheat,
        "lena_delta": _lena,
        "martian_kaolinite": _mars,
        "riotinto_rocks": _riotinto,
        "lunar_ice": _ice_mixtures,
        "river_ice": _river,
        "sispec_snow": _snow,
    }[layout](paths)


def _river(paths):
    master = _csv(paths[3], usecols=range(19))
    master.columns = master.columns.str.strip().str.replace(" ", "_")
    if (
        not master.spectrum_file.is_unique
        or not (master.sample_id + ".sig").eq(master.spectrum_file).all()
    ):
        raise ValueError("Invalid river ice key")
    result = []
    matched = set()
    for j, period in enumerate(("freeze", "breakup")):
        sheets = pd.read_excel(
            paths[j], sheet_name=None, header=None, engine="openpyxl"
        )
        r = sheets["Reflectance Wide Table"]
        radiance = sheets["Radiance Wide Table"]
        info = sheets["File Information Summary"].iloc[1:, :7]
        names = r.iloc[0, 1:].tolist()
        if (
            names != radiance.iloc[0, 1::2].tolist()
            or names != info.iloc[:, 1].tolist()
            or matched.intersection(names)
            or not radiance.iloc[0, 2::2].isna().all()
        ):
            raise ValueError("Inconsistent .sig keys")
        if radiance.iloc[1, 1:].tolist() != ["Reference radiance", "Target radiance"] * len(
            names
        ):
            raise ValueError("Unexpected radiance ordering")
        matched.update(names)
        axis = r.iloc[1:, 0].to_numpy(float)
        if not np.array_equal(axis, radiance.iloc[2:, 0].to_numpy(float)):
            raise ValueError("Unmatched radiance grid")
        meta = (
            master.set_index("spectrum_file", drop=False)
            .loc[names]
            .reset_index(drop=True)
        )
        meta["session"] = meta.river + "_" + meta.date.astype(str)
        meta["ice_class"] = meta.tier1_main.replace("Unlabeled", np.nan)
        meta["surface"] = meta.pop("target")
        meta["longitude_sig"] = info.iloc[:, 2].to_numpy(float)
        meta["latitude_sig"] = info.iloc[:, 3].to_numpy(float)
        if (
            meta.instrument.tolist() != info.iloc[:, 5].tolist()
            or not meta.bands_numbers.eq(len(axis)).all()
        ):
            raise ValueError("Instrument mismatch")
        for kind, values in [
            ("reflectance", r.iloc[1:, 1:]),
            ("radiance", radiance.iloc[2:, 2::2]),
        ]:
            name = period + "_" + kind
            m = meta.copy()
            m["observation_id"] = name + "_" + m.sample_id
            result.append(_block(name, values.T, axis, m))
    if matched != set(master.spectrum_file):
        raise ValueError("Unmatched river metadata")
    return result


def _snow(paths):
    import h5py

    meta = []
    spectra = []
    axis = None
    with zipfile.ZipFile(paths[0]) as z:
        for member in sorted(z.namelist()):
            if not member.endswith(".nc"):
                continue
            with h5py.File(io.BytesIO(z.read(member)), "r") as f:
                key = f.attrs["distribution_name"].decode()
                if key + ".nc" != member or (
                    axis is not None and not np.array_equal(f["wavelength"][:], axis)
                ):
                    raise ValueError("Inconsistent SISpec metadata")
                axis = f["wavelength"][:]
                values = f["reflectance"][0].astype(float)
                values[values == f["reflectance"].attrs["_FillValue"].item()] = np.nan
                spectra.append(values)
                row = {
                    "observation_id": key,
                    "sample_id": key,
                    "station": key[:3],
                    "instrument": f.attrs["instrument"].decode(),
                    "serial": f.attrs["instrument_id"].decode(),
                }
                for field in (
                    "lat",
                    "lon",
                    "alt",
                    "time",
                    "rough_code",
                    "rough_lat",
                    "rough_vert",
                    "air_temp",
                    "snow_temp",
                    "cloud",
                    "wind",
                    "density",
                    "thickness",
                    "hardness",
                    "wetness",
                    "main_type",
                    "sub_type",
                    "fraction",
                    "size",
                ):
                    if field not in f:
                        continue
                    col = f[field]
                    for k, v in enumerate(col[()].flat, 1):
                        suffix = (
                            f"_{k}"
                            if field in ("main_type", "sub_type", "fraction", "size")
                            else ""
                        )
                        row[field + suffix] = (
                            np.nan if v == col.attrs["_FillValue"].item() else v.item()
                        )
                meta.append(row)
    return [_block("reflectance", spectra, axis, pd.DataFrame(meta))]


def _ice_mixtures(paths):
    result = []
    # Workbook 4 repeats the angular samples of workbook 3.
    for j, name in [
        (1, "condensation"),
        (2, "abundance"),
        (3, "shape"),
        (5, "mixture_angles"),
        (6, "ice_angles"),
    ]:
        rows = []
        spectra = []
        axis = None
        for sheet, d in pd.read_excel(
            paths[j], sheet_name=None, header=None, engine="openpyxl"
        ).items():
            start = 2 if j == 1 else 1
            grid = (
                d.iloc[start:, 0].to_numpy(float)
                if j <= 2
                else np.arange(1, len(d), dtype=float)
            )
            if axis is not None and not np.array_equal(grid, axis):
                raise ValueError("Inconsistent ice experiment axis")
            axis = grid
            separator = None
            for col in range(int(j <= 2), d.shape[1]):
                title = d.iat[start - 1, col]
                signal = d.iloc[start:, col]
                if signal.isna().all():
                    separator = title
                    continue
                if pd.isna(title) or (j != 1 and separator is None):
                    raise ValueError("Missing laboratory condition")
                row = {
                    "observation_id": f"{name}_{sheet}_{col + 1}",
                    "file_label": title,
                    "sheet": sheet,
                    "source_column": col + 1,
                }
                if j == 1:
                    row.update(sample_id="condensation", time_s=float(d.iat[0, col]))
                elif j == 2:
                    abundance = float(separator.split("_", 1)[0])
                    row.update(
                        ice_percent=abundance,
                        phase_deg=float(sheet.split("=")[1].rstrip("°")),
                        sample_id=f"mixture_{abundance:g}",
                    )
                elif j == 3:
                    size = separator.split("_")[0]
                    row.update(
                        size_bin=size,
                        grain_shape=sheet.split("_")[0],
                        sample_id=f"ice_{size}",
                    )
                elif j == 5:
                    abundance = float(sheet.removesuffix("wt"))
                    row.update(
                        ice_percent=abundance,
                        phase_deg=float(separator),
                        sample_id=f"mixture_{abundance:g}",
                    )
                else:
                    row.update(
                        size_bin=sheet,
                        phase_deg=float(separator),
                        sample_id=f"ice_{sheet}",
                    )
                rows.append(row)
                spectra.append(signal.to_numpy(float))
        result.append(_block(name, spectra, axis, pd.DataFrame(rows)))
    return result


def _mars(paths):
    d = pd.read_excel(paths[0], sheet_name="Data", header=None, engine="openpyxl")
    result = []
    # Only use a physical coordinate where the local subtable provides it.
    for name, site, first, stop, axis_column in [
        ("nili_raw", "Nili Fossae", 1, 13, 0),
        ("nili", "Nili Fossae", 15, 20, 13),
        ("mawrth_raw", "Mawrth Vallis", 20, 38, None),
        ("mawrth", "Mawrth Vallis", 40, 46, 38),
        ("mawrth_kmn", "Mawrth Vallis", 48, 51, 46),
        ("leighton_raw", "Leighton Crater", 52, 59, None),
        ("leighton", "Leighton Crater", 61, 66, 59),
    ]:
        start = 2 if name.endswith("_raw") else 1
        values = d.iloc[start:, first:stop].dropna(how="all")
        if not values.index.equals(pd.RangeIndex(start, start + len(values))):
            raise ValueError("Missing planetary grid row")
        if axis_column is None:
            axis = np.arange(1, len(values) + 1)
        else:
            axis = d.loc[values.index, axis_column].to_numpy(float)
            if axis_column == 0:
                axis = axis * 1000
            elif not np.allclose(
                axis,
                d.loc[values.index, axis_column + 1].to_numpy(float) * 1000,
                rtol=0,
                atol=1e-8,
            ):
                raise ValueError("Inconsistent nm and micron columns")
        labels = d.iloc[start - 1, first:stop].tolist()
        ids = [name + "_" + v for v in labels]
        m = pd.DataFrame(
            {"observation_id": ids, "sample_id": ids, "region": site, "mars_label": labels}
        )
        result.append(_block(name, values.T, axis, m))
    return result


def _riotinto(paths):
    ref = pd.read_excel(
        paths[2], sheet_name="Sheet1", header=None, nrows=22, engine="openpyxl"
    )
    mapping = {}
    for col, first, end in [(1, 18, 23), (25, 40, 43), (45, 60, 63), (64, 81, 84)]:
        for i in range(5, len(ref)):
            key = ref.iat[i, col]
            if pd.isna(key):
                continue
            entries = mapping.setdefault(key.strip(), {})
            for k in range(first, end):
                field = ref.iat[3, k].lower()
                value = ref.iat[i, k]
                if not pd.isna(value):
                    entries.setdefault(field, set()).add(float(value))
    refs = {
        key: {
            field: next(iter(v)) if len(v) == 1 else np.nan
            for field, v in fields.items()
        }
        for key, fields in mapping.items()
    }
    curves = []
    metadata = []
    axis = None
    for sheet, d in pd.read_excel(paths[1], sheet_name=None, engine="openpyxl").items():
        if axis is not None and not np.array_equal(d.nm, axis):
            raise ValueError("Riotinto wavelength mismatch")
        axis = d.nm.to_numpy(float)
        site = sheet.split(" <")[0].removesuffix(" bulk")
        fraction = "bulk" if sheet.endswith("bulk") else "under_2_um"
        for col in d.columns[1:]:
            key = col.strip()
            metadata.append(
                dict(
                    observation_id=key + "_" + fraction,
                    sample_id=key,
                    site=site,
                    preparation=fraction,
                    **refs.get(key, {}),
                )
            )
            curves.append(d[col].to_numpy(float))
    m = pd.DataFrame(metadata)
    if (
        not m.groupby("sample_id").preparation.nunique().eq(2).all()
        or not m.groupby("sample_id").site.nunique().eq(1).all()
    ):
        raise ValueError("Unpaired rock preparation")
    return [_block("rocks", curves, axis, m)]


def _lena(paths):
    spectra = []
    metadata = []
    axis = None
    tables = {p.name: p for p in paths}
    if len(paths) != len(tables) or len(tables) != 29:
        raise ValueError("Incomplete PANGAEA series")

    def table(member, **kwargs):
        with tables[member].open("rb") as f:
            for line in f:
                if line.strip() == b"*/":
                    break
            return _csv(f, sep="\t", **kwargs)

    plots = table("Runge-etal_2022_plot-details.tab")
    plots.columns = [
        "plot_id",
        "latitude",
        "longitude",
        "elevation",
        "event",
        "site",
        "n_reported",
        "start_time",
        "end_time",
        "air_temperature",
    ]
    for member in sorted(tables):
        if not member.endswith("_ind-hypersp.tab"):
            continue
        d = table(member, usecols=[1, 2, 3, 4, 5, 8]).rename(
            columns={"NOBS [#] (Meas_number)": "NOBS [#]"}
        )
        if d[["Site", "ROI", "Date/Time"]].nunique().max() != 1:
            raise ValueError("Multiple Lena sites in a single table")
        site = d.Site.iat[0]
        m = plots.loc[plots.site == site].iloc[0].to_dict()
        wide = d.pivot(index="NOBS [#]", columns="Lambda [nm]", values="Refl [%]")
        if len(wide) != m["n_reported"] or len(d) != wide.size:
            raise ValueError(f"{site}: incomplete measurement grid")
        if axis is not None and not np.array_equal(wide.columns, axis):
            raise ValueError("Lena wavelength mismatch")
        axis = wide.columns.to_numpy(float)
        spectra.append(wide.to_numpy(float))
        group = f"{m['latitude']:.6f}_{m['longitude']:.6f}"
        metadata.extend(
            dict(
                **m,
                roi=d.ROI.iat[0],
                date=d["Date/Time"].iat[0],
                measurement=k,
                observation_id=f"{site}_{k}",
                sample_id=group,
            )
            for k in wide.index
        )
    return [_block("reflectance", np.vstack(spectra), axis, pd.DataFrame(metadata))]


def _salinity(paths):
    from scipy.io import loadmat

    keys = ["COM", "COM_125mM", "ML1_125mM", "ML2_125mM"]
    data = loadmat(paths[0], variable_names=["Calx", *keys])
    rows = []
    for key in keys:
        line = key.split("_")[0]
        if data[key].ndim != 2 or data[key].dtype.kind != "f":
            raise ValueError("Invalid Raman matrix")
        ids = [f"{key}_{i + 1}" for i in range(len(data[key]))]
        rows.append(
            pd.DataFrame(
                {
                    "observation_id": ids,
                    "sample_id": key,
                    "genotype": line,
                    "treatment": "control" if key == "COM" else "125mM",
                    "matrix": key,
                }
            )
        )
    return [
        _block(
            "raman",
            np.vstack([data[k] for k in keys]),
            data["Calx"].ravel(),
            pd.concat(rows, ignore_index=True),
        )
    ]


def _trees(paths):
    elements, trees, filtered, angles, raw, parts = map(_csv, paths)
    result = []
    for name, d, m in [
        ("raw", raw, angles),
        ("filtered", filtered, angles),
        ("reflectance", parts, elements),
        ("transmittance", parts, elements),
    ]:
        if len(d) != len(m) or m.duplicated().any():
            raise ValueError("Unmatched measurement list")
        if "quantity" in m:
            keep = m.quantity.eq("R" if name == "reflectance" else "T")
            d, m = d.loc[keep], m.loc[keep]
        keys = [f"{name}_{j + 2}" for j in m.index]
        meta = m.merge(trees, on="tree_ID", how="left", validate="m:1")
        if meta.species.isna().any():
            raise ValueError("Unmapped tree")
        meta["observation_id"] = keys
        meta["sample_id"] = meta.tree_ID
        result.append(_block(name, d, d.columns.str.removeprefix("wl"), meta))
    return result


def _wheat(paths):
    bio, d, phenology, soil = [_csv(p, sep="\t", encoding="cp1252") for p in paths]
    m = d.iloc[:, :5].copy()
    for ref, source in [(bio, "bio"), (phenology, "phenology"), (soil, "soil")]:
        ref.columns = ref.columns.str.strip().str.replace("-", "_")
        ref = ref.rename(columns={"Observation_date": source + "_date"})
        m = m.merge(
            ref, on=d.columns[:4].tolist(), how="left", validate="1:1", indicator=True
        )
        if not m.pop("_merge").eq("both").all():
            raise ValueError("Missing ESU reference")
    m["observation_id"] = m.ESU_ID
    m["sample_id"] = m.ESU_ID
    m["unit_code"] = m.ESU_ID.str.split("_").str[1]
    return [_block("canopy", d.iloc[:, 5:], d.columns[5:].str.slice(1, -2), m)]
