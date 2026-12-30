"""Versioned spectral tables with explicit source keys and native measurement axes.

Typed readers are needed for paired worksheets, linked dictionaries, censored
references, preambles, transposed tables and separately published sample logs.
Never transform a signal or manufacture a sample key from row order.
"""

from __future__ import annotations

import hashlib
import io
import json
import re
from functools import cache
from pathlib import Path
from zipfile import ZipFile

import numpy as np
import openpyxl
import pandas as pd

from nirs4all_datasets.public_pull.common import PullContext


@cache
def recipes():
    return json.loads(Path(__file__).with_name("measured.json").read_text(encoding="utf-8"))


def supports(dataset_id: str) -> bool:
    return dataset_id in recipes()


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def key_join(left, right, key, many=False):
    for frame in (left, right):
        require(not frame[key].isna().any().any(), "missing source key")
    require(set(map(tuple, left[key].values)) == set(map(tuple, right[key].values)), "unmatched key")
    return left.merge(right, on=key, how="left", sort=False, validate="m:1" if many else "1:1")


def table(p, **kwargs):
    return pd.read_csv(p, dtype=str, na_filter=False, encoding="utf-8-sig", **kwargs)


def spectrum(data, start, end=None, prefix=""):
    channels = data.iloc[:, start:end]
    grid = np.array([float(str(c).removeprefix(prefix).replace(",", ".")) for c in channels], float)
    require(np.isfinite(grid).all() and (np.all(np.diff(grid) > 0) or np.all(np.diff(grid) < 0)), "invalid axis")
    x = channels.replace("", np.nan).to_numpy(dtype=float)
    require(not np.isinf(x).any(), "infinite signal")
    return x, grid


def keyed(data, key, physical=True):
    label = data[key].astype(str)
    require(label.is_unique and label.str.strip().ne("").all(), "invalid observation key")
    data.insert(0, "observation_id", label)
    if physical:
        data.insert(1, "sample_id", label)
    return data


def butter(paths, spec):
    sheets = pd.read_excel(paths[0], sheet_name=None, engine="openpyxl")
    ref = sheets.pop("Chemichal")
    require(len(sheets) == 4 and ref.shape == (99, 33), "unexpected chemistry")
    analysis = ref.rename(columns=spec["labels"])
    result = []
    for name, data in sheets.items():
        labels = key_join(data[["ID"]], analysis, ["ID"])
        result.append((name, *spectrum(data, 1), keyed(labels, "ID")))
    return result


def wheat(paths, spec):
    result = []
    previous = None
    for p in paths:
        book = openpyxl.load_workbook(p, read_only=True, data_only=True, keep_links=False)
        try:
            records = book.active.iter_rows()
            grid = np.asarray([c.value for c in next(records)[5:]], float)
            fields = []
            x = []
            for row in records:
                fields.append([str(c.value) for c in row[:5]] + [str(row[0].fill.fgColor.value == "FFFF0000")])
                x.append([c.value for c in row[5:]])
        finally:
            book.close()
        m = pd.DataFrame(fields, columns=["lot", "year", "country", "don_raw", "total_don_raw", "source_outlier"])
        for col in ("don", "total_don"):
            censored = m[col + "_raw"].eq("<3.9")
            m[col] = m[col + "_raw"].mask(censored).astype(float)
            m[col + "_censored"] = censored.astype(str)
        keyed(m, "lot")
        current = m.set_index("lot").sort_index()
        require(previous is None or previous.equals(current), "inconsistent paired reference")
        previous = current
        result.append((p.stem[5:], np.array(x, float), grid, m))
    return result


def cereals(paths, spec):
    result = []
    with ZipFile(paths[0]) as z:
        for index, name in enumerate(n for n in z.namelist() if n.endswith(".csv")):
            companion = name.removesuffix(".csv").removesuffix("_v2") + "_metadata.xlsx"
            dictionary = pd.read_excel(io.BytesIO(z.read(companion)), header=None, na_filter=False)
            cfg = {str(row[0]).strip(): str(row[1]).strip() for row in dictionary.values}
            d = table(z.open(name))
            require(d.ID.is_unique and d.ID.ne("").all(), "nonunique cereal ID")
            m = d.iloc[:, :8].copy()
            m["member"] = name
            m["preparation"] = spec["preparations"][index]
            m["reading"] = str(index + 1) + ":" + m.ID
            for col in ("Moisture", "Protein"):
                values = m.pop(col)
                field = col.lower()
                m[field + "_raw"] = values
                unit = cfg["Units for " + col]
                method = cfg["Reference Method " + col]
                m[field + "_unit"] = unit
                m[field + "_method"] = method
                if unit.startswith("Not available"):
                    require(values.astype(float).eq(0).all() and not method, "unexpected reference")
                else:
                    require(unit.startswith("%") and method, "missing reference method")
                    if "NIR XDS" not in method:
                        m[field] = values.astype(float).replace(0, np.nan)
            m["moisture_basis"] = cfg.get("Reference for moisture", "")
            result.append((name, *spectrum(d, 8), keyed(m, "reading", False)))
    return result


def mango(paths, spec):
    result = []
    for p in sorted(paths, key=lambda p: p.name):
        v3 = p.name.endswith("v3.csv")
        d = table(p)
        n = 9 if v3 else 18
        m = d.iloc[:, :n].copy()
        x, a = spectrum(d, n)
        del d
        if v3:
            m = m.add_prefix("legacy_")
            m["dry_matter"] = m.legacy_DM.astype(float)
            m["reading"] = "v3:" + pd.Series(np.arange(len(m)) + 2).astype(str)
        else:
            m["dry_matter"] = m.dry_matter.astype(float)
            m["reading"] = "v4:" + m.spectra_no
        result.append((p.stem, x, a, m))

    # Rounding narrows candidates only. Compare full-precision signal and reference.
    def keys(x):
        return [hashlib.sha256(r).digest() for r in np.ascontiguousarray(x.round(12) + 0, dtype="<f8")]

    _, x, a, m = result[0]
    _, y, b, n = result[1]
    require(np.array_equal(a, b) and (len(x), len(y)) == (12011, 85401), "mango version")
    pos = {k: j for j, k in enumerate(keys(y))}
    ix = [pos[k] for k in keys(x)]
    require(len(pos) == len(y) and len(set(ix)) == len(x) and np.allclose(x, y[ix], rtol=0, atol=2e-16), "mango inclusion")
    aligned = n.iloc[ix].reset_index(drop=True)
    require(m.dry_matter.equals(aligned.dry_matter) and aligned.instrument.eq("15006").all(), "mango linkage")
    for col in ["reference_no", "instrument", "spectra_no"]:
        m[col] = aligned[col]
    for _, _, _, data in result:
        keyed(data, "reading", False)
    return result


def pears(paths, spec):
    pieces = []
    for p in sorted(paths, key=lambda p: p.name, reverse=True):
        d = table(p)
        d["split_original"] = p.stem.removeprefix("data_")
        pieces.append(d)
    require(pieces[0].columns.equals(pieces[1].columns), "different pear grids")
    data = pd.concat(pieces, ignore_index=True)
    m = data.iloc[:, [0, -2, -1]].copy()
    m.columns = ["measurement", "brix", "split_original"]
    m["brix"] = m.brix.astype(float)
    return [("Rocha", *spectrum(data, 1, -2), keyed(m, "measurement", False))]


def foods(paths, spec):
    p = paths[0]
    d = table(p, sep=";")
    if p.name == "DATASET.csv":
        m = d.iloc[:, :3].copy()
        m.columns = ["tray_index", "cultivar", "sugar"]
        m["sugar"] = m.sugar.astype(float)
        return [("Tray means", *spectrum(d, 3, prefix="x."), keyed(m, "tray_index", False))]
    if p.name == "raman-oils-raw.csv":
        m = d.iloc[:, :9].copy()
        m.columns = ["date", "obs_day", "replicate", "evoo_raw", "sunflower_raw", "integration_ms", "scans", "power_mw", "series_type"]
        m["evoo"] = m.evoo_raw.str.removesuffix("%").astype(float)
        start = m.obs_day.astype(int) - m.replicate.str[1:].astype(int) + 1
        group = m.date + ":" + start.astype(str)
        ok = m.groupby(group).replicate.transform("nunique").eq(5) & m.groupby(group).replicate.transform("size").eq(5)
        m["mixture_group"] = group.where(ok.groupby(m.date).transform("all"))
        require(m.mixture_group.isna().sum() == 30, "oil grouping")
        m["reading"] = m.date + ":" + m.obs_day
        return [("Raman", *spectrum(d, 9), keyed(m, "reading", False))]
    transposed = d.set_index(d.columns[0]).T
    m = pd.DataFrame({"column_code": transposed.index})
    require(m.column_code.str.startswith("Wil_").sum() == 7, "willow code count")
    return [("Honey", *spectrum(transposed, 0), keyed(m, "column_code", False))]


def broiler(paths, spec):
    with ZipFile(paths[0]) as z:

        def read(name):
            return table(z.open("Mendeley_Data_dataset/" + name + ".csv"))

        d = read("spectra/sample_spectra")
        s = read("metadata/samples")
        log = read("metadata/row_log")
    scans = log.loc[log.status.eq("analysed")].copy()
    require(len(scans) == 9300 and len(log) == 9482 and not log.duplicated(["file", "file_row"]).any(), "scan log")
    scans["sample"] = scans["sample"].astype(float).astype(int).astype(str)
    scans["rank"] = scans.scan_in_sample.astype(float).astype(int)
    scans["file_row"] = scans.file_row.astype(int)
    require(not scans.duplicated(["sample", "rank"]).any() and scans["rank"].between(1, 12).all(), "scan rank")
    stats = scans.groupby(["sample", "state", "tissue", "file"], as_index=False).agg(
        start=("file_row", "min"), end=("file_row", "max"), count=("rank", "size")
    )
    m = key_join(d.iloc[:, :3], s, ["sample", "state", "tissue"])
    m = key_join(m, stats, ["sample", "state", "tissue", "file"])
    require(
        len(m) == 775
        and m["count"].eq(12).all()
        and m.start.eq(m.first_file_row.astype(int)).all()
        and m.end.eq(m.last_file_row.astype(int)).all(),
        "scan bounds",
    )
    require(
        set(m.state) == {"FC", "FT"}
        and set(m.tissue) == {"Breast", "Thigh", "Drumstick", "Liver"}
        and m["set"].astype(int).between(1, 20).all()
        and m.position_in_set.astype(int).between(1, 5).all(),
        "broiler storage states, tissues or bird groups",
    )
    m["bird_id"] = m["set"] + ":" + m.position_in_set
    require(
        m.bird_id.nunique() == 100 and not m.duplicated(["bird_id", "state", "tissue"]).any(),
        "broiler bird and portion IDs",
    )
    return [("Published sample means", *spectrum(d, 3), keyed(m.drop(columns=["start", "end"]), "sample"))]


def vegetation(paths, spec):
    result = []
    for p in paths:
        if p.suffix.lower() == ".xlsx":
            if p.name == "Data.xlsx":
                d = pd.read_excel(p)
                m = d[["Category"]].copy()
                m["record"] = np.arange(len(m)) + 2
                result.append(("Channels", *spectrum(d, 1), keyed(m, "record", False)))
            else:
                d = pd.read_excel(p, sheet_name="Spectra").dropna(how="all").reset_index(drop=True)
                stands = pd.read_excel(p, sheet_name="Stand_characteristics", header=1).dropna(how="all").iloc[:, :16]
                keys = d.iloc[:, :2].astype(int).astype(str)
                stands["Stand nr"] = stands["Stand nr"].astype(int).astype(str)
                m = key_join(keys, stands, ["Stand nr"], many=True)
                m["position_key"] = m["Stand nr"] + ":" + m.Position
                result.append(("Understory", *spectrum(d, 2, prefix="WL"), keyed(m, "position_key")))
        elif p.name.startswith("spectra_"):
            d = table(p, skiprows=2)
            result.append((p.stem, *spectrum(d, 1, prefix="wl"), keyed(d.iloc[:, :1].rename(columns={"sample_ID": "leaf"}), "leaf")))
        elif p.name.endswith("_spectral_measurements.csv"):
            d = table(p)
            m = d.iloc[:, :4].rename(columns={"sample_ID": "segment"})
            m["measurement_key"] = p.stem + ":" + m.tree_ID + ":" + m.segment + ":" + m.measurement_ID
            result.append((p.stem, *spectrum(d, 4, prefix="wl"), keyed(m, "measurement_key", False)))
        else:
            d = table(p)
            m = d.iloc[:, :1].copy()
            m.columns = ["taxon"]
            result.append(("Species means", *spectrum(d, 1), keyed(m, "taxon", False)))
    return result


READERS = {
    "butter": butter,
    "wheat": wheat,
    "cereals": cereals,
    "mango": mango,
    "pears": pears,
    "foods": foods,
    "vegetation": vegetation,
    "broiler": broiler,
}


def combine(blocks):
    frames = []
    for _, x, a, m in blocks:
        require(x.shape == (len(m), len(a)) and m.observation_id.is_unique, "invalid dimensions or keys")
        frames.append(m)
    labels = pd.concat(frames, ignore_index=True).drop_duplicates(ignore_index=True)
    require(labels.observation_id.is_unique, "conflicting metadata for repeated keys")
    return labels


def write_leaf(blocks, descriptor, leaf):
    meta = combine(blocks)
    targets = [v.name for v in descriptor.targets]
    if targets:
        meta[["observation_id", *targets]].to_csv(leaf / "Y.csv", sep=";", index=False)
    meta.drop(columns=targets).to_csv(leaf / "M.csv", sep=";", index=False)
    for src, (name, x, a, m) in zip(descriptor.sources, blocks, strict=True):
        require((name, *x.shape) == (src.name, src.n_observations, src.n_variables), "source or version mismatch")
        df = pd.DataFrame(x, columns=[str(float(v)) for v in a])
        df.insert(0, "observation_id", m.observation_id.to_numpy())
        df.to_csv(leaf / (src.source_id + ".csv"), sep=";", index=False)
    return leaf


def read_blocks(slug, paths, spec):
    """Use only the original files for X, then verify auxiliary response tables."""
    group = spec.get("responses")
    if group is None:
        return READERS[spec["reader"]](paths, spec)
    from importlib import import_module

    require(group in {"mix", "food", "eco", "raman"}, "Invalid reference reader")
    inputs = spec.get("original_file_count", len(paths))
    require(0 < inputs <= len(paths), "Original source count")
    source = READERS[spec["reader"]](paths[:inputs], spec)
    recover = import_module(".recover_" + group, __package__).recover
    out = recover(slug, paths, source)
    if slug == "coffee_silverskin_atr":
        from .recover_silverskin import update

        out = update(paths, out)
    for (name, x, a, frame), (key, matrix, axis, labels) in zip(source, out, strict=True):
        require(key == name and matrix is x and axis is a, "Changed spectral block")
        for field in ("observation_id", "sample_id"):
            require((field in frame) == (field in labels) and
                    (field not in frame or frame[field].equals(labels[field])), "Changed identities")
        require(set(frame).issubset(labels), "Lost source metadata")
    if slug == "baltic_bark_reflectance":
        from .read_bark_v2 import read_blocks as read_stems

        (stems,) = read_stems(paths[inputs:])
        _, means, grid, taxa = out[0]
        _, observations, tree_grid, labels = stems
        grouped = pd.DataFrame(observations).groupby(labels.taxon).mean()
        require(np.array_equal(grid, tree_grid) and set(grouped.index) == set(taxa.taxon)
                and np.allclose(grouped.loc[taxa.taxon], means, atol=1e-12, rtol=0),
                "Inconsistent stem collections across releases")
        out.append(stems)
    return out


def originals(descriptor, context: PullContext):
    spec = recipes()[descriptor.id]
    files = spec["files"]
    require([f["sha256"] for f in files] == descriptor.provenance.raw_sha256, "origin version mismatch")
    if spec["reader"] in {"wave5", "priority"} and any(f["size"] > 500_000_000 for f in files):
        context.timeout = max(context.timeout, 1800)
    context.warn_volume(sum(f["size"] for f in files))
    return [context.download(**f) for f in files]


def build(descriptor, context: PullContext):
    spec = recipes()[descriptor.id]
    paths = originals(descriptor, context)
    return write_leaf(read_blocks(descriptor.id, paths, spec), descriptor, context.leaf)


def _formula_labels(labels):
    records = re.findall(r"^(([ABNQ])-([123])-(OFF|ON) LINE)[ \t]+([0-9]+)[ \t]*$", labels, re.M)
    codes = {label: (code, brand, stage, channel.lower() + "line") for code, brand, stage, channel, label in records}
    require(
        len(records) == 24 and set(codes) == set(map(str, range(24))) and len({code for code, _, _, _, _ in records}) == 24,
        "formula label dictionary",
    )
    return codes


def single_tables(paths, spec):
    name = spec["layout"]
    if name == "maize":
        d = table(paths[0])
        m = d.iloc[:, :3].copy()
        require(m["sample"].is_unique and len(m) == 259, "maize samples")
        return [("Ground maize", *spectrum(d, 3), keyed(m, "sample"))]
    if name == "coffee":
        d = pd.read_excel(paths[0])
        m = d.iloc[:, :7].copy()
        m["reading"] = "LOT_" + m["Coffee Lot ID"].astype(str).str.zfill(3) + "_" + m["Processing stage"]
        require(m.groupby("Coffee Lot ID")["Processing stage"].nunique().eq(2).all() and len(m) == 100, "coffee pairs")
        return [("Raw", *spectrum(d, 7), keyed(m, "reading", False))]
    if name == "cheese":
        d = pd.read_excel(paths[0], sheet_name="Sheet1")
        require(d.shape == (192, 1752) and d.columns[-1] == "Class" and set(d.Class) == {0, 1}, "cheese profiles or manufacturer codes")
        m = d[["Class"]].astype(str)
        m["reading"] = "row:" + pd.Series(np.arange(len(m)) + 2).astype(str)
        return [("Cheese", *spectrum(d, 0, -1), keyed(m, "reading", False))]
    if name == "formula":
        d = table(next(p for p in paths if p.suffix == ".csv"))
        labels = next(p for p in paths if p.suffix == ".txt").read_text(encoding="utf-8-sig")
        codes = _formula_labels(labels)
        require(d.shape == (373, 1739) and d.columns[0] == "Label" and set(d.Label) == set(codes), "formula profiles or label coverage")
        m = d[["Label"]].copy()
        decoded = m.Label.map(codes).tolist()
        columns = ["product_code", "brand_code", "formula_stage", "sales_channel"]
        m[columns] = pd.DataFrame(decoded, columns=columns, index=m.index)
        m["product"] = m.brand_code + "-" + m.formula_stage
        m["reading"] = "row:" + pd.Series(np.arange(len(m)) + 2).astype(str)
        return [("Formula", *spectrum(d, 1), keyed(m, "reading", False))]
    if name == "salt":
        result = []
        with ZipFile(paths[0]) as z:
            for n in z.namelist():
                if n.endswith(".csv"):
                    d = table(z.open(n))
                    label = "Salt" if "salt" in n else "Spirit"
                    m = d[["Label"]].copy()
                    m["material"] = label
                    m["reading"] = label + ":" + pd.Series(np.arange(len(m)) + 2).astype(str)
                    result.append((label, *spectrum(d, 1), keyed(m, "reading", False)))
        return result
    raise ValueError("unrecognized table")


def vertical(paths, spec):
    require(len(paths) > 0, "Empty reference library")
    axis = None
    signals = []
    for p in paths:
        if p.suffix == ".xlsx":
            d = pd.read_excel(p)
            require(d.columns.tolist() == ["Wavenumber (cm-1)", "Absorbance"], "PVDF headers")
        else:
            text = p.read_text(encoding="utf-8-sig")
            if text.startswith("##"):
                require("##YUNITS=%T" in text and "##XUNITS=1/CM" in text, "unexpected units")
                d = pd.read_csv(p, skiprows=4, sep=r"\s+", header=None)
            else:
                d = pd.read_csv(p, skiprows=1)
                require(d.columns.tolist() == ["INFRARED SPECTRUM 1/CM", "T%"], "ATR headers")
        grid = d.iloc[:, 0].to_numpy(float)
        if signals:
            require(np.array_equal(grid, axis), "different axes")
        axis = grid
        signals.append(d.iloc[:, 1].to_numpy(float))
    m = pd.DataFrame({"specimen_file": [p.name for p in paths]})
    return [("Infrared", np.vstack(signals), axis, keyed(m, "specimen_file", False))]


READERS.update(single=single_tables, vertical=vertical)


def _citrus_leaf_nitrogen(files):
    root = "ATTENTIA_citrus_N_reproducibility/"
    with ZipFile(files["reproducibility_package.zip"]) as archive:
        with archive.open(root + "citrus_leaf_nitrogen_VNIR_fresh.csv") as stream:
            data = table(stream, sep=";")
        with archive.open(root + "Dumas_traceability_audit.csv") as stream:
            audit = table(stream, sep=";")
    keys = ["ID_muestra", "ID_laboratorio", "lote", "fecha_muestra", "fecha_envio", "fecha_analisis"]
    meta = key_join(data.iloc[:, :36], audit[keys + ["N_Dumas_pct_DM"]], keys)
    nitrogen = meta.N_Dumas.str.replace(",", ".", regex=False).astype(float)
    require(
        nitrogen.eq(meta.pop("N_Dumas_pct_DM").str.replace(",", ".", regex=False).astype(float)).all(),
        "Dumas audit differs from the analytical table",
    )
    # Keep grouping structure without distributing observer names or free text.
    for col in ("muestreador", "finca"):
        meta[col] = col + "_" + pd.Series(pd.factorize(meta[col])[0] + 1).astype(str)
    meta = meta.drop(columns=["observaciones"])
    meta["N_Dumas"] = nitrogen
    for name in ("P", "K", "Ca", "Mg", "S", "Na", "Fe", "Cu", "Mn", "Zn", "B", "N_MV_NIR"):
        meta[name] = meta[name].str.replace(",", ".", regex=False).replace("", np.nan).astype(float)
    x, axis = spectrum(data.iloc[:, 36:].replace(",", ".", regex=True), 0)
    require(x.shape == (684, 204) and np.isfinite(x).all(), "citrus reflectance dimensions")
    return [("Fresh leaf composite reflectance", x, axis, keyed(meta, "ID_muestra"))]


def _chicken_hyperspectral(files):
    line = files["HSI_wavelength.txt"].read_text(encoding="utf-8-sig").strip().split("\t")
    require(line[0] == "wavelength" and len(line) == 301, "hyperspectral wavelength header")
    expected = np.asarray(line[1:], dtype=float)
    absorbance = table(files["absorvance_spectra.csv"])
    require(absorbance.columns[:5].tolist() == ["Unnamed: 0", "ID", "Time", "WB", "SM"], "absorbance label columns")
    meta = absorbance.iloc[:, :5].rename(columns={"Unnamed: 0": "source_row", "ID": "roi_code", "Time": "storage_time"})
    meta["reading"] = "Absorbance:" + meta.source_row
    result = [("Source-labelled absorbance", *spectrum(absorbance, 5), keyed(meta, "reading", False))]

    roi = table(files["hsi_roimod.txt"], sep="\t")
    require(roi.columns[:2].tolist() == ["MIOP", "ID"], "ROI label columns")
    meta = roi.iloc[:, :2].rename(columns={"MIOP": "myopathy", "ID": "roi_code"})
    meta["reading"] = "ROI:" + meta.roi_code
    result.append(("ROI spectra", *spectrum(roi, 2), keyed(meta, "reading", False)))

    addon = pd.read_excel(files["additional_spectra.xlsx"], sheet_name="Hoja1", header=0)
    require(addon.iloc[0, :4].tolist() == ["ID", "Time", "WB", "SM"], "supplement labels")
    addon = addon.iloc[1:].reset_index(drop=True)
    text = table(files["additional_spectra.txt"], sep="\t", header=None)
    require(
        np.array_equal(addon.iloc[:, :4].astype(str), text.iloc[:, :4])
        and np.array_equal(addon.iloc[:, 4:].to_numpy(dtype=float), text.iloc[:, 4:].to_numpy(dtype=float)),
        "two additional-spectra formats differ",
    )
    meta = text.iloc[:, :4].copy()
    meta.columns = ["roi_code", "storage_time", "WB", "SM"]
    meta["reading"] = "Additional:" + meta.roi_code
    result.append(("Additional ROI spectra", *spectrum(addon, 4), keyed(meta, "reading", False)))
    require(
        [len(x) for _, x, _, _ in result] == [234, 309, 6] and all(np.array_equal(axis, expected) for _, _, axis, _ in result),
        "published chicken grids or counts differ",
    )
    return result


def _coffee_silverskin(files):
    data = pd.read_excel(files["SpectralDataSilverskin.xlsx"], sheet_name="data")
    moisture = "Moisture content (%wet basis)"
    require(data.columns[0] == "Treatment" and data.columns[13] == moisture, "coffee treatment and moisture columns")
    meta = data.iloc[:, :14].rename(columns={moisture: "moisture_wet_basis"})
    meta["workbook_row"] = np.arange(len(data)) + 2
    x, axis = spectrum(data, 14)
    require(x.shape == (420, 900) and meta.Treatment.nunique() == 36, "coffee workbook dimensions")
    return [("Coffee silverskin ATR-FTIR", x, axis, keyed(meta, "workbook_row", False))]


def _oil_raman(files):
    with ZipFile(files["Oil_data.zip"]) as archive, archive.open("Oil_data/spec.csv") as stream:
        data = table(stream)
    x, axis = spectrum(data, 0)
    require(x.shape == (560, 916) and np.array_equal(axis, np.arange(353, 3099, 3)), "oil Raman dimensions")
    meta = pd.DataFrame({"source_row": np.arange(len(x)) + 2})
    return [("Oil Raman spectra", x, axis, keyed(meta, "source_row", False))]


def _foliar_optics(files, aligned):
    blocks = []
    if aligned:
        samples = table(files["sample_list.csv"])
        fields = ["date", "species", "tree_nr", "canopy_position", "age_cohort", "sample_nr"]
        require(samples.columns.tolist() == fields, "Helsinki sample dictionary changed")
        samples["foliage_code"] = samples[fields].agg(":".join, axis=1)
        keyed(samples, "foliage_code")
    else:
        documented_axis = table(files["wavelengths.csv"]).wavelength.to_numpy(dtype=float)
        require(np.array_equal(documented_axis, np.arange(350, 2501)), "foliage wavelength dictionary changed")
    for signal in ("reflectance", "transmittance"):
        for face in ("A", "B"):
            for suffix in ("", "-filtered") if aligned else ("",):
                label = f"{signal}_{face}{suffix}"
                data = table(files[label + ".csv"])
                x, axis = spectrum(data, 0, prefix="wl")
                require(x.shape == (708 if aligned else 267, 2151) and np.array_equal(axis, np.arange(350, 2501)), "foliage dimensions or grid")
                if aligned:
                    missing = ~np.isfinite(x).any(axis=1)
                    require(missing.sum() == (132 if face == "B" else 0), "missing leaf faces")
                    meta = samples
                else:
                    meta = pd.DataFrame({"file_row": np.arange(len(x)) + 2, "source_table": label})
                    meta["reading"] = label + ":" + meta.file_row.astype(str)
                    keyed(meta, "reading", False)
                blocks.append((label, x, axis, meta))
    return blocks


def _red_clover(files):
    blocks = []
    for label, count in (("2024 Field", 24), ("2024 GH", 24), ("2025 Field", 20), ("2025 GH", 46)):
        data = pd.read_excel(files[label + ".xlsx"], sheet_name="Sheet1")
        require(data.columns[:3].tolist() == ["sample_id", "treatment", "treatment_code"], "clover label columns")
        meta = data.iloc[:, :3].rename(columns={"sample_id": "native_sample_code"})
        require(meta.treatment.map({"healthy": 0, "parasitized": 1}).eq(meta.treatment_code).all(), "invalid clover treatment code")
        meta["campaign"] = label
        meta["reading"] = label + ":" + meta.treatment + ":" + meta.native_sample_code
        x, axis = spectrum(data, 3)
        require(x.shape == (count, 2151) and np.array_equal(axis, np.arange(350, 2501)), "clover dimensions")
        blocks.append((label, x, axis, keyed(meta, "reading", False)))
    return blocks


def _aqueous_raman(files):
    spectral = table(files["all_spectra_dataset_CSV.csv"])
    concentrations = ["nitrate", "nitrite", "sulphate"]
    key = "Spectra ID"
    require(spectral.columns[0] == key and spectral.columns[-3:].tolist() == [n.title() for n in concentrations], "aqueous Raman CSV schema")
    composition = table(files["full_sample_composition_table_CSV.csv"])
    composition.columns = composition.columns.str.strip()
    composition = composition.rename(columns={c: c.split()[0].lower() for c in composition if c.endswith("[mg/L]")})
    meta = key_join(spectral[[key]], composition, [key])
    meta[concentrations] = meta[concentrations].astype(float)
    source_values = spectral.iloc[:, -3:].to_numpy(dtype=float)
    require(np.array_equal(source_values, meta[concentrations]), "concentrations differ between source tables")
    x, axis = spectrum(spectral, 1, -3)

    xlsx = pd.read_excel(files["all_spectra_dataset.xlsx"])
    xlsx_signal, xlsx_axis = spectrum(xlsx, 1, -3)
    require(
        np.array_equal(xlsx.iloc[:, 0].astype(str), spectral[key])
        and np.array_equal(axis, xlsx_axis)
        and np.array_equal(x, xlsx_signal, equal_nan=True)
        and np.array_equal(source_values, xlsx.iloc[:, -3:].to_numpy(dtype=float)),
        "XLSX and CSV Raman exports differ",
    )
    require(x.shape == (694, 1019) and set(meta[key]) == set(map(str, range(694))), "aqueous Raman dimensions")
    meta["Replicate number"] = meta["Replicate number"].astype(int)
    require(
        not meta.duplicated(concentrations + ["Replicate number"]).any() and meta.groupby(concentrations).ngroups == 70,
        "preparation or replicate metadata differ",
    )
    preparation = composition.set_index(key)[concentrations].agg(":".join, axis=1)
    meta["sample_id"] = meta[key].map(preparation)
    return [("Raman spectra of aqueous ion mixtures", x, axis, keyed(meta, key, False))]


def extra_tables(paths, spec):
    files = {path.name: path for path in paths}
    require(len(files) == len(paths), "ambiguous source filename")
    reader = {
        "citrus_leaf": _citrus_leaf_nitrogen,
        "chicken_hsi": _chicken_hyperspectral,
        "coffee_silverskin": _coffee_silverskin,
        "oil_raman": _oil_raman,
        "helsinki_leaf_optics": lambda f: _foliar_optics(f, aligned=True),
        "three_site_leaf_optics": lambda f: _foliar_optics(f, aligned=False),
        "red_clover": _red_clover,
        "aqueous_raman": _aqueous_raman,
    }.get(spec["layout"])
    if reader is None:
        raise ValueError("unrecognized supplemental table")
    return reader(files)


READERS.update(extra=extra_tables)

def _read_harvest(paths, spec):
    from .measured_harvest import read_blocks
    return read_blocks(paths, spec)


def _read_ossl(paths, spec):
    from .measured_ossl import read_blocks
    return read_blocks(paths, spec)


def _read_libraries(paths, spec):
    from .measured_libraries import read_blocks
    return read_blocks(paths, spec)


READERS.update(harvest=_read_harvest, ossl=_read_ossl, libraries=_read_libraries)


def _read_crop(paths, spec):
    from .measured_crop import read_blocks

    return read_blocks(paths, spec)


READERS.update(crop=_read_crop)


def _read_produce(paths, spec):
    from .measured_produce import read_blocks

    return read_blocks(paths, spec)


READERS.update(produce=_read_produce)


def _read_series(paths, spec):
    from .measured_series import read_blocks

    return read_blocks(paths, spec)


READERS.update(series=_read_series)


def _read_matrices(paths, spec):
    from .measured_matrices import read_blocks

    return read_blocks(paths, spec)


READERS.update(matrices=_read_matrices)


def _read_chemical(paths, spec):
    from .measured_chemical import read_blocks

    return read_blocks(paths, spec)


READERS.update(chemical=_read_chemical)


def _read_kits(paths, spec):
    from .measured_kits import read_blocks

    return read_blocks(paths, spec)


READERS.update(kits=_read_kits)


def _read_wave4(paths, spec):
    """Read pinned release exports in recipe order, restoring provider file names."""
    import shutil
    from importlib import import_module
    from tempfile import TemporaryDirectory

    group = spec["group"]
    require(group in {"a", "b", "c", "d", "e", "f"}, "Unknown measured layout group")
    reader = import_module(".wave4_" + group, __package__)
    names = [entry["filename"] for entry in spec["files"]]
    require(len(names) == len(set(names)) == len(paths) and all(Path(name).name == name and name not in {".", ".."} for name in names), "Ambiguous file names")
    with TemporaryDirectory() as work:
        sources = []
        for path, name in zip(paths, names, strict=True):
            if path.name != name:
                path = Path(shutil.copyfile(path, Path(work) / name))
            sources.append(path)
        blocks = reader.read(sources, spec["layout"])
    require(blocks and len({b[0] for b in blocks}) == len(blocks), "Duplicate or missing views")
    for _, x, axis, labels in blocks:
        require(x.shape == (len(labels), len(axis)) and len(axis) and len(labels), "Empty or misaligned block")
        require(np.isfinite(axis).all() and (np.all(np.diff(axis) > 0) or np.all(np.diff(axis) < 0)), "Invalid native grid")
        require(not np.isinf(x).any() and np.isfinite(x).any(), "Invalid signal")
        require(labels.columns.is_unique and labels.observation_id.notna().all() and labels.observation_id.is_unique, "Ambiguous reading key")
        labels["observation_id"] = labels.observation_id.astype(str)
        if "sample_id" in labels:
            labels["sample_id"] = labels.sample_id.astype("string")
    combine(blocks)
    return blocks


READERS["wave4"] = _read_wave4


def _read_wave5(paths, spec):
    """Read pinned release exports in recipe order, restoring provider file names."""
    import os
    import shutil
    from importlib import import_module
    from tempfile import TemporaryDirectory

    group = spec["group"]
    require(group in {"a", "b", "c", "d", "e", "f"}, "Unknown measured layout group")
    if spec["reader"] == "priority":
        require(group in {"a", "b", "c", "d"}, "Unknown priority reader")
        reader = import_module(".priority_" + group, __package__)
    else:
        reader = import_module(".wave5_" + group, __package__)
    names = [entry["filename"] for entry in spec["files"]]
    require(len(names) == len(set(names)) == len(paths) and all(Path(name).name == name and name not in {".", ".."} for name in names), "Ambiguous file names")
    with TemporaryDirectory() as work:
        sources = []
        for path, name in zip(paths, names, strict=True):
            if path.name != name:
                alias = Path(work) / name
                try:
                    os.link(path, alias)
                except OSError:
                    shutil.copyfile(path, alias)
                path = alias
            sources.append(path)
        blocks = reader.read(sources, spec["layout"])
    require(blocks and len({b[0] for b in blocks}) == len(blocks), "Duplicate or missing views")
    for _, x, axis, labels in blocks:
        require(x.shape == (len(labels), len(axis)) and len(axis) and len(labels), "Empty or misaligned block")
        require(np.isfinite(axis).all() and (np.all(np.diff(axis) > 0) or np.all(np.diff(axis) < 0)), "Invalid native grid")
        require(not np.isinf(x).any() and np.isfinite(x).any(), "Invalid signal")
        require(labels.columns.is_unique and labels.observation_id.notna().all() and labels.observation_id.is_unique, "Ambiguous reading key")
        labels["observation_id"] = labels.observation_id.astype(str)
        if "sample_id" in labels:
            labels["sample_id"] = labels.sample_id.astype("string")
    combine(blocks)
    return blocks


READERS["wave5"] = _read_wave5
READERS["priority"] = _read_wave5
