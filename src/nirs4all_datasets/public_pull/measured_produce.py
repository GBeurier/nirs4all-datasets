"""Read versioned food measurements at their original observation grain."""

from __future__ import annotations

import hashlib
import io
import re
from pathlib import Path
from typing import cast
from zipfile import ZipFile

import numpy as np
import pandas as pd

from nirs4all_datasets.public_pull.measured import keyed, require, spectrum, table


def _shrimp(path):
    with ZipFile(path) as archive:
        data = table(archive.open("codes_data/data/Meanspectra.csv"))
    fields = ["sample no.", "dataset type", "Storage day", "TVB-N", "Freshness label"]
    require(data.columns[:5].tolist() == fields, "shrimp reference schema")
    x, axis = spectrum(data, 5)
    require(x.shape == (256, 443) and np.array_equal(axis, np.arange(1, 444)), "shrimp band indices")
    m = data[fields].copy()
    m.columns = ["sample_number", "partition_code", "storage_day", "tvb_n", "freshness"]
    # Preserve the repeated number 184. Row 187 does not assert sample 186.
    expected = np.arange(1, 257)
    expected[185] = 184
    require(np.array_equal(m.sample_number.astype(int), expected), "unexpected shrimp sample numbers")
    m["csv_row"] = np.arange(2, 258)
    m["reading"] = "mean:" + m.csv_row.astype(str)
    m["storage_day"] = m.storage_day.astype(int)
    m["tvb_n"] = m.tvb_n.astype(float)
    require(np.isfinite(m.tvb_n).all() and m.storage_day.value_counts().to_dict() == dict.fromkeys(range(8), 32), "shrimp day or TVB-N")
    require(m.groupby(["partition_code", "freshness"]).size().to_dict() == {("0", "0"): 70, ("0", "1"): 58, ("1", "0"): 69, ("1", "1"): 59}, "shrimp labels")
    return [("Shrimp mean spectra", x, axis, keyed(m, "reading", False))]


def _coconut(path):
    data = pd.read_excel(path, sheet_name="Raw data", engine="openpyxl")
    require(data.columns[:2].tolist() == ["Coconut milk type", "Add water (%)"], "coconut milk labels")
    x, axis = spectrum(data, 2)
    require(x.shape == (42, 729) and np.allclose(axis[[0, -1]], [2501.4232792, 4000.2184615], rtol=0, atol=1e-7), "coconut wavelengths")
    require(np.allclose(np.diff(1e7 / axis), -2.057501, rtol=0, atol=2e-6), "coconut reciprocal grid")
    m = data.iloc[:, :2].copy()
    m.columns = ["milk_type", "added_water"]
    types = ("Coconut milk from traditional market", "Instant coconut milk ")
    require(m.groupby(["milk_type", "added_water"]).size().to_dict() == {(t, w): 7 for t in types for w in (0, 10, 20)}, "coconut design")
    m["worksheet_row"] = np.arange(2, 44)
    m["reading"] = "milk:" + m.worksheet_row.astype(str)
    return [("Coconut milk FTIR", x, axis, keyed(m, "reading", False))]


def _olive(path):
    rows, values, controls = [], [], {}
    axis = None
    with ZipFile(path) as archive:
        for member in sorted(archive.namelist()):
            if member.endswith("/"):
                continue
            with archive.open(member) as stream:
                require(stream.readline().strip() == b"Wavelength,Intensity", "EVOO header")
                pair = np.loadtxt(stream, delimiter=",")
            require(pair.shape == (1024, 2) and np.isfinite(pair).all() and (np.diff(pair[:, 0]) < 0).all(), "EVOO acquisition")
            match = re.fullmatch(r"Journal Data/Oil_([A-E])/\1-(\d+)d (2022 December 0[56] \d\d_\d\d_\d\d)[.]csv", member)
            if not match:
                controls[member] = pair
                continue
            oil, day, stamp = match.groups()
            if axis is None:
                axis = pair[:, 0]
            require(np.array_equal(pair[:, 0], axis), "EVOO wavelength mismatch")
            rows.append((oil, int(day), stamp, f"{oil}-{day}d"))
            values.append(pair[:, 1])
    require(set(controls) == {"Journal Data/Sensor Signal 2022 November 29 09_53_24.csv", "Journal Data/TransmittanceData_CWL525_Grating1200_Slit25_Frames15.csv"}, "EVOO auxiliary files")
    require(all(np.allclose(axis, pair[:, 0], rtol=0, atol=5.1e-8) for pair in controls.values()), "EVOO control grids")
    m = pd.DataFrame(rows, columns=["oil_code", "ageing_days", "file_timestamp", "reading"])
    require(set(m.reading) == {f"{oil}-{day}d" for oil in "ABCDE" for day in (0, 4, 9, 18, 27, 53)}, "EVOO oil-day coverage")
    return [("Olive oil Raman", np.asarray(values), axis, keyed(m, "reading"))]


def _apples(path):
    import nirs4all_formats as formats
    from scipy.io import loadmat

    with ZipFile(path) as a:
        names = a.namelist()
        root = "NIR spectral dataset and soluble solids content of/"
        keys = [f"{i:03d}n{side}" for i in range(1, 121) for side in range(2)]
        files = {suffix: {Path(n).stem: n for n in names if n.endswith(suffix)} for suffix in (".0", ".csv")}
        for suffix, members in files.items():
            require(sum(n.endswith(suffix) for n in names) == 240 and sorted(members) == keys, "apple OPUS and CSV key coverage")
        arrays = {}
        labels = {}
        for folder, shape in (("apple1", (381, 1037)), ("apple2", (240, 8296))):
            arrays[folder] = loadmat(a.open(root + folder + "/apple.mat"), variable_names=["apple"])["apple"]
            labels[folder] = pd.read_excel(a.open(root + folder + "/applessc.xlsx"), header=None, engine="openpyxl").to_numpy(float)
            require(arrays[folder].shape == shape and labels[folder].shape == (shape[0], 1) and np.isfinite(labels[folder]).all(), "apple matrix and label vectors")

        ref = pd.read_excel(a.open(root + "apple2/苹果SSC.xlsx"), header=None, dtype=object, engine="openpyxl")
        require(ref.iloc[:, 0].tolist()[1:] == ["n0", "n1"] and ref.iloc[0, 1:].tolist() == [f"{i:03d}" for i in range(1, 121)], "apple SSC keys")
        ssc = ref.iloc[1:, 1:].to_numpy(float).T.ravel()
        require(np.array_equal(ssc, labels["apple2"].ravel()), "apple SSC key and label vector disagree")

        axis = None
        stamps = []
        for j, key in enumerate(keys):
            name = files[".0"][key]
            (rec,) = formats.open_bytes(Path(name).name, a.read(name))
            signal = rec["signals"]["absorbance"]
            params = rec["metadata"]["bruker_opus_signal_params"]
            acquisition = rec["metadata"]["bruker_opus_params"]
            require(params["reference_spectrum"]["parameters"]["NPT"] == 8302 and params["absorbance"]["parameters"]["NPT"] == 8296, "apple OPUS point counts")
            require(signal["axis"]["unit"] == "cm-1" and acquisition["block_20_instrument_parameters"]["parameters"]["INS"] == "MPA", "apple OPUS instrument")
            stamps.append(params["absorbance"]["parameters"]["DAT"] + " " + params["absorbance"]["parameters"]["TIM"])
            xy = np.loadtxt(a.open(files[".csv"][key]), delimiter=",", usecols=(0, 1))
            require(xy.shape == (8296, 2) and (np.diff(xy[:, 0]) > 0).all(), "apple CSV grid")
            if axis is None:
                axis = xy[:, 0]
            require(np.array_equal(axis, xy[:, 0]) and np.allclose(axis, signal["axis"]["values"][::-1], atol=6e-11, rtol=0), "apple OPUS and CSV axis mismatch")
            require(np.array_equal(xy[:, 1], arrays["apple2"][j]) and np.allclose(xy[:, 1], signal["values"][::-1], atol=6e-15, rtol=0), "apple OPUS, CSV and MAT mismatch")

    m = pd.DataFrame({"reading": keys, "sample_id": ["apple2:" + k[:3] for k in keys], "reading_code": [k[3:] for k in keys], "acquired": stamps, "ssc": ssc})
    # The first matrix lacks fruit identifiers and a physical axis. Keep the unkeyed vector separate.
    old = pd.DataFrame({"matrix_row": np.arange(1, 382), "unkeyed_ssc": labels["apple1"].ravel()})
    old["reading"] = "apple1:" + old.matrix_row.astype(str)
    return [
        ("Apple 2 absorbance", arrays["apple2"], axis, keyed(m, "reading", False)),
        ("Apple 1 matrix", arrays["apple1"], np.arange(1, 1038), keyed(old, "reading", False)),
    ]


def _glucans(path):
    import openpyxl

    with ZipFile(path) as a:
        book = openpyxl.load_workbook(io.BytesIO(a.read("FTIR_data_alex_k_030721.xlsm")), read_only=True, data_only=True, keep_links=False, keep_vba=False)
    try:
        records = book["Transpose"].iter_rows(min_row=3, max_row=54, min_col=3, max_col=3580, values_only=True)
        header = next(records)
        require(header[0] == "Frequency", "glucan frequency header")
        axis = np.asarray(header[1:], dtype=float)
        labels, values = zip(*[(r[0], r[1:]) for r in records], strict=True)
        x = np.asarray(values, dtype=float)
        original = np.asarray(list(book["FTIR_excel_data"].iter_rows(max_row=3577, max_col=52, values_only=True)), dtype=float)
        require(np.array_equal(original[:, 0], axis) and np.array_equal(original[:, 1:].T, x), "glucan transposed and primary data disagree")
        require(tuple(next(book["Normalised_data"].values)[1:52]) == labels, "glucan labels disagree")
    finally:
        book.close()
    require(x.shape == (51, 3577) and (np.diff(axis) < 0).all() and (axis[0], axis[-1]) == (3998.46415, 549.71649), "glucan grid")
    m = pd.DataFrame({"native_label": labels})
    m[["extract_label", "scan", "suffix"]] = m.native_label.str.extract(r"^(.+) scan ([123])[.](\d+)$")
    require(not m.isna().any().any(), "glucan scan labels")
    m["extract_group"] = m.extract_label.replace({"Amanita caesara": "Amanita caesarea"})
    m["material"] = np.where(m.extract_label.str.endswith((" wheat", " oat", " barley")), "cereal", "mushroom")
    m["extraction"] = m.material.map({"cereal": "hot water", "mushroom": "alkaline"})
    require(m.groupby("extract_group").scan.nunique().eq(3).all() and m.material.value_counts().to_dict() == {"cereal": 27, "mushroom": 24}, "glucan triplicates")
    return [("Glucan extracts", x, axis, keyed(m, "native_label", False))]


def _milk_archive(a, manifest):
    root = "Measurement_Paper1_Repository_CORRECTED/"
    inventory = "12_Manifest_and_Logs/FILE_MANIFEST_SHA256.csv"
    require(a.read(root + inventory) == manifest, "milk manifest mismatch")
    rows = pd.read_csv(io.BytesIO(manifest))
    actual = [n for n in a.namelist() if not n.endswith("/")]
    expected = [root + p for p in [inventory, *rows.relative_path]]
    require(len(rows) == 181 and rows.relative_path.is_unique and sorted(actual) == sorted(expected), "milk manifest coverage")
    for row in rows.itertuples():
        data = a.read(root + row.relative_path)
        require(len(data) == row.size_bytes and hashlib.sha256(data).hexdigest() == row.sha256, "milk member integrity")

    matrices = {}
    seen = 0
    for name in sorted(actual):
        if not re.search(r"/(Calibration|Fixed|Warming)Spectra_\d+_.*_LONG[.]csv$", name):
            continue
        frame = pd.read_csv(a.open(name))
        seen += 1
        require(frame.wavenumber_units.eq("cm^-1").all() and frame.absorbance_units.eq("AU").all(), "milk spectrum units")
        condition = frame.condition.iloc[0] if "condition" in frame else "calibration"
        key = "source_scan_label" if "condition" in frame else "sample_id"
        separate = "FixedSpectra_" in name and "_PhosCov_" in name
        if "_FullMIR_" in name or separate:
            matrices[(condition, separate)] = frame
        else:
            # Exclude only exact subwindows of the same acquisition.
            fields = [key, "wavenumber_cm_1", "absorbance_AU"]
            joined = frame[fields].merge(matrices[(condition, False)][fields], on=fields, validate="1:1")
            require(len(joined) == len(frame), "milk window mismatch")
    require(seen == 29 and len(matrices) == 6, "milk spectra inventory")
    ref = pd.read_csv(a.open(root + "01_Calibration/Calibration_Formulations_and_Kjeldahl.csv"))
    ref.columns = ref.columns.str.lower()
    raw = pd.read_csv(a.open(root + "02_Raw_Spectra/LowSolids_Warming_Raw_ATR_MIR_FullRange_2_5_8_11_14_17_20C.csv"))
    return matrices, ref, raw


def _milk_matrix(frame, shape):
    n, width = shape
    require(len(frame) == n * width and np.array_equal(frame.source_column_1based, np.tile(np.arange(1, width + 1), n)), "milk spectral layout")
    grid = frame.wavenumber_cm_1.to_numpy().reshape(shape)
    require((np.diff(grid[0]) < 0).all() and (grid == grid[0]).all(), "milk axis")
    m = frame.drop(columns=["source_column_1based", "wavenumber_cm_1", "absorbance_AU", "source_mat_sha256", "wavenumber_units", "absorbance_units"])
    require(m.equals(m.iloc[::width].loc[m.index // width * width].reset_index(drop=True)), "inconsistent milk scan metadata")
    m = m.iloc[::width].reset_index(drop=True)
    return frame.absorbance_AU.to_numpy().reshape(shape), grid[0], m


def _milk(paths):
    require(len(paths) == 2, "milk requires manifest and archive")
    manifest, archive = sorted(paths, key=lambda p: p.stat().st_size)
    with ZipFile(archive) as a:
        matrices, ref, raw = _milk_archive(a, manifest.read_bytes())
    x, axis, m = _milk_matrix(matrices["calibration", False], (8, 1654))
    require(set(m.sample_id) == {f"S{i}W" for i in [1, 2, 3, 4, 5, 6, 7, 9]}, "milk calibration IDs")
    require(m.kjeldahl_method_code.eq("PROT010201").all() and m.nitrogen_to_protein_factor.eq(6.38).all(), "milk protein method")
    require(len(m.merge(ref, on=list(ref), validate="1:1")) == len(ref) == 8 and np.isfinite(m.kjeldahl_protein_percent).all(), "milk reference and spectra disagree")
    comparator = m.loc[m.sample_id == "S2W", "kjeldahl_protein_percent"].item()
    blocks = [("Skim milk calibration", x, axis, keyed(m, "instrument_row_label", False))]
    for separate, width, family in [(False, 1656, "TS0506"), (True, 20, "TS0486")]:
        d = pd.concat([matrices[t, separate] for t in ("Refrigerated", "Ambient")], ignore_index=True)
        x, axis, m = _milk_matrix(d, (6, width))
        require(m.condition_temperature_C.tolist() == [4.1] * 3 + [20.7] * 3 and m.technical_scan_number.tolist() == [1, 2, 3] * 2, "milk fixed design")
        require(m.source_scan_family.eq(family).all() and m.equilibration_minutes.eq(60).all(), "milk fixed acquisition")
        m["sample_id"] = "fixed_preparation"
        blocks.append(("Skim milk fixed " + family, x, axis, keyed(m, "source_scan_label", False)))
    x, axis, m = _milk_matrix(matrices["passive_warming", False], (7, 1654))
    milestones = [2, 5, 8, 11, 14, 17, 20]
    require(m.scan_temperature_C.tolist() == milestones and m.sequential_scan_number.tolist() == list(range(1, 8)), "milk warming sequence")
    require(raw.columns.tolist() == ["Wavenumber_cm_1", *[f"Absorbance_{t}C_AU" for t in milestones]], "milk warming schema")
    require(np.allclose(raw.to_numpy().T, np.vstack((axis, x)), rtol=0, atol=1e-10), "milk warming matrix")
    m["sample_id"] = m.physical_preparation_id
    blocks.append(("Skim milk warming", x, axis, keyed(m, "source_scan_label", False)))
    for _, _, _, meta in blocks[1:]:
        require(meta.nominal_formulation_id.eq("S2W").all() and meta.powder_to_water_ratio_percent.eq(5.06).all(), "milk formulation")
        require(meta.formulation_associated_protein_comparator_percent.eq(comparator).all() and "kjeldahl_protein_percent" not in meta, "milk comparator")
    return blocks


def read_blocks(paths: list[Path], spec: dict) -> list:
    """Return original spectral grids and metadata, validating each version-specific design."""
    readers = {"shrimp": _shrimp, "coconut": _coconut, "olive": _olive, "apples": _apples, "glucans": _glucans}
    reader = readers.get(spec["layout"])
    if spec["layout"] == "skim_milk":
        blocks = _milk(paths)
    else:
        if reader is None:
            raise ValueError("unknown produce layout")
        (path,) = paths
        blocks = reader(path)
    require(all(np.isfinite(x).all() and np.isfinite(axis).all() for _, x, axis, _ in blocks), "invalid food spectrum")
    return cast(list, blocks)
