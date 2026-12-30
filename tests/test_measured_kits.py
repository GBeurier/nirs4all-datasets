"""Small schema tests for food study readers."""

from pathlib import Path
from zipfile import ZipFile

import pandas as pd
import pytest

from nirs4all_datasets.public_pull import measured_kits as kits


def test_blend_validation_order():
    # The validation title is a key, not the row position.
    titles = [f"OLI{level}OLI{rep:03}" for level in "024689" for rep in range(1, 4)]
    titles += [f"EVA1EVA{j:03}" for j in range(12, 0, -1)]
    data = pd.DataFrame({"native_label": titles})
    kits._blend_design(data, "Raman")
    assert data.olive_fraction.iloc[-1] == 68
    assert data.olive_fraction.iloc[-12] == 40
    assert data.olive_fraction.isna().sum() == 3


def test_missing_recordings(tmp_path: Path):
    p = tmp_path / "data.zip"
    with ZipFile(p, "w") as archive:
        archive.writestr("data/file_19700101_000000_1_0.csv", "1,2,3")
    with pytest.raises(ValueError, match="fruit file count"):
        kits.read_blocks([p], {"layout": "fruit_sensor"})


def test_duplicate_kit_paths():
    with pytest.raises(ValueError, match="ambiguous"):
        kits.read_blocks([Path("a/book.xlsx"), Path("b/book.xlsx")], {"layout": "enoki"})
