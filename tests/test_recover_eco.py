"""Small synthetic checks for keyed and group-only ecological references."""

import numpy as np
import pandas as pd
import pytest

from nirs4all_datasets.public_pull.recover_eco import recover


def _block(meta):
    return "demo", np.ones((len(meta), 2)), np.arange(2), meta


def test_leaf_dictionary_is_order_independent_and_requires_bijection(tmp_path):
    p = tmp_path / "description.csv"
    header = "# note\n# note\nsample_ID,bush_ID,species\n"
    p.write_text(header + "C_01_01,C_01,C\nL_01_02,L_01,L\n")
    block = _block(pd.DataFrame({"leaf": ["L_01_02", "C_01_01"]}))
    _, x, axis, m = recover("viikki_leaf_optics", [p], [block])[0]
    assert x is block[1] and axis is block[2] and "species" not in block[3]
    assert m.species.tolist() == ["Lonicera xylosteum", "Corylus avellana"]
    assert m.bush_ID.tolist() == ["L_01", "C_01"]
    p.write_text(header + "C_01_01,C_01,C\nC_01_01,C_01,C\n")
    with pytest.raises(ValueError, match="duplicate"):
        recover("viikki_leaf_optics", [p], [block])
    p.write_text(header + "C_01_01,C_01,C\nL_01_01,L_01,L\n")
    with pytest.raises(ValueError, match="unmatched"):
        recover("viikki_leaf_optics", [p], [block])


def test_branch_measures_are_shared_only_within_tree(tmp_path):
    p = tmp_path / "sampled_tree_descriptions.csv"
    ids = np.arange(1, 22)
    table = pd.DataFrame(
        {
            "tree_ID": ids,
            "tree_species": "pine",
            "dbh": ids + 10,
            "tree_height": 12,
            "branch_height": 5,
            "crown_base_height": 1,
            "branch_total_length": 3,
            "branch_length_to_0_5cm": 2,
        }
    )
    table.iloc[::-1].to_csv(p, index=False)
    m = pd.DataFrame({"tree_ID": ids.repeat(2).astype(str), "tree_species": "pine"})
    result = recover("finland_branch_optics", [p], [_block(m)])[0][3]
    assert np.array_equal(result.dbh, (ids + 10).repeat(2))
    m.loc[0, "tree_species"] = "spruce"
    with pytest.raises(ValueError, match="unmatched"):
        recover("finland_branch_optics", [p], [_block(m)])


def test_understory_cannot_assign_different_values_to_one_stand():
    m = pd.DataFrame(
        {
            "Stand nr": "3",
            "Position": np.arange(15) + 1,
            "Vascular plant": 0.3,
            "Non-vascular plant": 0.2,
            "Intact plant litter": 0.5,
            "Decomposed plant litter": 0,
            "Lichen": 0,
            "DIFN": 0.25,
            "PAIe": 2,
            "Basal area [m² ha⁻¹]": 15,
            "Tree height [m]": 19,
            "%-Pine": 90,
            "%-Spruce": 10,
            "%-Broadleaf": 0,
        }
    )
    m.loc[10, "PAIe"] = 3
    with pytest.raises(ValueError, match="inconsistent stand"):
        recover("hyytiala_understory", [], [_block(m)])


def test_three_site_invalid_reference_or_order_stops_label_assignment(tmp_path):
    p = tmp_path / "sample_list.csv"
    m = pd.DataFrame(
        {
            "species": np.repeat(["PI_AB", "PI_SY", "BE_PE", "AL_GL", "PO_TR", "other"], [54, 36, 18, 9, 9, 141]),
            "age_cohort": ["c1"] * 27 + ["c0"] * 240,
            "canopy_position": "TOP",
        }
    )
    m.to_csv(p, index=False)
    labels = ["reflectance_A", "reflectance_B", "transmittance_A", "transmittance_B"]
    blocks = [
        (
            name,
            np.zeros((267, 2151)),
            np.arange(350, 2501),
            pd.DataFrame({"source_table": name, "file_row": np.arange(2, 269)}),
        )
        for name in labels
    ]
    with pytest.raises(ValueError, match="published means"):
        recover("three_site_tree_foliage_optics", [p], blocks)
    blocks[0][3].loc[0, "file_row"] = 10
    with pytest.raises(ValueError, match="order"):
        recover("three_site_tree_foliage_optics", [p], blocks)


def test_clover_numeric_code_is_a_check_not_a_quantitative_trait():
    m = pd.DataFrame({"treatment": ["healthy", "parasitized"], "treatment_code": [0, 0]})
    with pytest.raises(ValueError, match="clover"):
        recover("red_clover_broomrape_reflectance", [], [_block(m)])


def test_chiloe_mixed_prefix_and_missing_codes():
    tags = ["alga", "conc"]
    for prefix, nums in (
        ("t", range(1, 9)),
        ("c", range(1, 5)),
        ("b", range(1, 8)),
        ("f", range(1, 8)),
        ("p", range(1, 3)),
        (
            "n",
            [
                4,
                8,
                17,
                20,
                24,
                26,
                28,
                31,
                33,
                35,
                37,
                44,
                47,
                52,
                54,
                58,
                60,
                69,
                70,
                71,
                72,
                73,
                74,
                75,
                84,
                85,
                86,
                90,
                100,
                101,
                102,
            ],
        ),
    ):
        tags.extend(f"{prefix}{n:02}" for n in nums)
    m = pd.DataFrame({"Event 2": tags + ["n44", "n44"], "Sample ID": tags + ["n44_inside", "n44_outside"]})
    out = recover("chiloe_marine_debris_tir", [], [_block(m)])[0][3].set_index("Sample ID")
    assert out.at["n44_inside", "material_origin"] == out.at["n44_outside", "material_origin"] == "anthropogenic_debris"
    assert out.at["n69", "material_origin"] == "beach_sediment"
    assert pd.isna(out.at["n58", "material_origin"])
    assert pd.isna(out.at["n20", "material_origin"])
