"""Recover food reference fields from verified, source-specific measurements."""

from __future__ import annotations

from pathlib import Path
from zipfile import ZipFile

import numpy as np
import pandas as pd


def _check(ok, message):
    if not ok:
        raise ValueError(message)


def _oil(files, frame):
    # The authors' Calculation_Oil_Batch_CV notebook indexes both CSVs by
    # the same row permutation. Preserve source_row and the original batches.
    with ZipFile(files["Oil_data.zip"]) as archive, archive.open("Oil_data/metadata.csv") as handle:
        annotations = pd.read_csv(handle, dtype=str)
    _check(list(annotations.columns) == ["batches", "labels", "category"], "Oil annotations schema")
    _check(len(annotations) == len(frame) == 560 and annotations.notna().all().all(), "Oil annotation count")
    _check(np.array_equal(frame.source_row, np.arange(2, 562)), "Oil spectral row order")
    counts = annotations.groupby(["labels", "batches"]).size()
    _check(len(counts) == 56 and counts.eq(10).all() and annotations.labels.nunique() == 8, "Oil classes and batches")
    _check(annotations.groupby("batches").category.nunique().eq(1).all() and annotations.category.value_counts().to_dict() == {"train": 320, "test": 240}, "Oil split")
    frame["oil_type"] = annotations.labels.to_numpy()
    frame["oil_batch"] = annotations.batches.to_numpy()
    frame["oil_partition"] = annotations.category.to_numpy()


def _roasted(files, frame):
    # The initial assays and ATR runs have a common lot key, but replicate
    # order is not shared. Only apply the lot mean to its three readings.
    book = files["Initial moisture content and water activity.xlsx"]
    assays = pd.read_excel(book, sheet_name="Initial moisture-water activity")
    _check(list(assays.columns) == ["Sample", "Moisture content (% wet basis)", "Moisture content (% dry basis)", "Water activity"], "Roasted coffee reference fields")
    _check(assays.shape == (27, 4) and np.array_equal(assays.Sample.notna(), np.arange(27) % 3 == 0), "Expected nine triplicate assays")
    lots = assays.Sample.ffill()
    _check(lots.groupby(lots).size().to_dict() == dict.fromkeys(range(1, 10), 3), "Duplicate or missing roast lots")
    refs = assays.iloc[:, 1:].astype(float)
    refs.columns = ["lot_moisture_wet_basis", "lot_moisture_dry_basis", "lot_water_activity"]
    wet, dry, aw = refs.to_numpy().T
    _check(np.isfinite(refs.to_numpy()).all() and ((wet > 0) & (wet < 100)).all() and ((aw >= 0) & (aw <= 1)).all(), "Roast reference range")
    _check(np.allclose(dry, 100 * wet / (100 - wet)), "Roast moisture bases disagree")
    means = refs.groupby(lots).mean()
    sample = pd.to_numeric(frame.sample_number)
    _check(sample.value_counts().to_dict() == dict.fromkeys(range(1, 10), 3), "Unexpected roast spectra per lot")
    for field in means:
        frame[field] = sample.map(means[field])


def _silverskin(frame):
    def decode(names):
        indicators = frame[names]
        _check(indicators.isin([0, 1]).all().all() and indicators.sum(axis=1).eq(1).all(), "Invalid silverskin indicator")
        return indicators.idxmax(axis=1)

    process = decode(["Washed", "Semi-dry"])
    variety = decode(["Caturra", "Colombia", "Castillo"])
    temperature = decode(["ED", "T(15ºC)", "T(25ºC)", "T(35ºC)"])
    hours = decode(["F(12h)", "F(24h)", "F(48h)"])
    parts = frame.Treatment.str.split("-", n=2, expand=True)
    conditions = (temperature + "-" + hours).where(temperature.ne("ED"), "ED-24")
    _check(parts[0].eq(process.map({"Washed": "W", "Semi-dry": "SD"})).all() and parts[2].eq(conditions).all(), "Silverskin treatment conflict")
    _check(hours[temperature.eq("ED")].eq("F(24h)").all(), "Unknown ED duration")
    _check(frame.moisture_wet_basis.between(0, 100).all(), "Silverskin moisture outside wet basis")
    frame["coffee_process"] = process
    # Respect the unresolved Castillo/Caturra conflict in ten rows.
    frame["coffee_cultivar"] = variety.where(variety.eq(parts[1]))
    frame["fermentation_temperature"] = temperature.map({"T(15ºC)": 15, "T(25ºC)": 25, "T(35ºC)": 35})
    frame["fermentation_duration"] = hours.map({"F(12h)": 12, "F(24h)": 24, "F(48h)": 48}).astype(float)


def _chicken(frame):
    code = frame.roi_code.str.extract(r"^P?(\d+)", expand=False)
    _check(code.notna().all(), "Missing chicken grouping prefix")
    # Conservative block groups only. The six additional spectra reappear
    # in the absorbance table with the same codes after -log10.
    if "myopathy" in frame:
        frame["chicken_group"] = "ROI-" + code
        frame["roi_myopathy"] = frame.myopathy.replace("", np.nan)
    else:
        frame["chicken_group"] = "Storage-" + code
        frame["wooden_breast_grade"] = frame.WB
        frame["spaghetti_meat_grade"] = frame.SM
        frame["storage_stage"] = frame.storage_time


def recover(slug, paths, blocks):
    """Attach reference columns without modifying spectra, keys or source labels."""
    files = {Path(p).name: p for p in paths}
    output = []
    for name, x, axis, metadata in blocks:
        frame = metadata.copy()
        if slug == "latvia_atr_honey":
            flowers = {"clo": "Clover", "lin": "Linden", "wil": "Willow", "rap": "Rapeseed", "buck": "Buckwheat", "hea": "Heather", "api": "Apiaceae", "ras": "Raspberry", "man": "Manuka"}
            prefix = frame.column_code.str.extract(r"^([A-Za-z]+)_\d+$", expand=False)
            frame["floral_origin"] = prefix.str.lower().map(flowers)
            _check(frame.floral_origin.notna().all(), "Unknown honey prefix")
        elif slug == "guo_food_oils_raman":
            _oil(files, frame)
        elif slug == "chicken_myopathy_hsi":
            _chicken(frame)
        elif slug == "chickpea_salt_channels":
            _check(set(frame.Category) == {"Control", "20 mM", "40 mM", "60 mM"}, "Chickpea treatments")
            frame["nacl_treatment"] = frame.Category
        elif slug == "coffee_parchment_atr":
            frame["postharvest_method"] = frame.postharvest
            frame["coffee_fraction"] = frame.fraction
        elif slug == "coffee_defects_atr":
            frame["defect_category"] = frame["Defect category"]
            frame["defect_status"] = frame["Defect status"]
            frame["processing_stage"] = frame["Processing stage"]
            _check(frame.defect_category.eq("Defect-free").equals(frame.defect_status.eq("Defect-free")), "Coffee defect conflict")
        elif slug == "coffee_silverskin_atr":
            _silverskin(frame)
        elif slug == "garlic_raman_pls":
            frame["rf_exposure_duration"] = frame.Hour
        elif slug == "salt_spirit_raman":
            _check(set(frame.Label) == {"0", "1"} and frame.material.eq(name).all(), "Unknown Raman product codes")
            if name == "Spirit":
                frame["spirit_vintage"] = frame.Label.map({"0": "5-year", "1": "26-year"})
            elif name == "Salt":
                frame["salt_class"] = frame.Label.map({"0": "Salt 0", "1": "Salt 1"})
            else:
                raise ValueError("Unknown Raman material")
        elif slug == "specialty_roast_atr":
            _roasted(files, frame)
        output.append((name, x, axis, frame))
    return output
