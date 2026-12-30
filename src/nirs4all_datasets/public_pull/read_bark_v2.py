"""Read the individual stem spectra in Juola et al., Mendeley Data release 2."""

import io

import numpy as np
import pandas as pd


def _check(condition, reason):
    if not condition:
        raise ValueError(reason)


def _bark_table(path):
    lines = path.read_text(encoding="utf-8-sig").splitlines()
    _check(len(lines) > 4 and all(s.startswith("#") for s in lines[:3]), "missing stem bark citation")
    _check("10.17632/pwfxgzz5fj.2" in lines[2], "unexpected stem bark edition")
    data = pd.read_csv(io.StringIO("\n".join(lines[3:])), encoding="utf-8-sig")
    _check(data.columns[0] == "tree_species" and data.shape[1] == 205, "unexpected bark schema")
    cols = list(data.columns[1:])
    _check(all(k.startswith("wl") for k in cols), "unknown bark axis")
    axis = np.asarray([float(k[2:]) for k in cols])
    _check(axis[0] == 397.32 and axis[-1] == 1003.58 and (np.diff(axis) > 0).all(), "invalid bark grid")
    _check(data.tree_species.notna().all() and data.tree_species.str.strip().ne("").all(), "missing bark species")
    _check(np.isfinite(data[cols].to_numpy(dtype=float)).all(), "invalid bark observations")
    return data, axis


def read_blocks(paths, spec=None):
    """Emit the 200 stems only. The ten published prototypes are a consistency check."""
    _check(len(paths) == 2, "both stem bark tables are required")
    (trees, axis), (means, mean_axis) = sorted(
        (_bark_table(path) for path in paths), key=lambda pair: -len(pair[0])
    )
    _check(len(trees) == 200 and len(means) == 10 and means.tree_species.is_unique, "unexpected stem counts")
    _check(np.array_equal(axis, mean_axis) and trees.columns.equals(means.columns), "inconsistent bark grids")
    counts = trees.tree_species.value_counts()
    _check(set(counts.index) == set(means.tree_species) and counts.eq(20).all(), "invalid bark taxon counts")
    x = trees.iloc[:, 1:].to_numpy(dtype=float)
    _check(np.unique(x, axis=0).shape[0] == 200, "duplicate stem spectrum")
    calculated = trees.groupby("tree_species").mean().loc[means.tree_species]
    _check(
        np.allclose(calculated.to_numpy(), means.iloc[:, 1:].to_numpy(), rtol=0, atol=1e-12),
        "published means disagree with stem measurements",
    )
    # File row numbers identify observations only. This release has no named tree identifiers.
    metadata = pd.DataFrame(
        {"observation_id": ["tree_" + str(row) for row in range(5, 205)], "taxon": trees.tree_species}
    )
    return [("Individual trees", x, axis, metadata)]
