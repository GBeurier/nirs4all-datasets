"""Read the pinned food releases at their original observation grain."""

from __future__ import annotations

import hashlib
import io
import json
from pathlib import Path
from typing import cast
from zipfile import ZipFile

import numpy as np
import pandas as pd

from nirs4all_datasets.public_pull.measured import key_join, require


def _unique(items):
    result = dict(items)
    require(len(items) == len(result), "duplicate chocolate JSON key")
    return result


def _chocolate(path):
    data = json.loads(path.read_bytes(), object_pairs_hook=_unique)
    require(data.pop("Output") == "Leche" and data.pop("Labels") == {"Leche": "Numerical", "Cacao": "Numerical"}, "chocolate schema")
    grid = np.asarray([v["Wavelength"] for v in data.values()], float)
    require(grid.shape == (505, 228) and np.all(grid == grid[0]), "chocolate grids")
    meta = pd.DataFrame([dict(observation_id=k, hour=v["Hour"], **v["Labels"]) for k, v in data.items()])
    meta[["product_key", "repetition"]] = meta.observation_id.str.extract(r"^(.+)_(\d+|Leche)$")
    require(meta.notna().all().all(), "chocolate labels")
    # These are product strings. The notice gives fewer bars than distinct strings.
    labels = meta[["product_key", "Leche", "Cacao"]].drop_duplicates()
    require(labels.product_key.is_unique and labels.Leche.value_counts().to_dict() == {0: 22, 1: 11}, "inconsistent milk labels")
    meta["protocol_temperature"] = 8
    return [(signal, np.asarray([v[signal] for v in data.values()], float), grid[0], meta) for signal in ("Intensity", "Absorbance", "Reflectance")]


def _drinks(files):
    book = pd.read_excel(files["Meta.xlsx"], sheet_name="thawed", dtype=str)
    require(list(book) == ["Sample_ID", "Typ", "Country", "Product", "expiry date", "batch number", "kcal/100 mL"], "drink metadata")
    book.columns = ["sample_id", "product_type", "country", "product", "expiry_date", "batch_number", "energy"]
    require(book.sample_id.is_unique and book.country.value_counts().to_dict() == {"Austria": 116, "Croatia": 38}, "drink sample keys")
    book["campaign_year"] = book.country.map({"Croatia": 2024, "Austria": 2025})
    book["energy"] = book.energy.astype(float)
    blocks = []
    for mode, sep, shape in (("MIR", ";", (459, 1865)), ("NIR", ",", (345, 4615))):
        df = pd.read_csv(files[mode + "_spectra.csv"], sep=sep, header=None, dtype=str).dropna(axis=1, how="all")
        require(df.iat[1, 0] == "Wavenumbers [1/cm]" and df.iloc[1, 1:].str.lower().eq("absorbance").all(), "drink signal headers")
        m = pd.DataFrame({"native_label": df.iloc[0, 1:].to_numpy()})
        m["sample_id"] = m.native_label.str.removesuffix("T") if mode == "MIR" else m.native_label
        expected = book.loc[book.sample_id.ne("AO_000") & (book.country.eq("Austria") | (mode == "MIR"))]
        require(m.sample_id.value_counts().eq(3).all(), "drink triplicates")
        m = key_join(m, expected, ["sample_id"], many=True)
        m["replicate_order"] = m.groupby("sample_id").cumcount() + 1
        m["observation_id"] = mode + ":" + m.sample_id + ":" + m.replicate_order.astype(str)
        values = df.iloc[2:].to_numpy(float)
        require(values.T[1:].shape == shape, "drink table size")
        blocks.append((mode, values[:, 1:].T, values[:, 0], m))
    return blocks


def _apple_refs(z):
    raw = pd.read_csv(z.open("data/raw_reference_measurements.csv"), float_precision="round_trip").set_index("apple_id")
    ref = pd.read_csv(z.open("data/processed/apple_reference.csv"), float_precision="round_trip").set_index("apple_id")
    require(len(ref) == 130 and set(ref.index) == set(range(1, 131)) and ref[raw.columns].sort_index().equals(raw.sort_index()), "apple measurements")
    require(np.isfinite(ref.to_numpy(float)).all(), "apple reference masks")
    require(np.allclose(ref.ssc_mean_brix, (ref.ssc_reading_1_brix + ref.ssc_reading_2_brix) / 2, rtol=0, atol=1e-12), "apple SSC mean")
    require(ref.mature_class.eq(ref.ssc_mean_brix.ge(15)).all() and ref.mature_class.sum() == 41, "apple maturity")
    for color in ("L_star", "a_star", "b_star"):
        require(np.allclose(ref["mean_" + color], (ref["bottom_" + color] + ref["equator_" + color]) / 2, rtol=0, atol=1e-12), "apple color mean")
    folds = pd.read_csv(z.open("results/reference/outer_fold_assignments.csv"))
    require(folds.seed.eq(42 + 1000 * folds["repeat"]).all(), "apple split seeds")
    assignments = folds.pivot(index="apple_id", columns="repeat", values="fold")
    require(assignments.shape == (130, 5) and assignments.isin(range(5)).all().all(), "apple split support")
    return key_join(ref.reset_index(), assignments.add_prefix("original_fold_").reset_index(), ["apple_id"])


def _apples(path):
    from nirs4all_formats import open_bytes

    with ZipFile(path) as z:
        ref = _apple_refs(z)
        grid = pd.read_csv(z.open("data/processed/spectral_axis.csv"), float_precision="round_trip")
        axis = grid.wavenumber_cm_inverse.to_numpy(float)
        require(len(axis) == 1557 and np.allclose(1e7 / axis, grid.wavelength_nm, rtol=0, atol=1e-10), "apple axis")
        index = pd.read_csv(z.open("data/raw_spectral_manifest.csv"))
        require(len(index) == 393 and index.file.is_unique and set(index.file) == {f for f in z.namelist() if f.endswith(".spa")}, "apple SPA inventory")
        blocks = []
        for name in ("through_bag_equator", "through_bag_bottom", "after_removal_equator", "empty_bag_spectra"):
            df = pd.read_csv(z.open("data/processed/" + name + ".csv"), float_precision="round_trip")
            require(list(df)[1:] == grid.channel_name.to_list(), "apple channel order")
            if name == "empty_bag_spectra":
                m = key_join(df[["bag_condition"]], index.loc[index.apple_id.isna()].rename(columns={"condition": "bag_condition"}), ["bag_condition"])
                m["observation_id"] = "paper:" + m.bag_condition
            else:
                m = key_join(df[["apple_id"]], ref, ["apple_id"])
                m = key_join(m, index.loc[index.condition.eq(name)], ["apple_id"])
                m["sample_id"] = "apple:" + m.apple_id.astype(str)
                m["observation_id"] = name + ":" + m.sample_id
                m["spectra_date_start"] = "2026-10-31" if name.startswith("after") else "2026-10-29"
                m["spectra_date_end"] = "2026-10-31"
                m["ssc_date"] = "2026-10-31"
            x = df.iloc[:, 1:].to_numpy(float)
            for row, y in zip(m.itertuples(), x, strict=True):
                payload = z.read(row.file)
                require(hashlib.sha256(payload).hexdigest() == row.sha256, "apple SPA checksum")
                (record,) = open_bytes(row.file, payload)
                signal = record["signals"]["absorbance"]
                require(signal["axis"]["unit"] == "cm-1" and np.allclose(signal["axis"]["values"], axis, rtol=0, atol=1e-10), "apple SPA wavenumbers")
                require(np.array_equal(signal["values"], y), "apple SPA/CSV mismatch")
            blocks.append((name, x, axis, m.drop(columns=["file", "original_relative_file", "n_channels", "sha256", "apple_id"])))
        return blocks


def _camel(path):
    with ZipFile(path) as z:
        scans = pd.read_csv(z.open("prepared_sample_manifest.csv")).rename(columns={"preparation_id": "sample_id"})
        batches = pd.read_csv(z.open("spectra/revision_sample_manifest.csv"))
        classes = pd.read_csv(z.open("class_labels.csv"))
        exports = pd.read_csv(z.open("spectra/original_export_manifest.csv"))
        exports["file_name"] = exports.package_file.str.rsplit("/", n=1).str[-1]
        require(len(exports) == 2248 and exports.package_file.is_unique and set(exports.package_file) == {f for f in z.namelist() if f.endswith(".CSV")}, "camel export inventory")
        require(len(batches) == 749 and batches.sample_id.is_unique and batches.scans.value_counts().to_dict() == {3: 748, 4: 1}, "camel preparation count")
        m = key_join(exports, scans, ["sample_id", "file_name"])
        m = key_join(m, batches, ["sample_id", "ratio", "split", "validation_fold"], many=True)
        m = key_join(m, classes, ["class_id"], many=True)
        require(m.groupby("sample_id").file_name.transform("size").eq(m.scans).all(), "camel scans by preparation")
        require(m.ratio.between(0, 1).all() and m.class_label.eq(m.adulterant.where(m.ratio.gt(0), "Pure_Camel")).all(), "camel adulterant class")
        repeated = m[m.duplicated(["sample_id", "measurement_number"], keep=False)]
        require(set(repeated.file_name) == {"J50-17-3.CSV", "J50-17-3-1.CSV"} and repeated.sha256.nunique() == 2 and repeated.scans.eq(4).all(), "camel duplicated scan identifier")
        groups = {}
        for i, row in enumerate(m.itertuples()):
            payload = z.read(row.package_file)
            require(len(payload) == row.size_bytes and hashlib.sha256(payload).hexdigest() == row.sha256, "camel export checksum")
            axis, x = np.loadtxt(io.BytesIO(payload), delimiter=",").T
            _, indices, signals = groups.setdefault(axis.tobytes(), (axis, [], []))
            indices.append(i)
            signals.append(x)
        require(sorted(len(idx) for _, idx, _ in groups.values()) == [10, 132, 418, 1688], "camel grids")
        m["sample_id"] = m.sample_id.str.split("::").str[-1]
        require(m.sample_id.nunique() == 749, "camel key collision")
        m["observation_id"] = m.sample_id + ":" + m.file_name
        m = m.drop(columns=["package_file", "size_bytes", "sha256"]).rename(columns={"split": "split_original"})
        blocks = []
        for j, (axis, idx, values) in enumerate(groups.values(), 1):
            # The ten rounded exports have repeated wavenumbers. Keep every intensity,
            # using its original one-based channel position instead of inventing coordinates.
            if j == 3:
                require(len(idx) == 10 and np.unique(axis).size == 901 and (np.diff(axis) >= 0).all(), "camel rounded coordinates")
                axis = np.arange(1, len(axis) + 1)
            blocks.append((f"ATR grid {j}", np.asarray(values), axis, m.iloc[idx].reset_index(drop=True)))
        return blocks


_MILK_MODES = {"Multi SE14": (1100, 1350), "Multi_new SE20": (1550, 1950), "Multi SE25": (2000, 2450), "Reflection SE20": (1550, 1950)}


def _milk_index(path):
    with ZipFile(path) as z:

        def sheet(name):
            return pd.read_excel(io.BytesIO(z.read(name)), sheet_name="Sheet1")

        ref = sheet("SmartFarm_Valio_reference_data.xls")
        keys = ["Eläinnumero", "Päivämäärä", "Lypsykerta"]
        require(len(ref) == 302 and not ref.duplicated(keys).any(), "Valio reference keys")
        ref["session"] = ref["Päivämäärä"].dt.strftime("%d%m%Y_") + ref["Lypsykerta"].astype(str)
        ref["cow"] = "N" + ref["Eläinnumero"].astype(str)
        keep = ["session", "cow", "Rasva %", "Valkuainen %", "Laktoosi %", "Kuiva-aine(TS) %", "Urea mg/100ml", "Solut 1000/ml"]
        ref = ref[keep].copy()
        ref.columns = ["session", "cow", "fat", "crude_protein", "lactose", "total_solids", "urea", "cell_count"]
        require(np.isfinite(ref.iloc[:, 2:].to_numpy(float)).all(), "Valio reference masks")
        notes = []
        for session in sorted(ref.session.unique()):
            log = sheet("Measurement notes_" + session + ".xlsx")
            log = log.loc[log.Measurement.ne("Final Reference") & log.Sample.notna()].copy()
            log["session"] = session
            log["cow"] = log.Sample.str.strip()
            log = log[["session", "cow", "Measurement", "Incubation started", "Measurement started", "Lamp temp", "Ref recording"]]
            log.columns = ["session", "cow", "measurement_number", "incubation_start", "measurement_start", "lamp_temp", "reference_time"]
            notes.append(log)
        return ref.merge(pd.concat(notes), on=["session", "cow"], how="inner", validate="1:1")


def _milk(files):
    paired = _milk_index(files["Measurement notes.zip"])
    arrays = {mode: [] for mode in _MILK_MODES}
    samples = []
    skipped = set()
    for name in sorted(files):
        if name == "Measurement notes.zip":
            continue
        session = name.removeprefix("Spectra_").removesuffix(".zip")
        with ZipFile(files[name]) as z:
            cows = sorted({n.split("_")[0] for n in z.namelist()})
            expected = {f"{cow}_{mode}.{ext}" for cow in cows for mode in _MILK_MODES for ext in ("txt", "sbm")}
            if session == "19092019_1":
                # The last session also includes the two concatenated records documented by the authors.
                for mode in _MILK_MODES:
                    for ext in ("txt", "sbm"):
                        combined = f"N599_532_{mode}.{ext}"
                        expected.add(combined)
                        separate = [np.loadtxt(z.open(f"{cow}_{mode}.{ext}")) for cow in ("N599", "N532")]
                        require(np.array_equal(np.loadtxt(z.open(combined)), np.vstack(separate)), "milk concatenation mismatch")
            require(len(z.namelist()) == len(expected) and set(z.namelist()) == expected, "milk spectral inventory")
            for cow in cows:
                sample = paired.loc[paired.session.eq(session) & paired.cow.eq(cow)]
                if sample.empty:
                    skipped.add((session, cow))
                    continue
                samples.append(sample)
                for mode, (start, end) in _MILK_MODES.items():
                    axis = np.arange(start, end + 1, 2)
                    pair = []
                    for ext in ("txt", "sbm"):
                        matrix = np.loadtxt(z.open(f"{cow}_{mode}.{ext}"))
                        require(matrix.shape == (21, len(axis)) and np.array_equal(matrix[0], axis), "milk spectral dimensions")
                        require(np.isfinite(matrix).all() and np.any(matrix[1:] != 0, axis=1).all(), "milk spectral masks")
                        pair.append(matrix[1:])
                    arrays[mode].append(pair)
    require(skipped == {("17092019_2", "N590"), ("18092019_2", "N683"), ("19092019_1", "N638")} and len(samples) == 295, "milk matched samples")
    m = pd.concat(samples, ignore_index=True)
    m["sample_id"] = m.session + ":" + m.cow
    m = m.loc[m.index.repeat(20)].reset_index(drop=True)
    m["replicate_order"] = np.tile(np.arange(1, 21), len(samples))
    blocks = []
    for mode, (start, end) in _MILK_MODES.items():
        labels = m.copy()
        labels["observation_id"] = labels.sample_id + ":" + mode + ":" + labels.replicate_order.astype(str)
        axis = np.arange(start, end + 1, 2)
        for j, ext in enumerate(("txt", "sbm")):
            x = np.vstack([pair[j] for pair in arrays[mode]])
            blocks.append((mode + " " + ext, x, axis, labels))
    return blocks


_OIL_BLOCKS = {
    "NIR8mm1A": (100, 11512),
    "NIR24mm1A": (300, 11616),
    "MIR1A": (100, 3423),
    "Raman1A": (100, 1340),
    "NIR2mm1B": (100, 11615),
    "NIR24mm1B": (100, 11615),
    "Raman2": (215, 1044),
    "ATRPure3": (356, 6921),
    "ATRAdulteration3": (120, 6921),
}


def _oils(files):
    dictionary = pd.read_csv(files["OilClassKey.csv"]).set_index("Class Number")["Class Name"]
    require(dictionary.index.to_list() == list(range(1, 20)), "oil dictionary")
    controls = {}
    blocks = []
    for name, shape in _OIL_BLOCKS.items():
        data = pd.read_csv(files[name + ".csv"], float_precision="round_trip")
        fields = {"ATRPure3": ["Class"], "ATRAdulteration3": ["EVOO", "Almond", "Canola", "Corn"]}.get(name, ["Class", "PeroxideValue"])
        require(list(data.columns[: len(fields)]) == fields, "oil header")
        m = data[fields].copy()
        x = data.iloc[:, len(fields) :].to_numpy(float)
        axis = data.columns[len(fields) :].to_numpy(float)
        require(x.shape == shape, "oil dimensions")
        missing = np.isnan(x).all(axis=1)
        require((np.flatnonzero(missing) + 2).tolist() == {"NIR24mm1A": [78, 79], "Raman1A": [76]}.get(name, []), "oil missing spectra")
        m["file_row"] = np.arange(2, len(m) + 2)
        m["observation_id"] = name + ":" + m.file_row.astype(str)
        group = name[-2:] if name.endswith(("1A", "1B")) else name[-1]
        m["collection"] = group
        m["collection_year"] = {"1A": 2016, "1B": 2019, "2": 2016, "3": 2020}[group]
        if name.startswith("NIR"):
            m["path_mm"] = float(name[3:-4])
        elif name == "MIR1A":
            m["path_mm"] = 0.05
        if group == "3":
            if name == "ATRPure3":
                m["class_name_key"] = m.Class.map(dictionary)
                require(m.class_name_key.notna().all() and m.Class.nunique() == 18, "oil ATR classes")
            else:
                require(m[fields].sum(axis=1).eq(100).all() and m[fields[1:]].gt(0).sum(axis=1).eq(1).all(), "oil blend composition")
        else:
            labels = m[fields]
            valid = np.isfinite(m.PeroxideValue)
            require((~valid).sum() == int(group == "1B") and m.loc[valid, "PeroxideValue"].gt(0).all(), "oil titration mask")
            if group == "1A":
                reference = controls.setdefault(group, labels)
                require(len(reference.drop_duplicates()) == 100, "oil collection 1A references")
                repetitions = 3 if name == "NIR24mm1A" else 1
                require(labels.equals(reference.loc[reference.index.repeat(repetitions)].reset_index(drop=True)), "oil collection 1A pairing")
                m["replicate_order"] = m.groupby(fields).cumcount() + 1
            if group == "1B":
                require(labels.equals(controls.setdefault(group, labels)) and len(labels.drop_duplicates()) == 89, "oil collection 1B pairing")
            if group == "2":
                require(labels.ne(labels.shift()).any(axis=1).sum() == 53 and len(labels.drop_duplicates()) == 52, "oil collection 2 runs")
            # Table I has no gap, unlike the deposited classes in sets 1 and 2.
            # Do not silently shift codes or infer bottle identities from the assay.
            require(4 not in set(m.Class) and m.Class.min() == 1 and m.Class.max() == (19 if group == "2" else 20), "oil class gap")
            m["class_name_key"] = m.Class.where(m.Class.lt(4)).map(dictionary)
        blocks.append((name, x[~missing], axis, m.loc[~missing].reset_index(drop=True)))
    return blocks


def read_blocks(paths: list[Path], spec: dict) -> list:
    """Load each native block, preserving separate grids and shared sample keys."""
    files = {p.name: p for p in paths}
    require(len(files) == len(paths), "ambiguous input files")
    layout = spec["layout"]
    if layout == "aged_oils":
        blocks = _oils(files)
    elif layout == "mems_milk":
        blocks = _milk(files)
    elif layout == "plant_drinks":
        blocks = _drinks(files)
    else:
        (path,) = paths
        reader = {"camel": _camel, "venus_golden": _apples, "chocolate": _chocolate}.get(layout)
        if reader is None:
            raise ValueError("unknown food source")
        blocks = reader(path)
    for _, x, axis, m in blocks:
        require(x.shape == (len(m), len(axis)) and np.isfinite(x).all(), "invalid spectral block")
        require(np.isfinite(axis).all() and (np.all(np.diff(axis) > 0) or np.all(np.diff(axis) < 0)), "invalid spectral grid")
        require(m.observation_id.notna().all() and m.observation_id.is_unique, "invalid observation keys")
    return cast(list, blocks)
