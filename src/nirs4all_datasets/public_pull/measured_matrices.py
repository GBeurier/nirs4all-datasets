"""Measured food tables and image summaries with explicit sampling supports."""

import hashlib
import io
from collections import Counter
from pathlib import Path
from zipfile import ZipFile

import numpy as np
import pandas as pd
from scipy.io import loadmat

from .measured_series import check, grid


def poultry(paths):
    t = pd.read_excel(paths[0], header=None)
    check(list(t.iloc[0, 1051:]) == ["pH", "L", "Classe", "a", "b", "a/b", "CRA", "textura", "chroma", "hue"], "Chicken columns")
    check(list(t.iloc[160:, 1053]) == ["1 = PSE", "2 = normal", "3 = palida", "4 = DFD"], "Classification key")
    data = t.iloc[1:159]
    m = data.iloc[:, 1051:].copy()
    m.columns = ["ph", "lightness", "quality", "redness", "yellowness", "ratio", "whc", "texture", "chroma", "hue"]
    m = m.astype(float).reset_index(drop=True)
    m["quality"] = m.quality.map({1: "PSE", 2: "normal", 3: "pale", 4: "DFD"})
    m["fillet_code"] = data.iloc[:, 0].astype(str).to_numpy()
    m["observation_id"] = ["row_" + str(i + 2) for i in range(len(m))]
    m["sample_id"] = "code_" + m.fillet_code
    check(
        m.quality.value_counts().to_dict() == {"pale": 86, "normal": 41, "PSE": 24, "DFD": 7}
        and set(m.loc[m.sample_id.duplicated(), "fillet_code"]) == {"48", "87"},
        "Chicken keys",
    )
    return [grid("Minced fillets", data.iloc[:, 1:1051], t.iloc[0, 1:1051], m)]


def paprika(paths):
    result = []
    with ZipFile(paths[0]) as z:
        for record in z.read("CHECKSUMS.sha256").decode().splitlines():
            h, k = record.split()
            raw = z.read(k)
            check(hashlib.sha256(raw).hexdigest() == h, "Paprika checksum")
            t = pd.read_excel(io.BytesIO(raw))
            a = [float(key[1:].replace("_", ".")) for key in t.columns[2:]]
            m = pd.DataFrame({"year": t["Año"].astype(str), "native_sample": t.Muestra.astype(str)})
            m["observation_id"] = m.year + "_" + m.native_sample
            check(
                len(t) == 91
                and set(m.year) == {"2023", "2024", "2025"}
                and (not result or len(set(result[0][3].observation_id) & set(m.observation_id)) == 90),
                "Paprika keys",
            )
            result.append(grid(k.split("_")[0], t.iloc[:, 2:], a, m))
    check(len(result) == 2, "Missing imager")
    return result


def tomato(paths):
    with pd.ExcelFile(paths[0]) as xls:
        names = xls.sheet_names[1:13]
        t = pd.read_excel(xls, sheet_name=names, header=1)
    first = t[names[0]]
    check(
        list(first.columns[:7])
        == ["Sample", "SSC (ºBrix)", "MALIC (g kg-1)", "CITRIC (g kg-1)", "GLUTAMIC (g kg-1)", "FRUCTOSE (g kg-1)", "GLUCOSE (g kg-1)"],
        "Tomato assays",
    )
    check(all(d.columns.equals(first.columns) and d.Sample.is_unique for d in t.values()), "Tomato sheets")
    d = pd.concat([t[k] for k in names[:10]], ignore_index=True)
    general = pd.concat([t[k] for k in names[10:]], ignore_index=True)
    check(
        Counter(map(tuple, d.values[:, 1:])) == Counter(map(tuple, general.values[:, 1:])) and len(d) == 650, "General sheet not redundant"
    )
    m = d.iloc[:, :7].copy()
    m.columns = ["native_number", "ssc", "malic", "citric", "glutamic", "fructose", "glucose"]
    m["native_number"] = m.native_number.astype(str)
    m["source_sheet"] = [k for k in names[:10] for _ in range(len(t[k]))]
    m["observation_id"] = m.source_sheet + "_" + m.native_number
    x = d.iloc[:, 7:].to_numpy(float)
    m["sample_id"] = ["profile_" + hashlib.sha256(v.astype("<f8").tobytes()).hexdigest()[:20] for v in x]
    check(m.sample_id.nunique() == 648, "Tomato duplicates")
    return [grid("Tomato", x, first.columns[7:], m)]


def milk(paths):
    tables = {p.stem: pd.read_excel(p, header=None) for p in paths}
    t = tables["NONE"]
    for k, v in tables.items():
        if k != "Qualitative Discriminant":
            check(Counter(v.iloc[:, -1]) == Counter(t.iloc[:, -1]), "Different milk level counts")
    check(t.shape == (160, 902) and t.iloc[:, -1].nunique() == 8, "Milk layout")
    m = pd.DataFrame({"observation_id": [f"row_{n + 1}" for n in range(160)], "reported_level": t.iloc[:, -1]})
    return [grid("Unprocessed", t.iloc[:, :-1], np.arange(1, 902), m)]


def pesticide(paths):
    t = pd.read_excel(paths[0], header=None)
    check(t.iloc[0, 1870] == "VALIDATION PART" and t.iloc[1, 1] == "ppm" and t.iloc[1, 1870] == "ppm_1", "Spiking columns")
    a = t.iloc[1, 3:1870].to_numpy(float)
    check(np.array_equal(a, [float(v.split("_")[0].replace(",", ".")) for v in t.iloc[1, 1872:3739]]), "Validation coordinates")
    data = t.iloc[2:, 1:1870].to_numpy(float)
    val = t.iloc[2:, 1870:3739].dropna(how="all").to_numpy(float)
    matches = []
    for row in val:
        indices = np.flatnonzero(np.max(np.abs(data - row), axis=1) <= 5.01e-6)
        check(len(indices) == 1, "Ambiguous calibration overlap")
        matches.append(int(indices[0]))
    check(len(set(matches)) == 33 and sum(np.array_equal(v, data[k]) for k, v in zip(matches, val, strict=True)) == 32, "Validation copies")
    m = pd.DataFrame(
        {
            "observation_id": [f"cal_{n + 3}" for n in range(len(data))],
            "spike_ppm": data[:, 0],
            "level_code": data[:, 1].astype(int).astype(str),
            "also_validation_row": [str(matches.index(j) + 3) if j in matches else "absent" for j in range(len(data))],
        }
    )
    return [grid("Apple ATR", data[:, 2:], a, m)]


def herbs(paths):
    t = loadmat(paths[0])
    x = []
    m = []
    for group in ("train", "val", "test"):
        a = t[group + "_x"]
        codes = t[group + "_y"].ravel()
        check(a.shape == (48, 240) and sorted(codes) == list(range(48)), "Plant labels")
        x.append(a)
        for j, c in enumerate(codes):
            m.append({"observation_id": f"{group}_{j + 1}", "class_code": str(c), "native_group": group})
    return [grid("Plant spectra", np.vstack(x), np.arange(1, 241), pd.DataFrame(m))]


def turmeric(paths):
    check(b"averaged per sample" in paths[0].read_bytes(), "Spice documentation")
    t = pd.read_excel(paths[1], sheet_name=list(range(1, 6)), header=None)
    check(np.array_equal(t[1].iloc[2:, -805:].to_numpy(float), t[2].iloc[2:, 2:].to_numpy(float)), "Spice crop")
    result = []
    for k, label in [(1, "Spiked means"), (3, "Authentic means"), (4, "Vial blank"), (5, "Trial")]:
        table = t[k]
        j = 2 if k == 1 else 1
        check(table.iat[2, j - 1] == ("Concentration (w/w%)" if k in (1, 5) else "Sample"), "Spice keys")
        m = pd.DataFrame({"observation_id": [f"sheet_{k}_row_{n}" for n in range(4, len(table) + 1)]})
        m["source_material"] = table.iloc[3:, 0].to_numpy() if k != 5 else "Sample 7"
        if k in (1, 5):
            m["nominal_percent"] = table.iloc[3:, j - 1].to_numpy(float) * 100
        result.append(grid(label, table.iloc[3:, j:], table.iloc[2, j:], m))
    return result


def apple(paths):
    t = loadmat(paths[0])
    keys = [key.strip() for key in t["Labels"]]
    check(len(keys) == 240 and set(keys) == {f"A{k}" for k in range(1, 241)} == {k for k in t if k.startswith("A")}, "Apple labels")
    a = t["Wavelengths"].ravel()
    x = []
    counts = []
    for key in keys:
        v = t[key]
        check(v.dtype == np.uint16 and v.ndim == 3 and v.shape[2] == len(a) == 141, "Apple cube")
        # Computed summary. Exclude only the all-zero background.
        pixels = v[np.any(v != 0, axis=2)]
        check(len(pixels) > 0, "Empty image")
        x.append(pixels.mean(axis=0))
        counts.append(len(pixels))
    table = pd.read_csv(paths[1], header=None)
    check(
        table.iloc[794, :2].tolist() == ["Apple", "Dry matter"] and np.array_equal(table.iloc[794, 2:143].to_numpy(float), a),
        "Apple reference section",
    )
    part = table.iloc[795:1035, :143].set_index(0)
    check(part.index.is_unique and set(part.index) == set(keys) and not part.isna().any().any(), "Dry matter alignment")
    ordered = part.loc[keys]
    m = pd.DataFrame({"observation_id": keys, "pixel_count": counts, "dry_matter": ordered[1].to_numpy(float)})
    return [grid("Nonzero pixel means", x, a, m), grid("Published apple means", ordered.iloc[:, 1:], a, m.copy())]


def square(paths):
    hdr = paths[4].read_text()
    check(
        all(k in hdr for k in ("samples = 64", "lines   = 64", "bands   = 120", "data type = 4", "interleave = bsq", "byte order = 0")),
        "Apple tile layout",
    )
    a = np.fromstring(hdr.split("{")[1].split("}")[0], sep=",")
    x = np.fromfile(paths[6], dtype="<f4").reshape(120, 4096).T
    m = pd.DataFrame({"observation_id": [f"pixel_{n // 64}_{n % 64}" for n in range(len(x))], "sample_id": "square", "tile": "square"})
    return [grid("Unassigned tile", x, a, m)]


def papaya(paths):
    t = pd.read_csv(paths[0])
    check(t.Subregions.is_unique and (t.Subregions.str.replace(".hdr", ".img", regex=False) == t.Subregions_Img).all(), "Patch index")
    lookup = t.set_index("Subregions")
    x = []
    rows = []
    with ZipFile(paths[1]) as z:
        d = {Path(k).name: k for k in z.namelist()}
        names = sorted(k for k in d if k.endswith(".hdr"))
        check(len(d) == len(z.namelist()) and len(names) == 4608 and set(lookup.index) <= set(names), "Patch coverage")
        for key in names:
            hdr = z.read(d[key]).decode()
            check(
                all(
                    k in hdr.splitlines()
                    for k in (
                        "samples = 32",
                        "lines = 32",
                        "bands = 150",
                        "header offset = 0",
                        "data type = 4",
                        "interleave = bip",
                        "byte order = 0",
                    )
                ),
                "Patch layout",
            )
            k = key[:-4]
            v = np.frombuffer(z.read(d[k + ".img"]), dtype="<f4").reshape(1024, 150)
            check(np.isfinite(v).all(), "Invalid patch values")
            x.append(v.mean(axis=0, dtype=np.float64))
            code = k.split("-")[1]
            m = {"observation_id": k, "sample_id": "code_" + code, "fruit_code": code}
            if key in lookup.index:
                row = lookup.loc[key]
                check(int(code) == row.Sample_ID and int(k.split("-")[0]) == row.Label_6Class, "Fruit code")
                m.update(maturity_code=str(row.Label_6Class), parent_header=row.Header_Cropped)
            rows.append(m)
    return [grid("Patch means", x, np.arange(1, 151), pd.DataFrame(rows))]


def read_blocks(paths, spec):
    return {
        "fillet": poultry,
        "paprika": paprika,
        "tomato": tomato,
        "milk": milk,
        "pesticide": pesticide,
        "herbs": herbs,
        "turmeric": turmeric,
        "apple": apple,
        "tile": square,
        "papaya": papaya,
    }[spec["layout"]](paths)
