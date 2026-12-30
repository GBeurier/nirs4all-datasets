from zipfile import ZipFile

import numpy as np
import pandas as pd
import pytest

from nirs4all_datasets.public_pull.recover_food import recover


def _block(frame, name="Test"):
    return name, np.ones((len(frame), 2)), np.arange(2), frame


def test_roast_joins_assay_means_by_lot_without_pairing_replicates(tmp_path):
    path = tmp_path / "Initial moisture content and water activity.xlsx"
    wet = np.arange(1, 28, dtype=float)
    lots = np.arange(9, 0, -1).repeat(3).astype(float)
    lots[np.arange(27) % 3 != 0] = np.nan
    assays = pd.DataFrame({"Sample": lots, "Moisture content (% wet basis)": wet, "Moisture content (% dry basis)": 100 * wet / (100 - wet), "Water activity": wet / 100})
    assays.to_excel(path, sheet_name="Initial moisture-water activity", index=False, engine="openpyxl")
    block = _block(pd.DataFrame({"sample_number": np.tile(np.arange(1, 10), 3).astype(str)}))
    _, x, axis, m = recover("specialty_roast_atr", [path], [block])[0]
    assert x is block[1] and axis is block[2] and len(block[3].columns) == 1
    assert np.array_equal(m.lot_moisture_wet_basis, np.tile(np.arange(26, 0, -3), 3))
    assert np.allclose(m.lot_water_activity, m.lot_moisture_wet_basis / 100)
    assays.loc[0, "Sample"] = 1
    assays.to_excel(path, sheet_name="Initial moisture-water activity", index=False, engine="openpyxl")
    with pytest.raises(ValueError, match="Duplicate"):
        recover("specialty_roast_atr", [path], [block])


def test_oil_preserves_batches_and_rejects_reordered_rows(tmp_path):
    path = tmp_path / "Oil_data.zip"
    table = pd.DataFrame({"batches": np.arange(7).repeat(80), "labels": np.tile(np.arange(8).repeat(10), 7), "category": ["train"] * 320 + ["test"] * 240})
    with ZipFile(path, "w") as archive:
        archive.writestr("Oil_data/metadata.csv", table.to_csv(index=False))
    frame = pd.DataFrame({"source_row": np.arange(2, 562)})
    m = recover("guo_food_oils_raman", [path], [_block(frame)])[0][3]
    assert m.oil_type.tolist() == table.labels.astype(str).tolist()
    assert m.oil_batch.tolist() == table.batches.astype(str).tolist()
    with pytest.raises(ValueError, match="row order"):
        recover("guo_food_oils_raman", [path], [_block(frame.iloc[::-1])])


def test_silverskin_keeps_uncertain_categories_and_setpoints_missing():
    m = pd.DataFrame({"Treatment": ["SD-Castillo-ED-24"], "moisture_wet_basis": [4.6]})
    for k in ("Washed", "Semi-dry", "Caturra", "Colombia", "Castillo", "ED", "T(15ºC)", "T(25ºC)", "T(35ºC)", "F(12h)", "F(24h)", "F(48h)"):
        m[k] = int(k in ("Semi-dry", "Caturra", "ED", "F(24h)"))
    result = recover("coffee_silverskin_atr", [], [_block(m)])[0][3]
    assert result.coffee_cultivar.isna().all()
    assert result.fermentation_temperature.isna().all()
    assert result.fermentation_duration.iloc[0] == 24
    assert result.moisture_wet_basis.iloc[0] == 4.6
    m["Colombia"] = 1
    with pytest.raises(ValueError, match="indicator"):
        recover("coffee_silverskin_atr", [], [_block(m)])


def test_separate_material_labels_and_unannotated_regions():
    blocks = [_block(pd.DataFrame({"Label": ["0", "1"], "material": [name] * 2}), name) for name in ("Salt", "Spirit")]
    salt, spirit = recover("salt_spirit_raman", [], blocks)
    assert salt[3].salt_class.tolist() == ["Salt 0", "Salt 1"]
    assert spirit[3].spirit_vintage.tolist() == ["5-year", "26-year"]
    assert "salt_class" not in spirit[3] and "spirit_vintage" not in salt[3]
    frame = pd.DataFrame({"roi_code": ["P4_CR", "P4_CE", "P5_CA"], "myopathy": ["", "WS", "SM"]})
    m = recover("chicken_myopathy_hsi", [], [_block(frame)])[0][3]
    assert pd.isna(m.roi_myopathy.iloc[0])
    assert m.chicken_group.nunique() == 2


def test_honey_uses_botanical_prefix_only():
    frame = pd.DataFrame({"column_code": ["ApI_2", "Wil_4", "Wil_7"]})
    m = recover("latvia_atr_honey", [], [_block(frame)])[0][3]
    assert m.floral_origin.tolist() == ["Apiaceae", "Willow", "Willow"]
    with pytest.raises(ValueError, match="prefix"):
        recover("latvia_atr_honey", [], [_block(pd.DataFrame({"column_code": ["ZZ_3"]}))])
