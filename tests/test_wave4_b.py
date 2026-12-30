"""Workbook integrity checks."""

import numpy as np
import pandas as pd
import pytest

from nirs4all_datasets.public_pull.wave4_b import (
    _block,
    _calibrated_overlap,
    _pulp_links,
    _run_links,
)


def test_reordered_runs_and_replicates():
    runs = pd.DataFrame({"assay": range(28)}, index=range(28, 0, -1))
    cols = [f"Run{n:02d}_rep{r}" for n in range(1, 29) for r in range(1, 4)]
    aligned = _run_links(cols, runs)
    assert aligned.iloc[0].assay == 27
    assert aligned.iloc[-1].assay == 0
    with pytest.raises(ValueError):
        _run_links(cols, runs.iloc[1:])
    with pytest.raises(ValueError):
        _run_links([cols[-1]] + cols[1:], runs)


def test_repeated_codes_and_invalid_grids():
    for keys, axis in [(["a", "a"], [3, 2]), (["a", "b"], [3, 3]), (["a"], [3, 2])]:
        with pytest.raises(ValueError):
            _block("trace", np.ones((2, 2)), axis, {"observation_id": keys})


def test_pulp_consensus_requires_same_sample_and_assay():
    refs = pd.DataFrame(
        {
            "code": ["1B.2", "1B.1", "2B.1"],
            "wood_type": ["B"] * 3,
            "batch": ["BI"] * 3,
            "assay": [1.0, 1.0, 3.0],
        }
    ).set_index("code")
    labels = _pulp_links(refs, ["2B.1", "1B cont"], ["assay"])
    assert labels.reference_basis.tolist() == ["exact", "pulp"]
    assert labels.reference_code.tolist() == ["2B.1", "1B.1"]
    assert labels.assay.tolist() == [3.0, 1.0]
    with pytest.raises(ValueError, match="Unknown pulp"):
        _pulp_links(refs, ["3B"], ["assay"])
    refs.loc["1B.2", "assay"] = 4.0
    with pytest.raises(ValueError, match="Conflicting"):
        _pulp_links(refs, ["1B cont"], ["assay"])
    labels = _pulp_links(refs, ["1B.2"], ["assay"])
    assert labels.assay.item() == 4.0
    assert labels.pulp_concordance.item() == "mixed"


def test_reject_shifted_or_shuffled_calibrated_data():
    raw = np.random.default_rng(42).standard_normal((3, 1401))
    processed = raw[:, 4:] * 3.0 + 2.0
    np.testing.assert_array_equal(_calibrated_overlap(processed, raw), raw[:, 4:])
    for other in (np.roll(raw, 1, axis=1), raw[::-1]):
        with pytest.raises(ValueError, match="Unconfirmed"):
            _calibrated_overlap(processed, other)
