"""Synthetic source tables for matrix readers, aggregation masks and overlap checks."""

import hashlib
from contextlib import nullcontext
from types import SimpleNamespace
from zipfile import ZipFile

import numpy as np
import pandas as pd
import pytest

from nirs4all_datasets.public_pull import measured_matrices as readers


def test_poultry_keeps_repeated_fillet_codes_and_missing_assay(monkeypatch):
    sheet = np.zeros((164, 1061), dtype=object)
    sheet[0, 1:1051] = np.arange(1050)
    sheet[0, 1051:] = ["pH", "L", "Classe", "a", "b", "a/b", "CRA", "textura", "chroma", "hue"]
    sheet[1:159, 0] = [*range(1, 157), 48, 87]
    sheet[1:159, 1053] = np.repeat([1, 2, 3, 4], [24, 41, 86, 7])
    sheet[160:, 1053] = ["1 = PSE", "2 = normal", "3 = palida", "4 = DFD"]
    sheet[2, 1051] = np.nan
    monkeypatch.setattr(pd, "read_excel", lambda *a, **k: pd.DataFrame(sheet))
    ((_, x, _, m),) = readers.read_blocks([None], {"layout": "fillet"})
    assert x.shape == (158, 1050)
    assert m.observation_id.is_unique and m.sample_id.nunique() == 156
    assert m.ph.isna().sum() == 1 and m.quality.iloc[-1] == "DFD"
    sheet[158, 0] = 88
    with pytest.raises(ValueError, match="Chicken keys"):
        readers.read_blocks([None], {"layout": "fillet"})


def test_paprika_checks_manifest_and_preserves_partial_pairing(tmp_path, monkeypatch):
    p = tmp_path / "cameras.zip"

    def write_zip(broken):
        records = []
        with ZipFile(p, "w") as a:
            for tag in ("cameraA", "cameraB"):
                raw = tag.encode()
                records.append(hashlib.sha256(raw).hexdigest() + "  " + tag + "_data.xlsx")
                a.writestr(tag + "_data.xlsx", raw if not broken else b"altered")
            a.writestr("CHECKSUMS.sha256", "\n".join(records))

    def table(stream):
        tag = stream.read().decode()
        return pd.DataFrame({"Año": np.resize([2023, 2024, 2025], 91), "Muestra": [*map(str, range(90)), tag], "X500_2": 1.0, "X501_5": 2.0})

    monkeypatch.setattr(pd, "read_excel", table)
    write_zip(False)
    a, b = readers.read_blocks([p], {"layout": "paprika"})
    np.testing.assert_array_equal(a[2], [500.2, 501.5])
    assert len(set(a[3].observation_id) & set(b[3].observation_id)) == 90
    write_zip(True)
    with pytest.raises(ValueError, match="checksum"):
        readers.read_blocks([p], {"layout": "paprika"})


def test_tomato_summary_rows_excluded_and_profile_duplicates_grouped(monkeypatch):
    names = [f"batch_{i}" for i in range(12)]
    columns = ["Sample", "SSC (ºBrix)", "MALIC (g kg-1)", "CITRIC (g kg-1)", "GLUTAMIC (g kg-1)", "FRUCTOSE (g kg-1)", "GLUCOSE (g kg-1)", 500, 501]
    values = np.arange(650 * 9).reshape(650, 9)
    values[-2:, 7:] = values[:2, 7:]
    tables = {name: pd.DataFrame(rows.copy(), columns=columns) for name, rows in zip(names, np.split(values, 10) + np.split(values, 2), strict=True)}
    monkeypatch.setattr(pd, "ExcelFile", lambda _: nullcontext(SimpleNamespace(sheet_names=["intro", *names])))
    monkeypatch.setattr(pd, "read_excel", lambda *a, **k: tables)
    ((_, x, _, m),) = readers.read_blocks([None], {"layout": "tomato"})
    assert x.shape == (650, 2)
    assert m.observation_id.is_unique and m.sample_id.nunique() == 648
    assert m.sample_id.iloc[0] == m.sample_id.iloc[-2]
    tables[names[-1]].iloc[0, 3] += 1
    with pytest.raises(ValueError, match="General sheet"):
        readers.read_blocks([None], {"layout": "tomato"})


def test_milk_transform_may_reorder_rows_but_not_change_level_counts(tmp_path, monkeypatch):
    original = pd.DataFrame(np.zeros((160, 902)))
    original.iloc[:, -1] = np.repeat(np.arange(8), 20)
    transformed = original.iloc[::-1].reset_index(drop=True)
    tables = {"NONE": original, "VN": transformed, "Qualitative Discriminant": pd.DataFrame([[0], [1]])}
    monkeypatch.setattr(pd, "read_excel", lambda path, **k: tables[path.stem])
    paths = [tmp_path / (name + ".xlsx") for name in tables]
    ((_, x, axis, m),) = readers.read_blocks(paths, {"layout": "milk"})
    assert x.shape == (160, 901) and m.reported_level.iloc[0] == 0
    np.testing.assert_array_equal(axis, np.arange(1, 902))
    transformed.iloc[0, -1] = 1
    with pytest.raises(ValueError, match="level counts"):
        readers.read_blocks(paths, {"layout": "milk"})


def test_spike_validation_copies_are_flags_not_additional_samples(monkeypatch):
    values = np.full((36, 3739), np.nan, dtype=object)
    values[0, 1870] = "VALIDATION PART"
    values[1, 1] = "ppm"
    values[1, 1870] = "ppm_1"
    values[1, 3:1870] = np.arange(1867)
    values[1, 1872:] = [f"{i},0_1" for i in range(1867)]
    values[2:, 1:1870] = np.arange(34)[:, None]
    values[2:35, 1870:] = values[2:35, 1:1870]
    values[2, 1872] = 5e-6
    monkeypatch.setattr(pd, "read_excel", lambda *a, **k: pd.DataFrame(values))
    ((_, x, _, m),) = readers.read_blocks([None], {"layout": "pesticide"})
    assert x.shape == (34, 1867) and x[0, 0] == 0
    assert m.also_validation_row.tolist() == [*map(str, range(3, 36)), "absent"]
    values[-1, 1:1870] = values[2, 1:1870]
    with pytest.raises(ValueError, match="Ambiguous calibration overlap"):
        readers.read_blocks([None], {"layout": "pesticide"})


def test_plant_native_partitions_do_not_define_cross_partition_specimens(monkeypatch):
    tables = {}
    for j, group in enumerate(("train", "val", "test")):
        tables[group + "_x"] = np.full((48, 240), j)
        tables[group + "_y"] = np.arange(47, -1, -1)[:, None]
    monkeypatch.setattr(readers, "loadmat", lambda _: tables)
    ((_, x, _, m),) = readers.read_blocks([None], {"layout": "herbs"})
    assert x.shape == (144, 240) and m.observation_id.is_unique
    assert m.native_group.nunique() == 3 and m.class_code.iloc[0] == "47"
    assert "sample_id" not in m
    tables["test_y"][0, 0] = 46
    with pytest.raises(ValueError, match="Plant labels"):
        readers.read_blocks([None], {"layout": "herbs"})


def test_spice_redundant_crop_and_fraction_scaling(tmp_path, monkeypatch):
    info = tmp_path / "description.txt"
    info.write_text("averaged per sample")
    sheets = {}
    for k in (1, 3, 4, 5):
        offset = 2 if k == 1 else 1
        data = np.zeros((4, 805 + offset), dtype=object)
        data[2, offset:] = np.arange(805)[::-1]
        data[2, offset - 1] = "Concentration (w/w%)" if k in (1, 5) else "Sample"
        data[3, offset - 1] = 0.0025 if k in (1, 5) else "blank"
        sheets[k] = pd.DataFrame(data)
    sheets[2] = sheets[1].copy()
    monkeypatch.setattr(pd, "read_excel", lambda *a, **k: sheets)
    blocks = readers.read_blocks([info, None], {"layout": "turmeric"})
    assert len(blocks) == 4 and blocks[0][3].nominal_percent.item() == 0.25
    assert "nominal_percent" not in blocks[2][3]
    sheets[2].iloc[3, -1] = 1
    with pytest.raises(ValueError, match="Spice crop"):
        readers.read_blocks([info, None], {"layout": "turmeric"})


def test_apple_mean_excludes_only_zero_background_and_reorders_reference_keys(monkeypatch):
    keys = [f"A{k}" for k in range(1, 241)]
    axis = np.arange(430, 991, 4)
    cube = np.zeros((2, 2, 141), dtype=np.uint16)
    cube[0, 0, :] = 4
    cube[1, 0, 0] = 2
    data = {"Labels": keys[::-1], "Wavelengths": axis, **dict.fromkeys(keys, cube)}
    table = np.zeros((1035, 143), dtype=object)
    table[794] = ["Apple", "Dry matter", *axis]
    table[795:, 0] = keys
    table[795:, 1] = np.arange(240) / 1000
    table[795:, 2:] = np.arange(240)[:, None]
    monkeypatch.setattr(readers, "loadmat", lambda _: data)
    monkeypatch.setattr(pd, "read_csv", lambda *a, **k: pd.DataFrame(table))
    measured, published = readers.read_blocks([None, None], {"layout": "apple"})
    assert measured[3].pixel_count.eq(2).all()
    np.testing.assert_array_equal(measured[1][0, :2], [3, 2])
    pd.testing.assert_frame_equal(measured[3], published[3])
    assert published[1][0, 0] == 239 and published[3].dry_matter.iloc[0] == 0.239
    table[795, 0] = keys[1]
    with pytest.raises(ValueError, match="Dry matter alignment"):
        readers.read_blocks([None, None], {"layout": "apple"})
    data[keys[0]] = np.zeros_like(cube)
    with pytest.raises(ValueError, match="Empty image"):
        readers.read_blocks([None, None], {"layout": "apple"})


def test_tile_bsq_axis_and_coordinates(tmp_path):
    header = tmp_path / "tile.hdr"
    image = tmp_path / "tile.img"
    header.write_text("samples = 64\nlines   = 64\nbands   = 120\ndata type = 4\ninterleave = bsq\nbyte order = 0\nwavelength = {" + ",".join(map(str, range(120))) + "}")
    data = np.zeros((120, 64, 64), dtype="<f4")
    data[8, 2, 3] = 7
    data.tofile(image)
    paths = [None] * 4 + [header, None, image]
    ((_, x, axis, m),) = readers.read_blocks(paths, {"layout": "tile"})
    assert x[131, 8] == 7 and m.observation_id.iloc[131] == "pixel_2_3"
    assert m.sample_id.nunique() == 1 and axis[8] == 8
    header.write_text(header.read_text().replace("bsq", "bip"))
    with pytest.raises(ValueError, match="tile layout"):
        readers.read_blocks(paths, {"layout": "tile"})


def test_patch_index_rejects_mismatched_names_or_missing_images(tmp_path):
    index = tmp_path / "index.csv"
    archive = tmp_path / "images.zip"
    table = pd.DataFrame({"Subregions": ["0-1.hdr"], "Subregions_Img": ["0-2.img"]})
    table.to_csv(index, index=False)
    with pytest.raises(ValueError, match="Patch index"):
        readers.read_blocks([index, archive], {"layout": "papaya"})
    table["Subregions_Img"] = "0-1.img"
    table.to_csv(index, index=False)
    with ZipFile(archive, "w") as z:
        z.writestr("0-1.hdr", b"fixture")
    with pytest.raises(ValueError, match="Patch coverage"):
        readers.read_blocks([index, archive], {"layout": "papaya"})
