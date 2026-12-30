"""Small synthetic fixtures for documented nominal and material reference extraction."""

import numpy as np
import pandas as pd
import pytest

from nirs4all_datasets.public_pull.recover_raman import recover


def _block(name, **metadata):
    frame = pd.DataFrame(metadata)
    return name, np.ones((len(frame), 3)), np.arange(3.0), frame


def test_fibre_leaves_background_and_undocumented_trace_blank():
    source = _block("Figure 5", observation_id=["fig5solidcore", "fig5solidcore1sec", "fig9back", "fig9y"])
    ((_, x, a, frame),) = recover("bath_hollow_core_raman", [], [source])
    assert x is source[1] and a is source[2]
    pd.testing.assert_frame_equal(frame[source[3].columns], source[3])
    assert frame["raman_material"].dropna().tolist() == ["pMBA on gold", "Porcine fat"]


def test_illustration_requires_exact_profile_and_grid():
    first = _block("example", figure=["figure_4"], source_sheet=["a"])
    paired = _block("reference", figure=["figure_7b"], source_sheet=["785.1980 nm"])
    assert recover("bath_shifted_excitation", [], [first, paired])[0][-1]["raman_material"].item() == "Sesame oil"
    for index in (1, 2):
        bad = list(first)
        bad[index] = first[index] + 1
        with pytest.raises(ValueError, match="illustration"):
            recover("bath_shifted_excitation", [], [bad, paired])


def test_native_dose_headers_never_merge_probes_or_assign_zero_to_a_blank():
    groups = ["Synthetic indistinguishable labels", "Cellular miR-210-3p_Cy3", "Cellular miR-9-3p_Cy5.5"]
    blocks = [_block(k, series_name=[k, k], native_condition=["Blank", "0.018 nM"]) for k in groups]
    frames = [b[3] for b in recover("mos2_gold_raman", [], blocks)]
    doses = pd.concat(frames, ignore_index=True).filter(like="nmolar")
    assert doses.shape == (6, 3)
    assert doses.notna().sum(axis=1).tolist() == [0, 1, 0, 1, 0, 1]
    assert doses.sum(axis=0).tolist() == [0.018] * 3
    assert doses.iloc[3]["cellular_mir210_nominal_nmolar"] == 0.018
    blocks[0][3].loc[0, "native_condition"] = "10 pM"
    with pytest.raises(ValueError, match="nM"):
        recover("mos2_gold_raman", [], blocks)


def test_decomposition_codes_are_not_ordinals():
    batch = _block("Crude extract", campaign_code=["Ma23", "Ma24", "Ma23"], stage_code=["07d", "NDS", "00d"], material_code=["CE"] * 3)
    standards = _block("Measured standards", reading=["Sodium alginate"])
    out = recover("pelagic_sargassum_atr", [], [batch, standards])
    assert out[0][3]["decomposition_days"].dropna().tolist() == [7.0, 0.0]
    assert out[0][3]["sargassum_fraction"].tolist() == ["Aqueous crude extract"] * 3
    assert out[1][3][["decomposition_days", "sargassum_fraction"]].isna().all().all()
    batch[3].loc[1, "campaign_code"] = "Ma23"
    with pytest.raises(ValueError, match="decomposition"):
        recover("pelagic_sargassum_atr", [], [batch])


def test_clay_reference_separates_heating_from_material():
    labels = [f"Clay minerals {k}ºC 4h" for k in range(300, 901, 100)]
    labels.extend(["Clay minerals unheated", "Anhydrite_gypsum heated to 600ºC 2h", "Bassanite_gypsum heated to 300ºC 2h", "Bone modern"])
    source = _block("Sediments ATR", material_label=labels)
    frame = recover("toffolo_sediments_ftir", [], [source])[0][3]
    assert frame["heating_temperature_c"].isna().tolist() == [False] * 7 + [True, False, False, True]
    assert frame["reference_material"].tolist() == ["Clay minerals"] * 8 + ["Anhydrite", "Bassanite", "Bone modern"]


def test_panel_requires_exact_antibiotic_name():
    panel = _block("ATR-FTIR 1000", molecule_label=["Ampicillin"] + [f"other {n}" for n in range(13)])
    extra = _block("Raman", molecule_label=["Ampicillin", "Ampicilin"])
    frame = recover("essential_antibiotic_powders", [], [panel, extra])[1][3]
    assert frame["antibiotic_reference"].dropna().tolist() == ["Ampicillin"]
    assert frame["molecule_label"].tolist() == ["Ampicillin", "Ampicilin"]


def test_unknown_compound_is_rejected():
    with pytest.raises(ValueError, match="compound"):
        recover("high_order_sers", [], [_block("SERS", compound_code=["unknown"])])
