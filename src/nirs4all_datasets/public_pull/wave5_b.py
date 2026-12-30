"""Plant and dairy observations with native grouping and measurement times."""

from __future__ import annotations

import io
import json
import sqlite3
import zipfile
from contextlib import closing
from pathlib import Path, PurePosixPath

import numpy as np
import pandas as pd

Block = tuple[str, np.ndarray, np.ndarray, pd.DataFrame]


def _check(test, reason):
    if not test:
        raise ValueError(reason)


def _view(name, x, a, m, keys, groups):
    m = m.reset_index(drop=True).copy()
    for col, v in (("observation_id", keys), ("sample_id", groups)):
        s = pd.Series(v).reset_index(drop=True)
        _check(len(s) == len(m) and not s.isna().any(), "missing observation identity")
        m[col] = s.astype(str)
    a = np.array(a, float)
    x = np.asarray(x, float)
    _check(
        x.shape == (len(m), len(a)) and m.observation_id.is_unique,
        "bad dimensions or duplicate records",
    )
    _check(
        np.isfinite(a).all() and (np.all(np.diff(a) > 0) or np.all(np.diff(a) < 0)),
        "non-monotone axis",
    )
    _check(np.isfinite(x).any(axis=1).all(), "empty spectrum")
    return name, x, a, m


def _cane(paths) -> list[Block]:
    labels = pd.read_csv(
        paths[9], sep=";", na_values=["NA "], float_precision="round_trip"
    ).set_index("Sample", verify_integrity=True)
    _check(list(labels) == ["TS", "CP", "ADF", "IVOMD"], "unexpected analytes")
    blocks = []
    for index, name in (
        (0, "labspec"),
        (1, "nirscan"),
        (3, "scio"),
        (4, "tellspec"),
        (5, "micro1700_r3"),
        (6, "micro1700_r2"),
        (7, "micro1700_r1"),
        (10, "micro2200"),
        (11, "nirone"),
        (12, "f750"),
    ):
        t = pd.read_csv(paths[index], sep=";", float_precision="round_trip")
        t.columns = t.columns.str.strip()
        t = t.set_index("Sample", verify_integrity=True)
        _check(set(labels.index) == set(t.index), "mismatched sugarcane samples")
        m = labels.loc[t.index].reset_index()
        m["instrument_view"] = name
        blocks.append(
            _view(name, t, t.columns, m, name + "-" + m.Sample.astype(str), m.Sample)
        )
    return blocks


def _wheat(path) -> list[Block]:
    t = pd.read_excel(path, header=None)
    _check(t.iat[1, 0] == "Log#" and t.iat[3, 0] == "Wvl", "unknown wheat layout")
    m = t.iloc[1:4, 1:].T.copy()
    m.columns = ["log_number", "field_block", "reading"]
    m["log_number"] = pd.to_numeric(m.log_number)
    m["treatment"] = m.reading.str.rsplit("_", n=1).str[0]
    m["campaign"] = t.iat[0, 0]
    return [
        _view(
            "leaf",
            t.iloc[4:, 1:].T,
            t.iloc[4:, 0],
            m,
            m.log_number,
            m.treatment + "-" + m.field_block,
        )
    ]


def _safe(z, limit):
    files = z.infolist()
    _check(
        len(files) < 4000 and sum(m.file_size for m in files) <= limit,
        "archive budget exceeded",
    )
    _check(len({m.filename for m in files}) == len(files), "duplicate member")
    for entry in files:
        p = PurePosixPath(entry.filename)
        _check(
            not p.is_absolute()
            and ".." not in p.parts
            and "\\" not in entry.filename
            and ":" not in entry.filename,
            "unsafe member",
        )


def _potato(path) -> list[Block]:
    with zipfile.ZipFile(path) as z:
        _safe(z, 80_000_000)
        root = "potato_vnir_swir_pnn_2024/"

        def metadata(file):
            return pd.read_csv(
                z.open(root + "metadata/" + file + ".csv"), float_precision="round_trip"
            )

        y = metadata("plot_metadata").merge(
            metadata("pnn_data_cleaned"),
            how="outer",
            on=["plot_id", "plot_num"],
            validate="one_to_one",
            indicator=True,
        )
        _check(
            (y.pop("_merge") == "both").all() and y.plot_id.is_unique, "ambiguous plots"
        )
        blocks = []
        for view in ("field_canopy", "lab_fresh_leaf", "lab_powder"):
            base = root + "plot_level_averaged_spectra/" + view + "/"
            _check(
                {p for p in z.namelist() if p.startswith(base)}
                == {base + k + ".csv" for k in y.plot_id},
                "missing or duplicate plot",
            )
            x: list[np.ndarray] = []
            for plot in y.plot_id:
                f = pd.read_csv(
                    z.open(base + plot + ".csv"),
                    header=None,
                    float_precision="round_trip",
                )
                if not x:
                    a = f[2].to_numpy()
                _check(
                    np.array_equal(a, f[2])
                    and np.array_equal(f[1], np.arange(len(a)) + 1),
                    "bad plot grid",
                )
                x.append(f[3].to_numpy())
            m = y.assign(sample_type=view)
            blocks.append(_view(view, x, a, m, view + "-" + m.plot_id, m.plot_id))
        return blocks


def _apple(paths) -> list[Block]:
    from nirs4all_formats import open_bytes

    log = pd.read_excel(paths[0], sheet_name="Final")
    log["scan"] = pd.to_numeric(log["Index.scan"], errors="coerce")
    valid = log[
        log.scan.notna() & log.TreeID.notna() & log.LeafID.notna() & log.Error.eq(False)
    ].copy()
    valid["scan"] = valid.scan.astype(int)
    valid["TreeID"] = valid.TreeID.astype(int)
    valid["Date"] = valid.Date.dt.strftime("%Y-%m-%d")
    valid["Time"] = valid.Time.astype(str)
    valid = valid.drop(columns="Index.scan").set_index(
        ["Date", "scan"], verify_integrity=True
    )
    x: list[np.ndarray] = []
    rows = []
    with zipfile.ZipFile(paths[1]) as z:
        _safe(z, 110_000_000)
        (pressure_file,) = [
            n
            for n in z.namelist()
            if n.endswith("/Physiological Data/tXc_Scholander2.xlsx")
        ]
        pressure = pd.read_excel(io.BytesIO(z.read(pressure_file)))
        pressure = pressure[pressure.timing == "midday"].rename(
            columns={
                "tree": "TreeID",
                "date": "Date",
                "trt": "Treatment",
                "chamber": "Chamber",
            }
        )
        pressure["Date"] = pressure.Date.dt.strftime("%Y-%m-%d")
        for k in sorted(z.namelist()):
            if not k.endswith(".sed"):
                continue
            p = PurePosixPath(k)
            scan = int(p.stem.split("_")[-1])
            payload = z.read(k)
            raw = payload.partition(b"Data:")[0].decode("latin1")
            header = dict(
                line.split(": ", 1) for line in raw.splitlines() if ": " in line
            )
            date = (
                pd.to_datetime(header["Date"].split(",")[-1], format="%m/%d/%Y")
                .date()
                .isoformat()
            )
            if (date, scan) not in valid.index:
                continue
            (record,) = open_bytes(p.name, payload)
            (signal,) = record["signals"].values()
            _check(
                signal["unit"] == "%" and signal["signal_type"] == "reflectance",
                "unexpected SED signal",
            )
            if not x:
                axis = signal["axis"]["values"]
            _check(axis == signal["axis"]["values"], "mismatched SED grid")
            x.append(signal["values"])
            rows.append(
                {
                    "Date": date,
                    "scan": scan,
                    "sed_time": header["Time"].split(",")[-1],
                    "file": p.name,
                    "foreoptic": header["Foreoptic"],
                    "instrument": header["Instrument"],
                    "integration": header["Integration"],
                    "averages": header["Averages"],
                }
            )
    m = pd.DataFrame(rows).merge(
        valid.reset_index(), on=["Date", "scan"], validate="one_to_one", sort=False
    )
    m = m.merge(
        pressure,
        on=["Date", "TreeID", "Treatment", "Chamber"],
        how="left",
        validate="many_to_one",
        sort=False,
    )
    m["offset_minutes"] = (
        pd.to_timedelta(m.sed_time).dt.total_seconds() / 60 - m.hour * 60 - m.minute
    )
    return [_view("leaf", x, axis, m, m.Date + "-" + m.scan.astype(str), m.TreeID)]


def _vine(path) -> list[Block]:
    t = pd.read_excel(path, decimal=",")
    m = t.iloc[:, :4].copy()
    m["sheet_row"] = np.arange(len(m)) + 2
    axis = [float(k.replace(",", ".")) for k in t.columns[4:]]
    return [_view("leaf", t.iloc[:, 4:], axis, m, m.sheet_row, m.sheet_row)]


def _peat(paths) -> list[Block]:
    result = []
    for path, table, views in zip(
        paths[2:],
        (
            "hyplant_asd_updated_speclib",
            "asd_gnss_filtered_final_grouped_perday",
            "enmap_speclib",
        ),
        (("hyplant", "asd"), ("plot", "species"), ("enmap",)),
        strict=True,
    ):
        with closing(
            sqlite3.connect(path.resolve().as_uri() + "?mode=ro&immutable=1", uri=True)
        ) as db:
            db.execute("PRAGMA trusted_schema=OFF")
            df = pd.read_sql_query(f'SELECT * FROM "{table}" ORDER BY fid', db)
        df["geometry_hex"] = df.pop("geom").map(lambda b: b.hex() if b else None)
        df["id"] = df.id.astype(str)
        df["Date"] = df.Date.astype(str)
        if "profiles_sd" in df:
            df = df.drop(columns="profiles_sd")
        if "measurement_id" in df:
            _check(
                df.groupby("measurement_id").sensor.nunique().eq(2).all()
                and not df.duplicated(["measurement_id", "sensor"]).any(),
                "ambiguous HyPlant pairs",
            )
        for view in views:
            if "measurement_id" in df:
                t = df[df.sensor.str.lower() == view].copy()
                keys = "flight-" + t.measurement_id
            elif view == "enmap":
                t = df.copy()
                keys = "enmap-" + t.pixel.astype(str)
            else:
                selected = df.species.str.fullmatch(r"N\d+")
                t = df[selected if view == "plot" else ~selected].copy()
                keys = "plot-" + t.species if view == "plot" else "mean-" + t.id
            if view == "plot":
                surveys = {}
                for month, csv in zip(("2023-06", "2023-09"), paths[:2], strict=True):
                    coverage = pd.read_csv(csv, index_col=0).set_index(
                        "X", verify_integrity=True
                    )
                    _check(
                        coverage.ge(0).all().all() and coverage.le(100).all().all(),
                        "invalid species cover",
                    )
                    for label, record in coverage.iterrows():
                        surveys[month, label] = record.to_json(force_ascii=False)
                t["survey_cover_pct"] = [
                    surveys[date[:7], label]
                    for date, label in zip(t.Date, t.species, strict=True)
                ]
            values = t.pop("profiles_refl").map(json.loads)
            a = values.iloc[0]["x"]
            _check(
                all(
                    r["x"] == a
                    and r["xUnit"] == "Nanometers"
                    and r["bbl"] == [1] * len(a)
                    for r in values
                ),
                "heterogeneous grids or bad bands",
            )
            result.append(
                _view(view, [r["y"] for r in values], a, t, view + "-" + t.id, keys)
            )
    return result


def _tomato(paths) -> list[Block]:
    t = pd.read_csv(paths[1], sep="\t", decimal=",", float_precision="round_trip")
    m = t.iloc[:, :6].copy()
    m.columns = ["date", "clock", "round_order", "tray", "plant", "position"]
    groups = pd.read_csv(
        paths[0], sep="\t", usecols=["Plant ID", "Tray ID", "Position"]
    ).drop_duplicates()
    groups.columns = ["fluorescence_tray", "plant", "position"]
    m = m.merge(
        groups, on=["plant", "position"], how="left", validate="many_to_one", sort=False
    )
    _check(
        (m.tray.str[-2:] == m.fluorescence_tray.str[-2:]).all(),
        "incompatible tomato tray assignments",
    )
    keys = m.plant + "-" + m.date + "-" + m.round_order.astype(str)
    return [
        _view(
            "canopy",
            t.iloc[:, 6:],
            [k.replace(",", ".") for k in t.columns[6:]],
            m,
            keys,
            m.plant,
        )
    ]


def _milk(paths) -> list[Block]:
    y = pd.read_excel(paths[0])
    y.columns = [
        "experiment",
        "animal",
        "breed",
        "production",
        "animal_type",
        "calving",
        "parity",
        "date",
        "CH4",
    ]
    t = pd.read_excel(paths[1])
    m = t.iloc[:, :2].copy()
    m.columns = ["animal", "date"]
    _check(not m.duplicated().any(), "ambiguous milk records")
    # Frizzarin et al. (2026), Target Trait Quantification. Reject ambiguous
    # lactations and experimental codes, retaining all original milk observations.
    visit_groups = dict(tuple(y.groupby("animal")))
    labels = []
    for animal, day in m.itertuples(index=False, name=None):
        visits = visit_groups[animal]
        within = visits[(visits.date - day).abs() <= pd.Timedelta(days=5)]
        info = {
            "n_visits": len(within),
            "n_ch4": within.CH4.count(),
            "n_experiments": within.experiment.nunique(),
        }
        valid = within[["experiment", "parity", "calving"]].drop_duplicates()
        if len(valid) == 1 and valid.notna().all().all():
            row = valid.iloc[0]
            info.update(
                experiment=row.experiment,
                parity=row.parity,
                calving=row.calving.date().isoformat(),
                days_since_calving=(day - row.calving).days,
            )
            if info["n_ch4"] >= 10:
                info["ch4_window_mean"] = within.CH4.mean()
        labels.append(info)
    m = pd.concat([m, pd.DataFrame(labels)], axis=1)
    m["date"] = m.date.dt.strftime("%Y-%m-%d")
    return [
        _view(
            "mir",
            t.iloc[:, 2:],
            [int(k.removeprefix("...")) for k in t.columns[2:]],
            m,
            m.animal + "-" + m.date,
            m.animal,
        )
    ]


def read(paths: list[Path], layout: str) -> list[Block]:
    """Read a pinned agricultural dataset and its observed record keys."""
    if layout == "sugarcane_instruments":
        return _cane(paths)
    if layout == "wheat_nutrients":
        return _wheat(paths[1])
    if layout == "potato_manitoba":
        return _potato(paths[0])
    if layout == "apple_bolzano":
        return _apple(paths)
    if layout == "vine_irrigation":
        return _vine(paths[0])
    if layout == "rewetspecs":
        return _peat(paths)
    if layout == "tomato_drought":
        return _tomato(paths)
    if layout == "milk_greenfeed":
        return _milk(paths)
    raise ValueError("unknown agricultural layout")
