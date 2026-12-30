"""Offline regression tests for experimental series and native measurement keys."""

import io
from zipfile import ZipFile

import numpy as np
import pandas as pd
import pytest

from nirs4all_datasets.public_pull.measured_series import grid, read_blocks


@pytest.mark.parametrize(
    ("axis", "keys", "error"),
    [
        ([500, 500], ["a", "b"], "Non-monotone"),
        ([500, np.nan], ["a", "b"], "misaligned"),
        ([500, 499], ["a", "a"], "Ambiguous"),
        ([500, 499], ["a", None], "Ambiguous"),
        ([500, 499, 498], ["a", "b"], "misaligned"),
    ],
)
def test_series_rejects_bad_coordinates_or_keys(axis, keys, error):
    with pytest.raises(ValueError, match=error):
        grid("test", np.ones((2, 2)), axis, pd.DataFrame({"observation_id": keys}))


def test_descending_grid_keeps_missing_signal_but_rejects_infinity():
    m = pd.DataFrame({"observation_id": ["a"]})
    _, x, axis, _ = grid("test", [[np.nan, 3]], [500, 499], m)
    np.testing.assert_array_equal(axis, [500, 499])
    np.testing.assert_array_equal(x, [[np.nan, 3]])
    with pytest.raises(ValueError, match="signal"):
        grid("test", [[np.inf, 3]], axis, m)


def _coffee_sheet(offset, roast=False):
    data = np.full((902, 30 if roast else 28), np.nan)
    data[0, 1:28:3] = np.arange(1, 10)
    data[1, 1:28] = np.tile([1, 2, 3], 9)
    data[2:, 0] = np.arange(900) + 650
    data[2:, 1:28] = offset + np.arange(900)[:, None] + np.arange(27)
    if roast:
        data[2:, 28] = data[2:, 1:28].mean(axis=1)
        data[2:, 29] = data[2:, 1:28].std(axis=1, ddof=1)
    return pd.DataFrame(data)


def test_coffee_husk_uses_separate_material_and_checks_redundant_matrix(monkeypatch):
    green, husk = _coffee_sheet(10), _coffee_sheet(100)
    assays = pd.DataFrame(
        [(kind, lot, rep, v + lot, rep / 10) for kind, v in (("Parchment ", 10), ("Parchment coffee", 100), ("Green coffee", 20)) for lot in range(1, 10) for rep in range(1, 4)],
        columns=["Type", "Samples", "Replicates", "moisture", "activity"],
    )
    summary = pd.DataFrame(np.zeros((55, 901)))
    summary.iloc[1:, 1:] = np.vstack([d.iloc[2:, 1:].values.T for d in (husk, green)])

    def read(path, sheet_name=None, **_):
        return assays if path == "assays" else [green, husk, summary][sheet_name]

    monkeypatch.setattr(pd, "read_excel", read)
    paths = ["measured", "unused", "assays"]
    a, b = read_blocks(paths, {"layout": "dry_coffee"})
    assert a[3].moisture_wb.iloc[0] == 21
    assert b[3].moisture_wb.iloc[0] == 11
    assert b[3].sample_id.value_counts().eq(3).all()
    assert set(a[3].observation_id).isdisjoint(b[3].observation_id)
    assert a[1][0, 0] == 10 and b[1][0, 0] == 100
    summary.iloc[1, 1] += 1
    with pytest.raises(ValueError, match="Redundant matrix"):
        read_blocks(paths, {"layout": "dry_coffee"})
    assays.loc[0, "Replicates"] = 2
    with pytest.raises(ValueError, match="Characterization keys"):
        read_blocks(paths, {"layout": "dry_coffee"})


def test_roast_excludes_summary_columns_and_verifies_sample_sd(monkeypatch):
    measured = _coffee_sheet(0, roast=True)
    monkeypatch.setattr(pd, "read_excel", lambda *args, **kwargs: measured)
    ((_, x, _, meta),) = read_blocks([None] * 6, {"layout": "roast"})
    assert x.shape == (27, 900) and meta.sample_id.nunique() == 9
    assert meta.sieve_um.eq("250").all()
    measured.iloc[2, 29] = np.std(np.arange(27), ddof=0)
    with pytest.raises(ValueError, match="Summary columns"):
        read_blocks([None] * 6, {"layout": "roast"})


def test_tablet_requires_row_orientation_and_declared_axis(tmp_path):
    p = tmp_path / "tablets.zip"
    table = pd.DataFrame(np.zeros((15, 2090)), columns=np.arange(250, 2340))
    table.iloc[4, 8] = 2
    for good in (True, False):
        with ZipFile(p, "w") as archive:
            archive.writestr("data/734b desc.txt", "Each row is one sample. cm-1")
            archive.writestr("data/734b.csv", (table if good else table.T).to_csv(index=False))
        if good:
            ((_, x, axis, meta),) = read_blocks([p], {"layout": "tablet"})
            assert x[4, 8] == 2 and axis[8] == 258 and meta.workbook_row.iloc[4] == "6"
        else:
            with pytest.raises(ValueError, match="Tablet layout"):
                read_blocks([p], {"layout": "tablet"})


def test_insulin_repeated_names_keep_preparation_identity_and_masks(monkeypatch):
    samples = pd.DataFrame({"state": ["heated"] * 146 + ["other"] * 23, "column": np.arange(169), "lot": [""] + ["known"] * 168})
    samples.loc[1, "column"] = 0
    data = np.zeros((3602, 170))
    data[0, 1:] = samples.column
    data[1:, 0] = np.arange(3601)
    raw = pd.DataFrame(data)
    corrected = raw.copy()
    corrected.iloc[1, 2] = 9
    sheets = {"samples": samples, "raw": raw, "corrected": corrected}
    monkeypatch.setattr(pd, "read_excel", lambda path, sheet_name, **_: sheets[sheet_name])
    a, b = read_blocks([None], {"layout": "insulin"})
    pd.testing.assert_frame_equal(a[3], b[3])
    assert a[3].observation_id.nunique() == 169 and a[3].native_preparation.nunique() == 168
    assert a[3].lot.isna().sum() == 1
    assert a[1][1, 0] == 0 and b[1][1, 0] == 9
    corrected.iloc[1, 0] = -1
    with pytest.raises(ValueError, match="Insulin axes"):
        read_blocks([None], {"layout": "insulin"})
    corrected.iloc[0, 1] = 42
    with pytest.raises(ValueError, match="Preparation order"):
        read_blocks([None], {"layout": "insulin"})


def test_mineral_folder_and_native_reflectance_axis(tmp_path, monkeypatch):
    import nirs4all_formats as fmt

    p = tmp_path / "minerals.zip"
    nested = io.BytesIO()
    with ZipFile(nested, "w") as z:
        for i in range(13):
            folder = "Al-Gth" if i < 9 else "Al-Fhy"
            z.writestr(f"{folder}/sample-{i}.asd", b"fixture")
    with ZipFile(p, "w") as z:
        z.writestr("spectra.zip", nested.getvalue())
    signal = {"axis": {"values": np.arange(350, 2501), "unit": "nm"}, "values": np.ones(2151)}
    monkeypatch.setattr(fmt, "open_bytes", lambda *_: [{"signals": {"reflectance": signal}}])
    ((_, x, _, m),) = read_blocks([p], {"layout": "mineral"})
    assert x.shape == (13, 2151)
    assert m.mineral.value_counts().to_dict() == {"goethite": 9, "ferrihydrite": 4}
    signal["axis"]["unit"] = "index"
    with pytest.raises(ValueError, match="Optical coordinates"):
        read_blocks([p], {"layout": "mineral"})


def test_particle_standards_keep_nominal_sizes(tmp_path, monkeypatch):
    p = tmp_path / "references.zip"
    with ZipFile(p, "w") as a:
        for label in ("PS 60", "PE 450"):
            a.writestr(label + ".xlsx", b"fixture")
    table = pd.DataFrame({"shift cm-1": np.arange(1765), "intensity": np.ones(1765)})
    monkeypatch.setattr(pd, "read_excel", lambda *_: table)
    blocks = read_blocks([p], {"layout": "particles"})
    assert {m.polymer.item(): m.nominal_size_nm.item() for _, _, _, m in blocks} == {"PS": 60, "PE": 450}


def test_fluorescence_keeps_pair_and_skips_excluded_figure(tmp_path, monkeypatch):
    p = tmp_path / "fluorescence.zip"
    with ZipFile(p, "w") as a:
        for label in ("figure_4", "figure_5"):
            a.writestr(label + ".xlsx", b"fixture")
    table = pd.DataFrame([[None, "left", None, None, "right"], [0] * 5, [401, 3, None, 401, 5], [403, 4, None, 403, 6]])
    monkeypatch.setattr(pd, "read_excel", lambda *a, **k: {"raw data": table})
    ((_, x, axis, _),) = read_blocks([p], {"layout": "fluorescence"})
    np.testing.assert_array_equal(axis, [401, 403])
    np.testing.assert_array_equal(x, [[3, 4], [5, 6]])
    table.iloc[-1, 3] = 404
    with pytest.raises(ValueError, match="Native wavelength pair"):
        read_blocks([p], {"layout": "fluorescence"})


def test_tissue_profiles_are_means_not_patient_rows(tmp_path):
    p = tmp_path / "means.csv"
    data = pd.DataFrame(np.arange(665 * 8).reshape(665, 8) / 10, columns=["shift", *list("abcdef"), "Stroma"])
    header, rows = data.to_csv(index=False, sep=";", decimal=",").split("\n", 1)
    p.write_text(header + "\nunits;;;;;;;\n" + rows)
    ((_, x, axis, m),) = read_blocks([p], {"layout": "tissues"})
    assert x.shape == (7, 665)
    assert x[-1, 0] == 0.7 and axis[1] == 0.8
    assert m.tissue_type.iloc[-1] == "Stroma" and "sample_id" not in m
