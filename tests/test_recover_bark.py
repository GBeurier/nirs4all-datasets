"""Synthetic release checks. No original spectra are embedded."""

import numpy as np
import pandas as pd
import pytest

from nirs4all_datasets.public_pull.read_bark_v2 import read_blocks


def _export(path, df):
    path.write_text("# test\n# test\n# doi 10.17632/pwfxgzz5fj.2\n" + df.to_csv(index=False))


def test_stems_exclude_taxon_means_and_require_reconciliation(tmp_path):
    paths = [tmp_path / "trees.csv", tmp_path / "means.csv"]
    axis = np.linspace(397.32, 1003.58, 204)
    df = pd.DataFrame(np.arange(200 * 204).reshape(200, 204) / 100000, columns=[f"wl{v}" for v in axis])
    df.insert(0, "tree_species", np.repeat([f"taxon_{n}" for n in range(10)], 20))
    means = df.groupby("tree_species").mean().reset_index().iloc[::-1]
    _export(paths[0], df)
    _export(paths[1], means)
    ((name, x, a, m),) = read_blocks(paths[::-1])
    assert name == "Individual trees" and m.observation_id.str.startswith("tree_").all()
    assert x.shape == (200, 204) and np.allclose(a, axis) and m.observation_id.is_unique
    assert np.allclose(x, df.iloc[:, 1:])
    assert m.taxon.tolist() == df.tree_species.tolist() and "sample_id" not in m
    means.iloc[2, 3] += 0.001
    _export(paths[1], means)
    with pytest.raises(ValueError, match="published means"):
        read_blocks(paths)
    df.iloc[0, 0] = df.iloc[-1, 0]
    _export(paths[0], df)
    with pytest.raises(ValueError, match="taxon counts"):
        read_blocks(paths)
