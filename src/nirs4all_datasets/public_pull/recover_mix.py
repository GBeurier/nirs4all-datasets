"""Provider labels and exact spectrum linkage for infrared and Raman collections."""

import numpy as np
import pandas as pd

from .measured import require


def match_classes(x, other):
    """Match original binary64 values in every channel. Forbid collisions on either side."""
    require(other.shape[1] == x.shape[1] + 1 and np.isfinite(other).all() and np.isfinite(x).all(), "Invalid discriminant matrix")
    keys = [r.tobytes() for r in np.asarray(other[:, :-1], dtype="<f8")]
    queries = [r.tobytes() for r in np.asarray(x, dtype="<f8")]
    require(len(set(keys)) == len(keys) and len(set(queries)) == len(queries), "Ambiguous spectrum")
    require(set(other[:, -1]) == {0, 1}, "Unexpected classes")
    labels = dict(zip(keys, other[:, -1], strict=True))
    return [str(int(labels[k])) if k in labels else None for k in queries]


def recover(slug, paths, blocks):
    ((name, x, a, frame),) = blocks
    m = frame.copy()
    if slug == "pvdf_phases_ftir":
        m["pvdf_phase"] = m.specimen_file.str.extract(r"^1micron_(amorphous|alpha|beta|gamma)-PVDF_FTIR_at_160C\.xlsx$", expand=False)
        require(len(m) == m.pvdf_phase.nunique() == 4, "Unexpected PVDF phase")
    elif slug == "polymer_pellets_atr":
        # Explicit labels only: PA12 and PA6 have chemically significant digits.
        codes = {"PA12.txt": "PA12", "PA6.txt": "PA6", "PMMA1.txt": "PMMA", "HDPE2.txt": "HDPE", "LDPE2.txt": "LDPE", "PU.txt": "PU", "SBS2.txt": "SBS", "PLA WHITE3.txt": "PLA", "OSMOR3.txt": None}
        require(set(m.specimen_file) == set(codes) and len(m) == len(codes), "Unexpected pellet label")
        m["polymer_label"] = m.specimen_file.map(codes)
    elif slug == "beta_glucan_extracts_atr":
        require(m.material.value_counts().to_dict() == {"cereal": 27, "mushroom": 24} and m.groupby("extract_group").material.nunique().eq(1).all(), "Extract classes")
    elif slug == "evoo_ageing_raman":
        require(set(m.ageing_days) == {0, 4, 9, 18, 27, 53} and m.groupby("oil_code").ageing_days.nunique().eq(6).sum() == 5, "Ageing schedule")
    elif slug == "milk_water_levels_nir":
        (p,) = [p for p in paths if p.name == "Qualitative Discriminant.xlsx"]
        other = pd.read_excel(p, header=None).to_numpy(float)
        require(other.shape == (187, 902) and x.shape == (160, 901), "Milk discriminant support")
        m["discriminant_code"] = match_classes(x, other)
        levels = [86.9, 87.9, 88.9, 89.9, 90.9, 91.9, 92.9, 93.9]
        require(set(m.reported_level) == set(levels), "Unexpected total water levels")
        expected = m.reported_level.eq(86.9).map({True: "0", False: "1"})
        observed = m.discriminant_code.notna()
        require(m.loc[observed, "discriminant_code"].eq(expected[observed]).all(), "Control mismatch")
        m["adulteration_status"] = expected.map({"0": "control", "1": "water added"})
        require(
            m.discriminant_code.value_counts().to_dict() == {"0": 18, "1": 140} and m.loc[m.discriminant_code.isna(), "observation_id"].tolist() == ["row_19", "row_20"] and m.reported_level.value_counts().eq(20).all(),
            "Milk label overlap",
        )
    else:
        raise ValueError(f"Unknown reference collection {slug}")
    return [(name, x, a, m)]
