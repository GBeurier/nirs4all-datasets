"""Recover documented material labels and nominal treatments without changing spectral blocks."""

from __future__ import annotations

import numpy as np
import pandas as pd

_FIBRE = {
    # Bath archive index and article figures. No target for background scans.
    "fig5HCF": "pMBA on gold",
    "fig5solidcore": "pMBA on gold",
    "fig6y": "Ethylene glycol",
    "ethyleneglycolv2": "Ethylene glycol",
    "fig8y": "Ethylene glycol",
    "fig9y": "Porcine fat",
    "fig10porcinefat": "Porcine fat",
    "fig10porcinemeat": "Porcine meat",
    "fig11nofibre": "Porcine fat",
    "fig11throughfibre": "Porcine fat",
}
_BACKGROUND = {"fig4yHCF", "fig4ysolidcore", "fig6back", "fig8back", "fig9back", "fig11back"}
_SHIFTED = {
    "figure_6": "Sesame oil",
    "figure_7a": "Sesame oil",
    "figure_7b": "Sesame oil",
    "figure_7c": "Sesame oil",
    "figure_7d": "Sesame oil",
    "figure_8": "Sesame oil",
    "figure_10": "Human lung tissue",
}
_DOSES = {
    "Synthetic indistinguishable labels": "synthetic_nominal_nmolar",
    "Cellular miR-210-3p_Cy3": "cellular_mir210_nominal_nmolar",
    "Cellular miR-9-3p_Cy5.5": "cellular_mir9_nominal_nmolar",
}
_ANALYTES = {
    "4ABT": "4-aminobenzenethiol",
    "BT": "Benzenethiol",
    "MB": "Methylene blue",
    "AAP": "Acetaminophen",
}
_STAGES = {"00d": 0, "01d": 1, "07d": 7, "14d": 14, "28d": 28, "56d": 56}


def _shifted(blocks):
    """Confirm both processing illustrations by exact equality to the Figure 7b input."""
    references = {sheet: (x, a) for _, x, a, frame in blocks if frame["figure"].eq("figure_7b").all() for sheet in frame["source_sheet"]}
    for _, x, a, frame in blocks:
        fig = frame["figure"].unique().item()
        sheet = frame["source_sheet"].unique().item()
        if fig == "figure_4":
            key = {"a": "785.1980 nm", "b": "785.844 nm"}[sheet]
            rx, ra = references[key]
            if not np.array_equal(a, ra) or not np.array_equal(x, rx):
                raise ValueError("Unverified processing illustration")
            material = "Sesame oil"
        elif fig == "figure_9":
            material = {"raw data": "Cryptocyanine in ethanol", "pure ethanol": "Ethanol"}[sheet]
        else:
            material = _SHIFTED[fig]
        frame["raman_material"] = material


def _nanosheets(name, frame):
    for column in _DOSES.values():
        frame[column] = np.nan
    if name not in _DOSES:
        if name not in {"Raman_MoS2_MoS2@Au", "MoS2@Au_Cy3_Cy5.5 controls"}:
            raise ValueError("Unexpected nanosheet series")
        return
    levels = frame["native_condition"]
    if not frame["series_name"].eq(name).all() or levels.isna().any() or not levels.is_unique:
        raise ValueError("Ambiguous concentration headers")
    doses = levels.mask(levels.eq("Blank")).str.extract(r"^(\d+(?:\.\d+)?) nM$", expand=False)
    if not np.array_equal(doses.isna(), levels.eq("Blank")):
        raise ValueError("Expected nM or Blank")
    frame[_DOSES[name]] = doses.astype(float)


def _sargassum(name, frame):
    if name == "Measured standards":
        frame["decomposition_days"] = np.nan
        frame["sargassum_fraction"] = pd.Series(index=frame.index, dtype="string")
        return
    stages = frame["stage_code"]
    campaign = frame["campaign_code"]
    if not stages.isin([*_STAGES, "NDS"]).all() or not campaign.isin(["Ma23", "Ma24"]).all() or not np.array_equal(campaign.eq("Ma24"), stages.eq("NDS")):
        raise ValueError("Unexpected decomposition series")
    frame["decomposition_days"] = stages.map(_STAGES).astype(float)
    frame["sargassum_fraction"] = frame["material_code"].map({"CE": "Aqueous crude extract", "SB": "Solid biomass"})
    if frame["sargassum_fraction"].isna().any():
        raise ValueError("Unknown fraction")


def _sediments(frame):
    # The unheated reference has no documented temperature.
    temperatures = {
        **{f"Clay minerals {temp}ºC 4h": temp for temp in range(300, 901, 100)},
        "Anhydrite_gypsum heated to 600ºC 2h": 600,
        "Bassanite_gypsum heated to 300ºC 2h": 300,
    }
    names = frame["material_label"]
    if set(names[names.str.contains("ºC", regex=False)]) != set(temperatures):
        raise ValueError("Unexpected thermal treatments")
    frame["heating_temperature_c"] = names.map(temperatures).astype(float)
    frame["reference_material"] = names.str.partition("_")[0].str.replace(r"^Clay minerals (?:[3-9]00ºC 4h|unheated)$", "Clay minerals", regex=True)


def recover(slug, paths, blocks):
    """Add reference columns only. Preserve raw names, order, repeated views and native grids."""
    result = [(name, x, a, frame.copy()) for name, x, a, frame in blocks]
    if slug == "bath_shifted_excitation":
        _shifted(result)
    if slug == "essential_antibiotic_powders":
        # Exact agreement with the complete ATR reference panel only.
        (panel,) = [set(frame["molecule_label"]) for name, _, _, frame in result if name == "ATR-FTIR 1000"]
        if len(panel) != 14:
            raise ValueError("Invalid reference panel")
    for name, _, _, frame in result:
        if slug == "bath_hollow_core_raman":
            keys = frame["observation_id"]
            if not keys.isin([*_FIBRE, *_BACKGROUND, "fig5solidcore1sec"]).all():
                raise ValueError("Unknown fibre trace")
            frame["raman_material"] = keys.map(_FIBRE)
        elif slug == "mos2_gold_raman":
            _nanosheets(name, frame)
        elif slug == "toffolo_sediments_ftir":
            _sediments(frame)
        elif slug == "pelagic_sargassum_atr":
            _sargassum(name, frame)
        elif slug == "essential_antibiotic_powders":
            labels = frame["molecule_label"]
            frame["antibiotic_reference"] = labels.where(labels.isin(panel))
        elif slug == "high_order_sers":
            frame["deposition_analyte"] = frame["compound_code"].map(_ANALYTES)
            if frame["deposition_analyte"].isna().any():
                raise ValueError("Unknown SERS compound")
    # HCl molarity and tissue type are already explicit in the source reader.
    return result
