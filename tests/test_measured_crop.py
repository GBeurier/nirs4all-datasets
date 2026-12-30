"""Small schema tests for the pinned food readers."""

from pathlib import Path

import pandas as pd
import pytest

from nirs4all_datasets.public_pull import measured_crop as crop


def test_repeated_chocolate_key(tmp_path):
    p = tmp_path / "chocolate.json"
    p.write_text('{"same_1": {}, "same_1": {}}')
    with pytest.raises(ValueError, match="duplicate chocolate"):
        crop.read_blocks([p], {"layout": "chocolate"})


def test_oil_key_stops_at_nineteen(tmp_path):
    p = tmp_path / "OilClassKey.csv"
    pd.DataFrame({"Class Number": range(1, 21), "Class Name": ["oil"] * 20}).to_csv(p, index=False)
    with pytest.raises(ValueError, match="oil dictionary"):
        crop.read_blocks([p], {"layout": "aged_oils"})


def test_ambiguous_leaf_names():
    with pytest.raises(ValueError, match="ambiguous"):
        crop.read_blocks([Path("a/book.xlsx"), Path("b/book.xlsx")], {"layout": "plant_drinks"})
