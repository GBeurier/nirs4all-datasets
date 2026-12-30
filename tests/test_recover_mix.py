import numpy as np
import pytest

from nirs4all_datasets.public_pull.recover_mix import match_classes


def test_discriminant_exact_full_spectrum():
    x = np.array([[1.0, 2.0], [1.0, 3.0], [1.0, 4.0]])
    other = np.array([[1.0, 3.0, 1], [1.0, 2.0, 0], [1.0, 4.000000000001, 0]])
    assert match_classes(x, other) == ["0", "1", None]
    with pytest.raises(ValueError, match="Ambiguous"):
        match_classes(x, np.vstack((other, other[1])))
    with pytest.raises(ValueError, match="Ambiguous"):
        match_classes(x[[1, 1]], other)
    with pytest.raises(ValueError, match="Invalid"):
        match_classes(x, other[:, :2])
