"""Synthetic identity and assay tests for soil and field imports."""

import numpy as np
import pandas as pd
import pytest

from nirs4all_datasets.public_pull import wave4_a as field


def test_native_descending_axis_and_missing_bands():
    m = pd.DataFrame({"observation_id": ["a", "b"]})
    _, x, a, _ = field._block("infrared", [[2, np.nan], [0, 1]], [9, 7], m)
    assert np.isnan(x[0, 1]) and a.tolist() == [9, 7]


@pytest.mark.parametrize(("keys", "grid"), [(["a", "a"], [9, 8]), (["a", "b"], [9, 9]), (["a"], [9, 8])])
def test_bad_keys_or_axis(keys, grid):
    with pytest.raises(ValueError):
        field._block("invalid", np.ones((2, 2)), grid, pd.DataFrame({"observation_id": keys}))


def test_reordered_profile_keys_with_four_known_disagreements(tmp_path):
    a = tmp_path / "Texture_spectra.csv"
    b = tmp_path / "tcn_spectra.csv"
    keys = [*range(1, 101), *range(261, 361)]
    t = pd.DataFrame({"sample": keys, **{f"band{i}": keys for i in range(1, 257)}})
    t.to_csv(a, index=False)
    t.loc[t["sample"].isin([22, 276, 299, 322]), "band1"] = -3
    t.iloc[::-1].to_csv(b, index=False)
    blocks = field.read([a, b], "profile_imaging_swir")
    assert blocks[1][3].sample_id.iat[0] == "profile:360"
    t.loc[0, "band1"] = 0
    t.to_csv(b, index=False)
    with pytest.raises(ValueError, match="differences"):
        field.read([a, b], "profile_imaging_swir")
