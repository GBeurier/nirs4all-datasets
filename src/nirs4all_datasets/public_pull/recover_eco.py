"""Recover ecological references without filling gaps or changing spectral keys."""

import numpy as np
import pandas as pd


def _check(condition, reason):
    if not condition:
        raise ValueError(reason)


def _attach(meta, refs, keys, *, repeated=False):
    """Match complete key sets even when tables are in different orders."""
    for frame in meta, refs:
        _check(not frame[keys].isna().any().any(), "missing ecological key")
    left = pd.MultiIndex.from_frame(meta[keys])
    right = pd.MultiIndex.from_frame(refs[keys])
    _check(right.is_unique and (repeated or left.is_unique), "duplicate ecological key")
    _check(set(left) == set(right), "unmatched ecological keys")
    out = meta.merge(refs, on=keys, how="left", sort=False, validate="m:1" if repeated else "1:1")
    out.index = meta.index
    return out


def _leaves(paths, meta):
    refs = pd.read_csv(paths[-1], skiprows=2, dtype=str, encoding="utf-8-sig")
    refs = refs[["sample_ID", "bush_ID", "species"]].rename(columns={"sample_ID": "leaf"})
    codes = {"C": "Corylus avellana", "F": "Frangula alnus", "L": "Lonicera xylosteum"}
    _check(refs.species.isin(codes).all() and refs.bush_ID.notna().all(), "invalid Viikki dictionary")
    _check(
        refs.leaf.str.split("_").str[0].eq(refs.species).all() and refs.leaf.str.rsplit("_", n=1).str[0].eq(refs.bush_ID).all(),
        "conflicting leaf identifiers",
    )
    refs["species"] = refs.species.map(codes)
    return _attach(meta, refs, ["leaf"])


def _branches(paths, meta):
    keys = ["tree_ID", "tree_species"]
    fields = [
        "dbh",
        "tree_height",
        "branch_height",
        "crown_base_height",
        "branch_total_length",
        "branch_length_to_0_5cm",
    ]
    trees = pd.read_csv(paths[-1], dtype={"tree_ID": str}, encoding="utf-8-sig")
    _check(trees.tree_ID.is_unique and len(trees) == 21, "ambiguous tree reference")
    trees[fields] = trees[fields].astype(float)
    _check(np.isfinite(trees[fields]).all().all(), "invalid tree measurement")
    return _attach(meta, trees[keys + fields], keys, repeated=True)


def _stand(meta, include_decomposed):
    coverage = ["Vascular plant", "Non-vascular plant", "Intact plant litter", "Decomposed plant litter", "Lichen"]
    fields = [
        "Basal area [m² ha⁻¹]",
        "Tree height [m]",
        "DIFN",
        "PAIe",
        "%-Pine",
        "%-Spruce",
        "%-Broadleaf",
        *coverage,
    ]
    values = meta[fields].astype(float)
    _check(np.isfinite(values).all().all(), "missing stand measurement")
    _check(np.allclose(values[coverage].sum(axis=1), 1.0), "invalid fractional covers")
    _check(values.groupby(meta["Stand nr"]).nunique().eq(1).all().all(), "inconsistent stand references")
    _check(meta.groupby("Stand nr").Position.nunique().eq(15).all(), "incomplete transect")
    _check(include_decomposed or values["Decomposed plant litter"].eq(0).all(), "unexpected Finnish litter")
    meta[fields] = values
    return meta


def _chiloe(meta):
    # Acuña-Ruz & Mattar (2020), PANGAEA.919536, Acuna_pictures.zip.
    # Hand-read tray tags. The same n prefix occurs on both kinds of material.
    sand = ["n69", "n70", "n71", "n72", "n73", "n74", "n75", "n84", "n85", "n86", "n100", "n101", "n102"]
    trays = (
        ("t01", "t02", "t03", "t04", "t05", "t06", "t07", "t08", "n52", "n54", "n60"),  # 2 and 3
        ("n04", "n08", "n17", "n90", "c01", "c02", "c03", "c04", "n24", "n26", "n28", "n31", "n33", "n35"),
        ("p01", "p02", "b01", "b02", "b03", "b04", "b05", "b06", "b07"),
        ("f01", "f02", "f03", "f04", "f05", "f06", "f07"),
        ("n37", "n44", "n47"),
    )
    debris = [tag for tray in trays for tag in tray]
    classes = dict.fromkeys(sand, "beach_sediment") | dict.fromkeys(debris, "anthropogenic_debris")
    event = meta["Event 2"]
    _check(set(event) == set(classes) | {"alga", "conc", "n20", "n58"}, "unknown tray tag")
    _check(meta["Sample ID"].str.split("_").str[0].eq(event).all(), "tray tag and sample code differ")
    meta["material_origin"] = event.map(classes)
    return meta


def _foliage(paths, blocks):
    """Recover only the published top-of-canopy groups of Hovi et al. (2022)."""
    table = next(p for p in paths if p.name == "sample_list.csv")
    samples = pd.read_csv(table, dtype=str)
    species = ["PI_AB", "PI_SY", "BE_PE", "AL_GL", "PO_TR"]
    top = samples.canopy_position.eq("TOP") & samples.species.isin(species)
    count = samples.species[top].value_counts().to_dict()
    _check(
        len(samples) == 267 and count == dict(zip(species, [54, 36, 18, 9, 9], strict=True)),
        "unexpected foliage groups",
    )
    signals = {}
    for name, x, axis, m in blocks:
        _check(
            len(x) == len(samples) and m.file_row.astype(int).tolist() == list(range(2, 269)) and m.source_table.eq(name).all() and np.array_equal(axis, np.arange(350, 2501)),
            "unexpected foliage order",
        )
        signals[name] = x[:, np.array([490, 560, 665, 865]) - 350]
    # The author-supplied row order must reproduce S1.6 for both optics and age cohorts.
    # This check cannot establish a leaf identity or distinguish within-group permutations.
    for signal, published in (
        ("reflectance", [[0.063, 0.160, 0.057, 0.492], [0.057, 0.131, 0.053, 0.492]]),
        ("transmittance", [[0.042, 0.102, 0.042, 0.414], [0.040, 0.073, 0.040, 0.358]]),
    ):
        both = (signals[signal + "_A"] + signals[signal + "_B"]) / 2
        spruce = top & samples.species.eq("PI_AB")
        means = [both[(spruce & samples.age_cohort.eq(age)).to_numpy()].mean(axis=0) for age in ("c0", "c1")]
        _check(np.array_equal(np.round(means, 3), published), "foliage groups fail published means")
    for _, _, _, meta in blocks:
        meta["canopy_species"] = samples.species.where(top).to_numpy()
        meta["needle_cohort"] = samples.age_cohort.where(top & samples.species.isin(["PI_AB", "PI_SY"])).to_numpy()


def recover(slug, paths, blocks):
    """Keep the original block order, observation keys, missing cells and spectral values."""
    out = []
    for name, x, a, metadata in blocks:
        m = metadata.copy()
        if slug == "viikki_leaf_optics":
            m = _leaves(paths, m)
        elif slug == "finland_branch_optics":
            m = _branches(paths, m)
        elif slug == "baltic_bark_reflectance":
            _check(len(m) == m.taxon.nunique() == 10, "unexpected species means")
        elif slug == "helsinki_boreal_foliage_optics":
            m["tree_species"] = m.species.replace({"PICGLAA": "PICGLA"})
            _check(m.tree_species.nunique() == 25, "unknown Helsinki species code")
        elif slug in ("hyytiala_understory", "hemiboreal_understory"):
            m = _stand(m, slug == "hemiboreal_understory")
        elif slug == "chiloe_marine_debris_tir":
            m = _chiloe(m)
        elif slug == "red_clover_broomrape_reflectance":
            _check(
                m.treatment.map({"healthy": 0, "parasitized": 1}).eq(m.treatment_code.astype(int)).all(),
                "clover label mismatch",
            )
        out.append((name, x, a, m))
    if slug == "three_site_tree_foliage_optics":
        _foliage(paths, out)
    return out
