"""Small public fixtures for field spectral readers."""

import numpy as np
import pytest

from nirs4all_datasets.public_pull.priority_a import read


def test_nanhu_locality_is_not_an_individual_key(tmp_path):
    p = tmp_path / "Nanhu.csv"
    p.write_text(
        "采样地点,全氮,901.12,903.5\nA,2.1,0.2,0.3\nA,2.3,0.4,0.5\n", encoding="gbk"
    )
    ((_, x, a, m),) = read([None, None, p], "nanhu_soils")
    np.testing.assert_equal(a, [901.12, 903.5])
    np.testing.assert_equal(x, [[0.2, 0.3], [0.4, 0.5]])
    assert m.sample_id.nunique() == 2 and m.locality.nunique() == 1
    assert list(m.total_nitrogen) == [2.1, 2.3]


def test_lichen_subspecies_pair(tmp_path):
    p = tmp_path / "lichen.csv"
    p.write_text(
        "#citation\nLichen_sample,wl350,wl351\nA_b_subsp_c_fresh_2,1,2\nA_b_subsp_c_dry_2,3,4\n"
    )
    ((_, _, _, m),) = read([p], "boreal_lichens")
    assert set(m.taxon) == {"A_b_subsp_c"}
    assert m.sample_id.nunique() == 1 and m.observation_id.nunique() == 2
    p.write_text("Lichen_sample,wl350,wl351\nA_b_fresh_2,1,2\n")
    with pytest.raises(ValueError, match="Unpaired"):
        read([p], "boreal_lichens")


def test_wheat_joins_preserve_key_and_campaign(tmp_path):
    keys = "Point_X_UTM34\tPoint_Y_UTM34\tESU_ID\tCampaign\t"
    row = "1\t2\tmay_1_2\tMay\t"
    paths = [tmp_path / f"{name}.txt" for name in ("bio", "spec", "phenology", "soil")]
    for p, label in zip(
        paths,
        ["LAI_mean", "Measurement_date\tp350nm\tp351nm", "Height", "WRB2014"],
        strict=True,
    ):
        p.write_text(
            keys
            + label
            + "\n"
            + row
            + ("2018-05-01\t0.2\t0.3" if p == paths[1] else "2")
        )
    ((_, x, a, m),) = read(paths, "zlatia_wheat")
    np.testing.assert_equal(a, [350, 351])
    np.testing.assert_equal(x, [[0.2, 0.3]])
    assert m.LAI_mean.iat[0] == 2
    paths[0].write_text(keys + "LAI_mean\n" + row.replace("May", "June") + "2")
    with pytest.raises(ValueError, match="Missing ESU"):
        read(paths, "zlatia_wheat")
