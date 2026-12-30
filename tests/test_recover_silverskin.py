import numpy as np
import pandas as pd
import pytest

from nirs4all_datasets.public_pull.recover_silverskin import _revised


def test_silverskin_annotates_only_exactly_aligned_profiles_and_preserves_old_metadata():
    data = pd.DataFrame(
        [
            ["SD-Castillo-T(20ºC)-F(48h)", 0, 1, 0, 0, 1, 0, 1, 0, 0, 0, 0, 1, 5.2, 0.1, 0.2],
            ["W-Colombia-ED-F(24h)", 1, 0, 0, 1, 0, 1, 0, 0, 0, 0, 1, 0, 4.3, 0.4, 0.5],
        ],
        columns=["Treatment", "Washed", "Semi-dry", "Caturra", "Colombia", "Castillo", "ED", "T(20ºC)", "T(25ºC)", "T(32ºC)", "F(12h)", "F(24h)", "F(48h)", "Moisture content (%wet basis)", 650, 654],
    )
    x, axis = data.iloc[:, 14:].to_numpy(), np.array([650, 654])
    frame = data.iloc[:, :14].rename(columns={"Moisture content (%wet basis)": "moisture_wet_basis", "T(20ºC)": "T(15ºC)", "T(32ºC)": "T(35ºC)"})
    frame["workbook_row"] = [2, 3]
    frame["coffee_cultivar"] = [None, "Colombia"]
    frame["fermentation_temperature"] = [15.0, np.nan]
    frame["Treatment"] = ["SD-Castillo-T(15ºC)-F(48h)", "W-Colombia-ED-24"]
    frame.loc[0, ["Caturra", "Castillo"]] = [1, 0]
    m = _revised(x, axis, frame, data)
    assert m.coffee_cultivar.tolist() == ["Castillo", "Colombia"]
    assert m.fermentation_temperature.iloc[0] == 20
    assert pd.isna(m.fermentation_temperature.iloc[1])
    assert m.Caturra.iloc[0] == 1 and frame.fermentation_temperature.iloc[0] == 15
    with pytest.raises(ValueError, match="spectral"):
        _revised(x[::-1], axis, frame, data)
    with pytest.raises(ValueError, match="moisture"):
        _revised(x, axis, frame.assign(moisture_wet_basis=[5.200001, 4.3]), data)
    with pytest.raises(ValueError, match="grid"):
        _revised(x, axis[::-1], frame, data)
    with pytest.raises(ValueError, match="row"):
        _revised(x, axis, frame.iloc[::-1], data)
    with pytest.raises(ValueError, match="cultivar"):
        _revised(x, axis, frame, data.assign(Castillo=[0, 0], Caturra=[1, 0]))
