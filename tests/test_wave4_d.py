"""Paired archive records and native grids."""

from io import BytesIO
from zipfile import ZipFile

import numpy as np
import pandas as pd
import pytest

from nirs4all_datasets.public_pull.wave4_d import _block, _link, _pigments


def test_repeated_treatments_with_unique_assay_keys():
    data = pd.DataFrame({"ID": ["A", "B"], "assay": [1, 2]})
    assert _link(data, "ID", ["B", "A", "B"]).assay.tolist() == [2, 1, 2]
    with pytest.raises(ValueError):
        _link(data, "ID", ["A", "C"])
    with pytest.raises(ValueError):
        _link(pd.concat([data, data]), "ID", ["A", "B"])


def test_pigment_views_and_unmatched_record():
    for other in ("green", "red"):
        with ZipFile(BytesIO(), "w") as archive:
            for tag in ("native", "firstderivative", "secondderivative"):
                key = other if tag == "secondderivative" else "green"
                archive.writestr(
                    f"pigments_{tag}.csv",
                    f"identifier,color,count,statistic,950,951\n{key},#fff,12,average,1,2\n",
                )
            if other == "green":
                assert len(_pigments(archive)) == 3
            else:
                with pytest.raises(ValueError):
                    _pigments(archive)
    with pytest.raises(ValueError):
        _block("ir", np.ones((1, 2)), [950, 950], {"observation_id": ["sample"]})
