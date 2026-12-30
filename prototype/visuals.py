"""Generate display summaries beside canonical data. Never copy input tables or identifiers.

Run on the source workstation with the qualification package on PYTHONPATH. Read
one job object per line from stdin and write one compressed JSON result per line.
Paths are relative to the data root. Only the result belongs in the local preview.
"""

from __future__ import annotations

import base64
import gc
import gzip
import hashlib
import json
import sys
import warnings
from pathlib import Path
from typing import Any

import numpy as np
import pandas as pd
import pyarrow.parquet as pq

from nirs4all_datasets.qualify import metrics, profile


def display(value: Any) -> Any:
    """Quantize display coordinates without changing native grids or stored science."""
    if isinstance(value, dict):
        return {k: display(v) for k, v in value.items()}
    if isinstance(value, list):
        return [display(v) for v in value]
    if isinstance(value, float):
        return float(f"{value:.5g}") if np.isfinite(value) else None
    return value


def preview(matrix: np.ndarray, axis: np.ndarray, *, protected: bool = False) -> dict:
    """Summarize one source in isolation. Keep no row identities or row ordering."""
    result: dict[str, Any] = {}
    n, width = matrix.shape
    if n < 1 or width < 2:
        return result
    outline = protected or n < 5
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", RuntimeWarning)
        curve = metrics.spectral_curve(matrix, axis, max_points=120 if outline else 160)
        if curve and np.isfinite(curve["median"]).any():
            if outline:
                # A quantile of a singleton would disclose the measured spectrum.
                # Retain only the vertical pixel coordinates of a low-resolution outline.
                values = np.asarray(curve["median"])
                lo, hi = np.nanmin(values), np.nanmax(values)
                pixels = np.rint(100 * (values - lo) / (hi - lo or 1))
                result["curve"] = {"axis": curve["axis"], "median": profile._jsonify(pixels), "relative": True}
            else:
                result["curve"] = {**display(curve), "axis": curve["axis"]}
        scores = metrics.pca_score_plot(matrix)
    if scores:
        # Store occupied display cells only. Neither ordering nor row-level scores are exported.
        points = np.array([(p["x"], p["y"]) for p in scores["points"]])
        lo, hi = points.min(axis=0), points.max(axis=0)
        bins = 32 if protected else 100
        step = np.where(hi > lo, (hi - lo) / bins, 1)
        cells, counts = np.unique(np.rint((points - lo) / step).astype(int), axis=0, return_counts=True)
        scores["points"] = [{"x": float(x), "y": float(y), "count": int(k)} for (x, y), k in zip(lo + cells * step, counts, strict=True)]
        scores["projected"] = len(points)
        scores["grid"] = bins
        result["score_plot"] = {**scores, "points": display(scores["points"])}
    return result


def preview_block(
    matrix: np.ndarray,
    axis: np.ndarray,
    *,
    role: str,
    mask: np.ndarray | None = None,
    scene_means: bool = False,
    protected: bool = False,
) -> dict:
    """Summarize one verified band-last block from a specialist reader."""
    if matrix.ndim not in (2, 3) or axis.shape != (matrix.shape[-1],):
        raise ValueError("Block geometry mismatch")
    unit = "scene means" if scene_means else "pixels" if matrix.ndim == 3 else "rows"
    size = int(np.prod(matrix.shape[:-1]))
    positions = np.linspace(0, size - 1, min(size, 1600)).round().astype(int)
    index = np.unravel_index(positions, matrix.shape[:-1])
    sample = matrix[index].astype(float)
    if mask is not None:
        if mask.shape not in (matrix.shape, matrix.shape[:-1]):
            raise ValueError("Mask geometry mismatch")
        valid = mask[index].astype(bool)
        if valid.ndim == 1:
            sample = sample[valid]
        else:
            sample[~valid] = np.nan
    sample = sample[np.isfinite(sample).any(axis=1)]
    sample[~np.isfinite(sample)] = np.nan
    return {**preview(sample, axis, protected=protected), "shape": list(sample.shape), "role": role, "unit": unit}


def summarize_modes(job: dict) -> dict:
    """Summarize the two columns of a calculated mode table without broadening lines."""
    source = (Path(job["folder"]) / (job["id"] + ".json")).resolve()
    if not source.is_relative_to(Path.cwd()):
        raise ValueError("Source outside the data root")
    meta = json.loads(source.read_bytes())
    if meta["ID"] != job["id"] or meta["observed"] or not meta["verified"] or meta["representation"] != "discrete_calculated_modes":
        raise ValueError("Unverified mode table")
    table = source.with_suffix(".parquet")
    with table.open("rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != meta["sha256"]:
            raise ValueError("Mode table mismatch")
    columns = {}
    for key in ("frequency", "intensity"):
        arr = pq.read_table(table, columns=[key], use_threads=False)[key].to_numpy()
        if len(arr) != meta["modes"]:
            raise ValueError("Mode count mismatch")
        columns[key] = {"unit": meta[key + "_unit"], "histogram": metrics.histogram_bins(arr, n_bins=48)}
    return {"id": job["id"], "modes": {"sha256": meta["sha256"], "count": meta["modes"], "structures": meta["structures"], "columns": columns}}


def summarize(job: dict) -> dict:
    """Bind every input to the pinned source manifest before computing a summary."""
    if job.get("kind") == "modes":
        return summarize_modes(job)
    root = Path(job["folder"]).resolve()
    if not root.is_relative_to(Path.cwd()):
        raise ValueError("Source outside the data root")
    manifest = (root / "manifest.json").read_bytes()
    if hashlib.sha256(manifest).hexdigest() != job["manifest"]:
        raise ValueError("Manifest mismatch")
    files = {f["path"]: f["sha256"] for f in json.loads(manifest)["files"]}

    def verified(name: str) -> Path:
        path = (root / name).resolve()
        if not path.is_relative_to(root) or name not in files:
            raise ValueError("Unknown input")
        with path.open("rb") as stream:
            digest = hashlib.file_digest(stream, "sha256").hexdigest()
        if digest != files[name]:
            raise ValueError("Source hash mismatch")
        return path

    cfg = json.loads(verified("canonical/dataset.json").read_bytes())
    out: dict[str, Any] = {"id": job["id"], "manifest": job["manifest"], "sources": {}, "targets": {}}
    variables = cfg.get("variables")
    targets = [] if job["protected"] else job["targets"]
    table = None
    if variables and targets:
        key = variables["join_key"]
        df = pd.read_parquet(verified(variables["path"]))
        for y in targets:
            values = pd.to_numeric(df[y], errors="coerce").to_numpy(dtype="float64")
            if np.isfinite(values).sum() >= 5 and (hist := metrics.histogram_bins(values)):
                out["targets"][y] = hist
        if key == job["key"] and key == ("observation_id" if "observation_id" in df else "sample_id") and (key == "observation_id" or job["samples"]) and not df[key].isna().any() and df[key].is_unique:
            table = df
    for src in cfg["sources"]:
        name = src["source_id"]
        path = verified(src["path"])
        data = pq.read_table(path, use_threads=False)
        cols = [c for c in data.column_names if c not in ("sample_id", "observation_id")]
        frame = data.to_pandas(use_threads=False)
        del data
        array = frame[cols].to_numpy(dtype="float64")
        axis = profile._source_axis(cols)
        block = preview(array, axis, protected=job["protected"])
        block["shape"] = list(array.shape)
        del array
        if table is not None and job["key"] in frame and not frame[job["key"]].isna().any() and len(frame) >= 5:
            section: dict[str, Any] = {"spectral": {}}
            ys = [{"name": y, "role": "target", "type": "numeric"} for y in out["targets"]]
            profile._attach_xy_metrics([section], [frame], ys, table)
            block["xy"] = [pair for pair in section["spectral"].get("xy", []) if pair["n"] >= 5]
        out["sources"][name] = block
        del frame
    return profile._jsonify(out)


def main(jobs: Any) -> None:
    for job in jobs:
        try:
            body = json.dumps(summarize(job), allow_nan=False, separators=(",", ":")).encode()
            print(job["id"], base64.b64encode(gzip.compress(body, compresslevel=2)).decode(), flush=True)
        except Exception as exc:
            print(job["id"], "ERROR", type(exc).__name__, str(exc)[:65], flush=True)
        gc.collect()


if __name__ == "__main__":
    main(map(json.loads, sys.stdin))
