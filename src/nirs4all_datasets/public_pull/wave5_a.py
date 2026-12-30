"""Soil libraries with explicit station, preparation and instrument keys."""

from __future__ import annotations

import re
import zipfile
from pathlib import Path

import numpy as np
import pandas as pd

Block = tuple[str, np.ndarray, np.ndarray, pd.DataFrame]


def _check(condition: bool, reason: str):
    if not condition:
        raise ValueError(reason)


def _block(name, x, axis, metadata, observation, group=None):
    x = np.asarray(x, float)
    axis = np.asarray(axis, float)
    m = metadata.reset_index(drop=True).copy()
    for key, v in (
        ("observation_id", observation),
        ("sample_id", observation if group is None else group),
    ):
        s = pd.Series(v).reset_index(drop=True)
        _check(len(s) == len(m) and not s.isna().any(), "missing identity")
        m[key] = s.astype(str)
    _check(
        m.observation_id.is_unique and x.shape == (len(m), len(axis)),
        "invalid dimensions or duplicate observation",
    )
    _check(
        np.isfinite(axis).all()
        and (np.all(np.diff(axis) > 0) or np.all(np.diff(axis) < 0)),
        "invalid grid",
    )
    _check(np.isfinite(x).any(axis=1).all(), "empty profile")
    return name, x, axis, m


def _austria(path) -> list[Block]:
    import openpyxl

    book = openpyxl.load_workbook(path, data_only=True, read_only=True)
    try:
        sheet = book["Dataset"]
        rows = iter(sheet.values)
        h = next(rows)
        _check(
            h[0] == "Sample_number" and h[24] == "Clay_in_suspension",
            "unexpected dataset",
        )
        meta: list[tuple] = []
        x = np.empty((sheet.max_row - 1, len(h) - 25))
        for row in rows:
            if not any(v is not None for v in row):
                continue
            x[len(meta)] = row[25:]
            meta.append(row[:25])
    finally:
        book.close()
    m = pd.DataFrame(meta, columns=h[:25])
    for k in m.columns[1:11]:
        m[k] = m[k].map(lambda v: None if pd.isna(v) else str(v))
    m["record_type"] = np.where(m.Experiment_number.isna(), "standard", "soil")
    _check(
        m.loc[m.record_type == "standard", list(h[11:25])].isna().all().all(),
        "unexpected standard label",
    )
    return [_block("nir", x[: len(m)], h[25:], m, m.Sample_number)]


def _brazil(path) -> list[Block]:
    # V002 stores dense numeric runs (>1 GiB uncompressed) after the owner code.
    # Stream complete XML rows. Missing or nonnumeric bands break the dense layout.
    import xml.etree.ElementTree as ET

    with zipfile.ZipFile(path) as book:
        _check(
            sum(z.file_size for z in book.infolist()) <= 1_650_000_000,
            "oversize workbook",
        )
        strings = [
            "".join(n.itertext())
            for n in ET.fromstring(book.read("xl/sharedStrings.xml"))
        ]
        attributes = pd.read_excel(
            path,
            sheet_name="BSSL_Soil_Attributes_Dataset",
            usecols="A:V",
            engine="openpyxl",
        )
        attributes["Lat"] = attributes.Lat.astype(str)
        attributes = attributes.set_index(
            "ID_Unique", drop=False, verify_integrity=True
        )
        blocks = []
        for n, name, availability in [
            (2, "visnir", "Vis_NIR_SWIR_availability"),
            (3, "mir", "MIR_availability"),
        ]:
            expected = attributes.index[attributes[availability] == "YES"]
            with book.open(f"xl/worksheets/sheet{n}.xml") as src:
                rows = _xml_rows(src)
                h = next(rows)
                axis = np.asarray(re.findall(rb"<v>([^<>]+)</v>", h)[2:], float)
                _check(
                    len(axis) > 1 and len(axis) <= 2200, "unexpected spectral header"
                )
                x = np.empty((len(expected), len(axis)))
                keys: list[int] = []
                for row in rows:
                    v = row.split(b"<v>")
                    _check(
                        len(v) == len(axis) + 3
                        and len(keys) < len(expected)
                        and row.count(b't="s"') == 1,
                        "sparse or nonnumeric spectral row",
                    )
                    key = int(v[1].split(b"<", 1)[0])
                    owner = strings[int(v[2].split(b"<", 1)[0])]
                    _check(attributes.at[key, "Owner_code"] == owner, "owner mismatch")
                    x[len(keys)] = [c.partition(b"<")[0] for c in v[3:]]
                    keys.append(key)
            _check(
                len(keys) == len(expected) and set(keys) == set(expected),
                "inconsistent availability",
            )
            m = attributes.loc[keys].reset_index(drop=True)
            blocks.append(
                _block(name, x, axis, m, name + "-" + m.ID_Unique.astype(str), keys)
            )
    return blocks


def _xml_rows(src):
    tail = b""
    while chunk := src.read(1024 * 1024):
        *rows, tail = (tail + chunk).split(b"</row>")
        _check(len(tail) < 2**21, "oversize worksheet row")
        yield from rows
    _check(b"</sheetData>" in tail, "truncated worksheet")


def _badong(paths) -> list[Block]:
    x, y = [
        pd.read_csv(p, sep=" ", index_col=0, float_precision="round_trip")
        for p in paths
    ]
    keys = ["ID_Lab", "ID_Field"]
    _check(
        all(t[k].notna().all() and t[k].is_unique for t in (x, y) for k in keys),
        "bad soil identifiers",
    )
    m = x[keys].merge(
        y, how="outer", on=keys, sort=False, validate="one_to_one", indicator=True
    )
    _check((m._merge == "both").all(), "unpaired field or lab ID")
    m = x[keys].merge(y, on=keys, validate="one_to_one", sort=False)
    m["spectrum_row"] = x.index
    return [_block("mir", x.iloc[:, 2:], x.columns[2:], m, m.ID_Field)]


def _island(path) -> list[Block]:
    import openpyxl

    wb = openpyxl.load_workbook(path, read_only=True, data_only=True)
    try:

        def table(sheet):
            cells = [r[0] for r in wb[sheet].values if r[0] is not None]
            records = []
            for cell in cells:
                if (
                    cell.startswith(";")
                    and sheet == "MIR"
                    and records
                    and len(records[-1]) > 32000
                ):
                    records[-1] += cell
                else:
                    records.append(cell)
            h = records[0].split(";")
            data = [s.split(";") for s in records[1:]]
            _check(all(len(r) == len(h) for r in data), "unexpected sheet width")
            frame = pd.DataFrame(data, columns=h)
            return frame.set_index("ID", verify_integrity=True)

        y = table("biochemical data")
        y[["Iso_N", "Iso_C"]] = y[["Iso_N", "Iso_C"]].astype(float)
        blocks = []
        for sheet in ("nir", "MIR"):
            t = table(sheet)
            _check(set(t.index) == set(y.index), "missing island soil")
            blocks.append(
                _block(
                    sheet.lower(),
                    t,
                    t.columns,
                    y.loc[t.index].reset_index(),
                    sheet.lower() + "-" + t.index,
                    t.index,
                )
            )
        return blocks
    finally:
        wb.close()


def _led(path) -> list[Block]:
    t = pd.read_csv(path, sep=";", float_precision="round_trip")
    axis = []
    for label in t.columns[5:]:
        match = re.fullmatch(r"R_(\d+)nm \[%\]", label)
        if match is None:
            raise ValueError("Invalid LED wavelength header")
        axis.append(int(match.group(1)))
    m = t.iloc[:, :5].copy()
    m.columns = ["No", "soil_type", "dish", "particle_size_mm", "moisture_pct"]
    return [
        _block(
            "led", t.iloc[:, 5:], axis, m, m.No, m.soil_type + "-" + m.dish.astype(str)
        )
    ]


def _probe(paths) -> list[Block]:
    names = {
        "Field Spec": "field_spec",
        "Spectral Evolution PSR 3500": "psr",
        "LabSpec": "labspec",
        "Spectral evolution RS5400": "rs5400_cnr",
        "ASD Fieldspec": "asd",
        "ASD Fieldspec 3": "asd3",
        "FieldSpec Pro FR": "pro_fr",
        "Quality spec trek": "trek",
        "Spectral Evolution RS5400": "rs5400_um",
    }
    blocks = []
    previous = None
    for stage, p in zip(("epo", "iss", "dt"), paths[:3], strict=True):
        t = pd.read_csv(
            p,
            sep=";",
            decimal=",",
            low_memory=False,
            float_precision="round_trip",
            dtype={"ID": str},
        )
        m = t.iloc[:, :21].copy()
        for k in list(m)[10:]:
            if k != "TOC_method":
                m[k] = pd.to_numeric(
                    m[k].astype(str).str.replace(",", ".", regex=False)
                )
        keys = ["ID", "Partner", "Instrument", "Pretreatment", "Scantype"]
        refs = m.set_index(keys, verify_integrity=True)[
            ["TOC", "Nitrogen", "Sand", "Silt", "Clay", "Moisture"]
        ].sort_index()
        if previous is not None:
            pd.testing.assert_frame_equal(previous, refs, check_dtype=False)
        previous = refs
        m["source_row"] = np.arange(len(m)) + 2
        for instrument, g in m.groupby("Instrument", sort=True, dropna=False):
            name = stage + "_" + names[instrument]
            obs = (
                name + "-" + g.Partner + "-" + g.ID + "-" + g.Pretreatment.fillna("NA")
            )
            blocks.append(
                _block(name, t.iloc[g.index, 21:], t.columns[21:], g, obs, g.ID)
            )
    return blocks


def _plastics(paths) -> list[Block]:
    blocks = []
    for view, p in zip(("nir_pp", "nir_pe", "atr_pe", "atr_pp"), paths, strict=True):
        t = pd.read_csv(p, float_precision="round_trip")
        _check(t.columns[0] == "Unnamed: 0", "unexpected level column")
        m = pd.DataFrame(
            {
                "polymer_series": view[-2:].upper(),
                "source_level": t.iloc[:, 0],
                "source_row": np.arange(len(t)) + 2,
            }
        )
        # Conservative treatment groups. There is no specimen key across techniques.
        group = view + "-" + m.source_level.astype(str)
        group = group.mask(m.source_level == 0, "control")
        blocks.append(
            _block(
                view,
                t.iloc[:, 1:],
                t.columns[1:],
                m,
                view + "-" + m.source_row.astype(str),
                group,
            )
        )
    return blocks


def read(paths: list[Path], layout: str) -> list[Block]:
    """Return native spectral views for one pinned soil release."""
    p = paths[0]
    if layout == "austrian_soils":
        return _austria(p)
    if layout == "bssl_v002":
        return _brazil(p)
    if layout == "badong_soils":
        return _badong(paths)
    if layout == "cinzas_isotopes":
        return _island(p)
    if layout == "led_soils":
        return _led(p)
    if layout == "probefield":
        return _probe(paths)
    if layout == "soil_microplastics":
        return _plastics(paths)
    if layout == "hsdos":
        t = pd.read_csv(p, float_precision="round_trip")
        m = t.iloc[:, :15].copy()
        m["profile_key"] = m.SAMPLE_TDR_ID.str.rsplit("/", n=1).str[0]
        return [
            _block(
                "visnir",
                t.iloc[:, 15:],
                [int(k.removeprefix("SPC.")) for k in t.columns[15:]],
                m,
                m.SAMPLE_TDR_ID,
            )
        ]
    raise ValueError("unknown soil layout")
