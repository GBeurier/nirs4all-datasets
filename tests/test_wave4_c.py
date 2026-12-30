"""Small orientation, alignment and provenance tests for paired table readers."""

import numpy as np
import pandas as pd
import pytest

from nirs4all_datasets.public_pull import wave4_c as views


def test_grazing_code_none_is_observed(tmp_path):
    p = tmp_path / "FTIR.csv"
    m = pd.DataFrame(
        [[f"C_{code}_{i}_2019_g{i}", f"g{i % 8}", "CD", code, i, 2019, 1, 2] for i in range(123) for code in ["None" if i % 2 else "High"]],
        columns=[
            "SampleName",
            "Group",
            "Block",
            "Treatment",
            "Camera",
            "Year",
            "10",
            "8",
        ],
    )
    m.to_csv(p, index=False)
    _, x, a, meta = views.read([p], "grazing_invertebrates")[0]
    assert x.shape == (123, 2) and a.tolist() == [10, 8] and meta.grazing.iat[1] == "no_livestock"
    m.loc[1, "Camera"] = 0
    m.to_csv(p, index=False)
    with pytest.raises(ValueError, match="identity"):
        views.read([p], "grazing_invertebrates")


def test_unknown_province_is_rejected(tmp_path):
    path = tmp_path / "7143.txt"
    t = pd.DataFrame(np.ones((40, 601)), columns=range(200, 801))
    t.insert(0, "Label", np.repeat([0, 1, 2, 3], 10))
    t.to_csv(path, index=False)
    assert views.read([path], "astragalus_raman_uv")[0][3].origin.iat[-1] == "Gansu"
    t.iloc[0, 0] = 4
    t.to_csv(path, index=False)
    with pytest.raises(ValueError, match="province"):
        views.read([path], "astragalus_raman_uv")
