"""Small fixtures for keyed soil joins and repeated measurements."""

import numpy as np
import pytest

from nirs4all_datasets.public_pull.wave5_a import read


def test_double_soil_key(tmp_path):
    x, y = tmp_path / "x.txt", tmp_path / "y.txt"
    x.write_text(
        '"ID_Lab" "ID_Field" "800" "700"\n"1" 5 "a" 0.1 0.2\n"2" 8 "b" 0.2 0.3\n'
    )
    y.write_text('"ID_Lab" "ID_Field" "Ph"\n"1" 8 "b" 4\n"2" 5 "a" 6\n')
    _, v, a, m = read([x, y], "badong_soils")[0]
    np.testing.assert_array_equal(a, [800, 700])
    assert list(m.Ph) == [6, 4] and v[0, 0] == 0.1
    y.write_text(y.read_text().replace('5 "a"', '9 "a"'))
    with pytest.raises(ValueError):
        read([x, y], "badong_soils")


def test_preserve_discrete_repeats(tmp_path):
    p = tmp_path / "led.csv"
    p.write_text(
        "No;Soil Type;Dish;Size;Moisture;R_970nm [%];R_1100nm [%]\n1;A;1;NaN;2;3;5\n2;A;1;NaN;4;3;6\n"
    )
    _, _, a, m = read([p], "led_soils")[0]
    assert list(a) == [970, 1100] and m.sample_id.nunique() == 1
    assert m.observation_id.is_unique and m.particle_size_mm.isna().all()
