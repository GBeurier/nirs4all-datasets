"""Read postharvest spectra, keeping acquisition and physical keys separate."""

import csv
import hashlib
import io
import json
import re
import struct
from pathlib import Path, PurePosixPath
from zipfile import ZipFile

import numpy as np
import pandas as pd
from scipy.io import loadmat, whosmat


def _check(ok, message):
    if not ok:
        raise ValueError(message)


def _members(archive, limit):
    names = archive.namelist()
    _check(
        len(names) == len(set(names)) and len(names) <= 3000, "Invalid archive index"
    )
    for name in names:
        key = PurePosixPath(name)
        _check(
            not key.is_absolute()
            and ".." not in key.parts
            and ":" not in name
            and "\\" not in name,
            "Unsafe member",
        )
    _check(sum(m.file_size for m in archive.infolist()) <= limit, "Archive size")
    return names


def _bytes(archive, name, limit=24_000_000):
    _check(archive.getinfo(name).file_size <= limit, "Oversized member")
    return archive.read(name)


def _workbook(data):
    with ZipFile(io.BytesIO(data)) as book:
        _members(book, 160_000_000)
    return io.BytesIO(data)


def _block(name, x, axis, meta):
    x = np.asarray(x, dtype=float)
    axis = np.asarray(axis, dtype=float)
    meta = pd.DataFrame(meta).reset_index(drop=True)
    _check(x.shape == (len(meta), len(axis)) and len(meta) > 0, "Invalid dimensions")
    _check(np.isfinite(axis).all() and (np.diff(axis) > 0).all(), "Invalid axis")
    _check(np.isfinite(x).all(), "Missing or non-finite spectra")
    _check(
        meta.observation_id.is_unique and not meta.isna().any().any(),
        "Invalid metadata",
    )
    return name, x, axis, meta


def _dose(label):
    return (
        float(label[:-1])
        if isinstance(label, str) and label.endswith("%")
        else 100 * float(label)
    )


def _spice_meta(ids, labels, code, material):
    rows = []
    for key, label in zip(ids, labels, strict=True):
        match = re.fullmatch(code + r"(\d+)S(\d{2})", key)
        _check(match and abs(int(match[1]) - _dose(label)) < 1e-10, "Conflicting dose")
        percent = int(match[1])
        rows.append(
            {
                "observation_id": key,
                "sample_id": key,
                "series": code,
                "adulterant": material if percent else "pure",
                "fraction_pct": percent,
            }
        )
    return pd.DataFrame(rows)


def _turmeric(archive, names):
    blocks = []
    for name, suffix, start in (
        ("atr", "/FTIR_Data.csv", 1),
        ("hunterlab", "/Hunter_Lab_colorimeter.csv", 4),
    ):
        (member,) = [f for f in names if f.endswith(suffix)]
        df = pd.read_csv(io.BytesIO(_bytes(archive, member)))
        stop = df.columns.get_loc("Target")
        _check(df.iloc[:, stop + 1 :].isna().all().all(), "Unexpected trailing columns")
        meta = _spice_meta(df.iloc[:, 0], df.Target, "T", "wheat_flour")
        if start == 4:
            meta["observation_id"] = "hunterlab_" + meta.sample_id
            for field in ("L", "a", "b"):
                meta["cie_" + field] = df[field + "*"]
        blocks.append(
            _block(name, df.iloc[:, start:stop], df.columns[start:stop], meta)
        )
    _check(
        set(blocks[0][3].sample_id) == set(blocks[1][3].sample_id), "Missing modality"
    )
    return blocks


def _cinnamon(archive, names):
    spectra, records = [], []
    grid = None
    for folder, code, material in (
        ("Peanut", "CP", "peanut_shell"),
        ("Walnut", "CW", "walnut_shell"),
        ("Wood_Dust", "CD", "wood_dust"),
    ):
        (member,) = [
            n for n in names if f"/{folder}/FTIR/" in n and n.endswith(".xlsx")
        ]
        df = pd.read_excel(_workbook(_bytes(archive, member)))
        _check(
            df.columns[0] == "sample_name" and df.columns[-1] == "category",
            "FTIR header",
        )
        axis = np.asarray(df.columns[1:-1], float)
        _check(grid is None or np.array_equal(grid, axis), "Different cinnamon axes")
        grid = axis
        spectra.append(df.iloc[:, 1:-1].to_numpy(float))
        records.append(_spice_meta(df.sample_name, df.category, code, material))
    meta = pd.concat(records, ignore_index=True)
    x = np.vstack(spectra)
    _check(
        not pd.DataFrame(x[meta.fraction_pct == 0]).duplicated().any(),
        "Repeated pure control",
    )
    return [_block("atr", x, grid, meta)]


def _burgers(archive, names):
    root = "Burger_Dataset/"
    frame = pd.read_csv(
        io.BytesIO(_bytes(archive, root + "microNIR/All_data.csv")),
        sep=";",
        decimal=",",
        skipinitialspace=True,
    ).dropna(how="all")
    end = frame.columns.get_loc("Instrument Serial Number")
    keys = frame.sample_code.str.extract(r"^(\d{5})-([1-5])\.sam$")
    meta = pd.DataFrame(
        {
            "observation_id": frame.sample_code,
            "sample_id": keys[0],
            "replicate": keys[1].astype(int),
            "protein_code": "P" + frame.sample_protein.astype(int).astype(str),
            "fraction_pct": frame.sample_percentage,
            "serial": frame.iloc[:, end],
            "temperature": frame.Temperature,
            "acquired": frame.Timestamp,
            "integration_time": frame["Integration Time"],
        }
    )
    _check(
        meta.groupby("sample_id").replicate.nunique().eq(5).all(),
        "Incomplete point series",
    )
    axis = [float(c.replace(",", ".")) for c in frame.columns[3:end]]
    base = root + "HSI/meanSpectra/"
    d = loadmat(io.BytesIO(_bytes(archive, base + "All_mean.mat")))
    means = []
    for label, p, percent in zip(
        d["allLabels"].ravel(),
        d["protein"].ravel(),
        d["percentage"].ravel(),
        strict=True,
    ):
        key = str(int(label))
        _check(label == int(label) and int(p) == p, "Invalid formulation")
        mask = root + f"HSI/gtruth/{key}-gtruth.png"
        _check(mask in names, "Missing source mask")
        means.append(
            {
                "observation_id": key,
                "sample_id": key,
                "protein_code": f"P{int(p)}",
                "fraction_pct": percent,
                "mask_member": mask,
            }
        )
    means = pd.DataFrame(means)
    fields = ["sample_id", "protein_code", "fraction_pct"]
    _check(
        set(meta[fields].itertuples(index=False, name=None))
        == set(means[fields].itertuples(index=False, name=None)),
        "Point and HSI keys disagree",
    )
    return [
        _block("micronir", frame.iloc[:, 3:end], axis, meta),
        _block("hsi", d["hsAll"], d["wv"].ravel(), means),
    ]


def read(paths, layout):
    """Load verified origins in manifest order without extracting archive trees."""
    if layout == "mushroom_caps":
        return _mushrooms(paths)
    if layout == "pitaya_storage":
        return _pitaya(paths)
    reader, limit = {
        "turmeric_wheat": (_turmeric, 1_200_000_000),
        "cinnamon_adulteration": (_cinnamon, 7_900_000_000),
        "beef_protein_patties": (_burgers, 8_300_000_000),
        "cocoa_scenes": (_cocoa, 15_800_000_000),
    }[layout]
    (path,) = paths
    with ZipFile(path) as archive:
        return reader(archive, _members(archive, limit))


def _mushrooms(paths):
    blocks = []
    seen = set()
    for j, path in enumerate(paths, 1):
        info = whosmat(path)
        fields = loadmat(path, variable_names=["Wavelengths", "Labels"])
        keys = [str(k).strip() for k in fields["Labels"].ravel()]
        axis = fields["Wavelengths"].ravel()
        _check(
            [k for k, _, _ in info] == keys + ["Labels", "Wavelengths"], "MAT labels"
        )
        spectra, meta = [], []
        with open(path, "rb") as stream:
            _check(stream.read(128).endswith(b"IM"), "Expected little-endian v5 MAT")
            for key, shape, dtype in info[:-2]:
                _check(
                    key not in seen and re.fullmatch(r"M\d{3}", key), "Ambiguous cube"
                )
                seen.add(key)
                h, w, bands = shape
                _check(
                    10 <= h <= 512
                    and 10 <= w <= 512
                    and bands == len(axis)
                    and dtype == "double",
                    "Unexpected cube dimensions",
                )
                # These MAT v5 files store each uncompressed double matrix in
                # Fortran order. Map just its payload after verifying the tags.
                tag, size = struct.unpack("<II", stream.read(8))
                stop = stream.tell() + size
                length = h * w * bands * 8
                _check(tag == 14 and size == length + 56, "Unexpected MAT record")
                stream.seek(stop - length - 12)
                _check(
                    stream.read(4) == key.encode()
                    and struct.unpack("<II", stream.read(8)) == (9, length),
                    "Invalid MAT payload",
                )
                cube = np.memmap(
                    path,
                    mode="r",
                    offset=stream.tell(),
                    dtype="<f8",
                    shape=shape,
                    order="F",
                )
                # The cap fills the centre. Background pixels are not zeros.
                r0, r1, c0, c1 = h * 2 // 5, h * 3 // 5, w * 2 // 5, w * 3 // 5
                roi = cube[r0:r1, c0:c1]
                spectra.append(roi.mean(axis=(0, 1), dtype=np.float64))
                meta.append(
                    {
                        "observation_id": key,
                        "sample_id": key,
                        "rows": h,
                        "columns": w,
                        "row_start": r0,
                        "row_stop": r1,
                        "column_start": c0,
                        "column_stop": c1,
                        "pixel_count": (r1 - r0) * (c1 - c0),
                    }
                )
                stream.seek(stop)
        blocks.append(_block(f"caps_{j}", spectra, axis, meta))
    return blocks


def _pitaya(paths):
    manifest = Path(paths[2]).read_bytes()
    records = list(csv.DictReader(io.StringIO(manifest.decode()), delimiter="\t"))
    with open(paths[4], "rb") as stream:
        _check(
            hashlib.file_digest(stream, "sha256").hexdigest()
            == Path(paths[3]).read_text().split()[0],
            "Pitaya checksum",
        )
    with ZipFile(paths[4]) as archive:
        names = _members(archive, 2_100_000_000)
        _check(manifest == _bytes(archive, "file_manifest.tsv"), "Manifest mismatch")
        inventory = {n for n in names if n.startswith("data/") and not n.endswith("/")}
        _check(
            len(records) == len(inventory)
            and {r["path"] for r in records} == inventory,
            "Incomplete pitaya inventory",
        )
        sheets = {}
        for record in records:
            name = record["path"]
            _check(
                archive.getinfo(name).file_size == int(record["bytes"]), "Member length"
            )
            if name.endswith(
                ("/Matriz do NIR PLS_DA.xlsx", "/Dados dias 14 21 e 24.xlsx")
            ):
                data = _bytes(archive, name, 5_000_000)
                _check(
                    hashlib.sha256(data).hexdigest() == record["sha256"],
                    "Workbook checksum",
                )
                sheets[name.split("/")[-1]] = _workbook(data)

    book = pd.read_excel(
        sheets["Matriz do NIR PLS_DA.xlsx"], sheet_name=["Sheet1", "Cal", "Val"]
    )
    df = book["Sheet1"]
    _check(list(df.columns[230:234]) == ["ss", "pH", "TTA", "PHE"], "Pitaya responses")
    ids = df.iloc[:, 0].str.strip(" '").str.replace("(R1-R2-R3-R4-R5)", "", regex=False)
    parts = ids.str.extract(r"^(T\d{2})(?:t(\d{2}))?PIT\d{2}$")
    _check(parts[1].fillna("00").astype(int).eq(df.Dia).all(), "Storage day mismatch")
    partition = {}
    for role in ["Cal", "Val"]:
        for row in (
            book[role]
            .iloc[:, :230]
            .dropna(how="all")
            .itertuples(index=False, name=None)
        ):
            _check(row[0] not in partition, "Overlapping source partitions")
            partition[row[0]] = (role, row[1:])
    _check(set(df.iloc[:, 0]) == set(partition), "Missing source partition")
    _check(
        np.allclose(
            df.iloc[:, 1:230],
            [partition[k][1] for k in df.iloc[:, 0]],
            rtol=0,
            atol=1e-12,
        ),
        "Source partition mismatch",
    )
    _check(
        np.allclose(df.ss / df.TTA, df.iloc[:, 234], rtol=0, atol=1e-10),
        "Ratio mismatch",
    )
    meta = pd.DataFrame(
        {
            "observation_id": ids,
            "sample_id": ids,
            "storage_day": df.Dia,
            "temperature_code": parts[0],
            "source_split": [partition[k][0] for k in df.iloc[:, 0]],
            "ss": df.ss,
            "pH": df.pH,
            "TTA": df.TTA,
            "PHE": df.PHE,
            "ss_tta_ratio": df.iloc[:, 234],
        }
    )
    avg = _block("mean", df.iloc[:, 2:230], df.columns[2:230], meta)
    readings = pd.read_excel(
        sheets["Dados dias 14 21 e 24.xlsx"],
        sheet_name=[f"Dados base dia {d}" for d in (14, 21, 25)],
    )
    raw = pd.concat(readings.values(), ignore_index=True)
    keys = raw.Samples.str.strip(" '")
    samples = keys.str.extract(r"^(.+)R([1-5])$")
    axis = np.asarray(raw.columns[1:], float)
    _check(np.array_equal(axis.round(), avg[2]), "Replicate grid mismatch")
    values = raw.iloc[:, 1:].to_numpy(float)
    for k, group in samples.groupby(0):
        j = ids[ids == k].index.item()
        _check(
            len(group) == 5
            and group[1].nunique() == 5
            and np.allclose(
                values[group.index].mean(axis=0), avg[1][j], rtol=0, atol=1e-12
            ),
            "Replicate mean mismatch",
        )
    reps = meta.set_index("sample_id").loc[samples[0]].reset_index(drop=True)
    reps["sample_id"] = samples[0]
    reps["observation_id"] = keys
    reps["replicate"] = samples[1].astype(int)
    return [avg, _block("points", values, axis, reps)]


def _cubert(raw, axis):
    # The source TIFF has one uncompressed, interleaved uint16 strip and
    # more channels than standard RGB image readers can expose.
    _check(raw[:4] == b"II*\0", "Expected little-endian TIFF")
    pos = struct.unpack_from("<I", raw, 4)[0]
    tags = {}
    for j in range(struct.unpack_from("<H", raw, pos)[0]):
        tag, _kind, n, value = struct.unpack_from("<HHII", raw, pos + 2 + j * 12)
        tags[tag] = (n, value)
    for tag, expected in {
        256: 290,
        257: 275,
        259: 1,
        274: 1,
        277: 51,
        279: 8134500,
        284: 1,
    }.items():
        _check(tags[tag] == (1, expected), "Unsupported TIFF layout")
    n, start = tags[333]
    wavelengths = [float(v) for v in re.findall(rb"(\d+)nm", raw[start : start + n])]
    _check(np.array_equal(wavelengths, axis), "TIFF wavelengths")
    for tag, value in [(258, 16), (339, 1)]:
        _check(
            tags[tag][0] == 51
            and struct.unpack_from("<51H", raw, tags[tag][1]) == (value,) * 51,
            "TIFF dtype",
        )
    n, offset = tags[273]
    _check(n == 1, "TIFF strips")
    return np.frombuffer(raw, "<u2", count=275 * 290 * 51, offset=offset).reshape(
        275, 290, 51
    )


def _windows(boxes, h, w):
    result = []
    for label, x, y, width, height in boxes:
        _check(
            label in (0, 1, 2)
            and 0 <= x <= 1
            and 0 <= y <= 1
            and 0 < width <= 1
            and 0 < height <= 1,
            "Invalid cocoa annotation",
        )
        top = max(0, int((y - height / 4) * h))
        bottom = min(h, int((y + height / 4) * h))
        left = max(0, int((x - width / 4) * w))
        right = min(w, int((x + width / 4) * w))
        _check(top < bottom and left < right, "Empty window")
        result.append((top, bottom, left, right))
    return result


def _scene_mean(archive, root, state, camera, axis, shape):
    annotations = root + f"/annotations_{state}.txt"
    data = _bytes(archive, annotations, 100_000)
    boxes = np.loadtxt(io.BytesIO(data), ndmin=2)
    h, w, b = shape
    windows = _windows(boxes, h, w)
    base = root + "/hsi_" + state
    if camera == "specim_iq":
        header = _bytes(archive, base + ".hdr", 16_000).decode()
        for field, value in {
            "samples": w,
            "lines": h,
            "bands": b,
            "header offset": 0,
            "data type": 4,
            "interleave": "BIL",
            "byte order": 0,
        }.items():
            _check(
                f"{field} = {value}" in header.splitlines(), "Unsupported ENVI layout"
            )
        values = re.search(r"wavelength = \{([^}]+)\}", header)[1]
        _check(
            np.array_equal(np.fromstring(values, sep=","), axis),
            "ENVI wavelength disagreement",
        )
        member = base + ".dat"
    elif camera == "toucan":
        member = base + ".npy"
    else:
        cube = _cubert(_bytes(archive, base + ".tiff", 10_000_000), axis)
        sums = np.stack(
            [cube[t:b, left:r].sum(axis=(0, 1), dtype=float) for t, b, left, r in windows]
        )
    if camera != "ultris_sr5":
        sums = np.zeros((len(windows), b))
        with archive.open(member) as stream:
            if camera == "toucan":
                _check(np.lib.format.read_magic(stream) == (1, 0), "Expected NPY v1")
                dims, fortran, dtype = np.lib.format.read_array_header_1_0(stream)
                _check(
                    dims == tuple(shape) and not fortran and dtype == np.dtype("<f4"),
                    "NPY layout",
                )
            for row in range(0, h, 32):
                tile = np.frombuffer(stream.read(32 * w * b * 4), "<f4")
                tile = (
                    tile.reshape(32, b, w).transpose(0, 2, 1)
                    if camera == "specim_iq"
                    else tile.reshape(32, w, b)
                )
                for j, (top, bottom, left, right) in enumerate(windows):
                    if top < row + 32 and bottom > row:
                        sums[j] += tile[
                            max(0, top - row) : bottom - row, left:right
                        ].sum(axis=(0, 1), dtype=float)
            _check(not stream.read(1), "Unexpected trailing bytes")
    count = np.asarray([(v - u) * (r - left) for u, v, left, r in windows])
    meta = dict(
        annotation_member=annotations,
        annotation_sha256=hashlib.sha256(data).hexdigest(),
        box_count=len(boxes),
        pixel_visits=int(count.sum()),
        **{f"label_{k}_count": int((boxes[:, 0] == k).sum()) for k in range(3)},
    )
    return (sums / count[:, None]).mean(axis=0), meta


def _cocoa(archive, names):
    campaign = json.loads(_bytes(archive, "resources/metadata/campaign_metadata.json"))
    cameras = {
        c["name"]: c
        for c in json.loads(_bytes(archive, "resources/metadata/cameras.json"))
    }
    table = pd.read_csv(
        io.BytesIO(_bytes(archive, "resources/physicochemical.csv"))
    ).set_index("scenes", verify_integrity=True)
    _check(
        set(campaign["scenes"]) == set(table.index)
        and set(campaign["cameras"]) == set(cameras),
        "Campaign keys",
    )
    blocks = []
    for camera, shape in {
        "specim_iq": [512, 512, 204],
        "toucan": [2048, 2048, 10],
        "ultris_sr5": [275, 290, 51],
    }.items():
        _check(cameras[camera]["image_shape"] == shape, "Camera dimensions")
        axis = np.loadtxt(
            io.BytesIO(_bytes(archive, f"resources/wavelengths/{camera}.csv")),
            skiprows=1,
        )
        for state in ("closed", "open"):
            x, meta = [], []
            for scene in campaign["scenes"]:
                key = f"scene_{scene:02d}"
                root = f"scenes/{key}/{camera}"
                mean, info = _scene_mean(archive, root, state, camera, axis, shape)
                x.append(mean)
                meta.append(
                    dict(
                        observation_id=f"{camera}_{state}_{key}",
                        sample_id=key,
                        state=state,
                        **info,
                        **table.loc[scene].to_dict(),
                    )
                )
            blocks.append(_block(f"{camera}_{state}", x, axis, meta))
    return blocks
