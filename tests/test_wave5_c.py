"""Test declared label order, native grids and acquisition context."""

import numpy as np
import pandas as pd
import pytest

from nirs4all_datasets.public_pull import wave5_c as reader


def test_glucose_order_and_grids(tmp_path):
    files = [tmp_path / f"{n}.csv" for n in range(4)]
    for x, y, levels in [(0, 1, 10), (3, 2, 14)]:
        codes = np.repeat(np.arange(levels), 5)
        np.savetxt(files[x], np.ones((len(codes), levels + 1)), delimiter=",")
        pd.DataFrame({"has_DM2": codes, "Label name": codes + 1}).to_csv(files[y], index=False)
    first, second = reader.read(files, "glucose_sequences")
    assert len(first[2]) == 11 and len(second[2]) == 15
    assert first[3].sample_id.nunique() == 10
    labels = pd.read_csv(files[1])
    labels.iloc[::-1].to_csv(files[1], index=False)
    with pytest.raises(ValueError, match="order"):
        reader.read(files, "glucose_sequences")
    labels.at[1, "Label name"] = 8
    labels.to_csv(files[1], index=False)
    with pytest.raises(ValueError, match="map"):
        reader.read(files, "glucose_sequences")


def test_filter_bands(tmp_path):
    paths = [tmp_path / f"Species {name}.csv" for name in ("Training", "Test")]
    for path in paths:
        path.write_text("notes\n400-420nm,670-685nm,Cell Count\n0,2,12\n")
    _, x, axis, labels = reader._algae(paths)[0]
    np.testing.assert_array_equal(axis, [410.0, 677.5])
    assert x.shape == (2, 2) and labels.source_partition.tolist() == ["training", "test"]
    paths[1].write_text(paths[1].read_text().replace("670-", "672-"))
    with pytest.raises(ValueError, match="different filter"):
        reader._algae(paths)


def test_fertigation_opaque_identity(monkeypatch):
    header = np.array([(b"Wastewater_fertigation_2026", b"MCOS", b"dataset", None)], dtype=[(key, object) for key in ("s0", "s1", "s2", "arr")])
    monkeypatch.setattr(reader, "loadmat", lambda path: {"None": header, "__function_workspace__": np.zeros(32, dtype=np.uint8)})
    with pytest.raises(ValueError, match="DSO byte order"):
        reader._water("unused")
    header["s0"] = b"unrelated"
    with pytest.raises(ValueError, match="unexpected DSO"):
        reader._water("unused")
