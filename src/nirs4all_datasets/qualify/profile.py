"""Build a dataset identity ``card.json`` directly from the canonical Parquet (schema 2.0).

The card is the qualification protocol's output: hand-authored identity/provenance/governance (the
descriptor) joined with computed alignment, per-source spectral, per-variable, split, and integrity
sections. It is re-derivable from the canonical bytes alone — :func:`build_card` reads
``canonical/dataset.json`` (via :func:`canonical.resolve_config`) and each source/variables/splits
Parquet, never the raw files — so a ``--protocol-refresh`` (bumping :data:`registry.PROTOCOL_VERSION`)
re-qualifies without rebuilding canonical bytes.

The numerics are not reimplemented here: they are the registered metrics
(:mod:`nirs4all_datasets.qualify.registry`, wrapping :mod:`metrics`) and the PCA of
Methods. Card invariants: every section key is stable (a failed optional
computation becomes ``None`` plus a ``warnings[]`` entry, never a dropped key) and every float is
finite-sanitized (no NaN/Inf in the JSON). The card is robust to no-Y (``variables == []``) and to
many-Y (e.g. OSSL's 53 targets + metadata).
"""
from __future__ import annotations

import json
import math
import os
from datetime import UTC, datetime
from functools import lru_cache
from pathlib import Path
from typing import Any

import numpy as np
import pandas as pd

from nirs4all_datasets.canonical import resolve_config
from nirs4all_datasets.curation import card_curation
from nirs4all_datasets.manifest import metadata_hash, processing_hash, read_manifest, sha256_bytes, sha256_file
from nirs4all_datasets.qualify import anonymize, croissant, datasheet, metrics, registry
from nirs4all_datasets.schema import DatasetDescriptor, Tier, Variable, VariableRole, VarType

SCHEMA_VERSION = "2.0"
_OBS_KEY = "observation_id"
_SAMPLE_KEY = "sample_id"
_PCA_MAX_ROWS = 4000
_PCA_MAX_COMPONENTS = 30


# =============================================================================
# Finite-sanitization (salvaged from the prior profile.py)
# =============================================================================
def _jsonify(obj: Any) -> Any:
    """Recursively convert numpy scalars/arrays and replace non-finite floats with ``None``."""
    if isinstance(obj, bool):
        return obj
    if isinstance(obj, (float, np.floating)):
        value = float(obj)
        return value if math.isfinite(value) else None
    if isinstance(obj, (np.integer,)):
        return int(obj)
    if isinstance(obj, np.ndarray):
        return [_jsonify(v) for v in obj.tolist()]
    if isinstance(obj, dict):
        return {k: _jsonify(v) for k, v in obj.items()}
    if isinstance(obj, (list, tuple)):
        return [_jsonify(v) for v in obj]
    return obj


# =============================================================================
# Section builders
# =============================================================================
def _identity(descriptor: DatasetDescriptor) -> dict[str, Any]:
    return {
        "id": descriptor.id,
        "name": descriptor.name,
        "domain": descriptor.domain,
        "tier": descriptor.tier.value,
        "description": descriptor.description,
        "keywords": list(descriptor.keywords),
    }


def _versions(descriptor: DatasetDescriptor) -> dict[str, Any]:
    return {"content": descriptor.versions.content, "schema_protocol": descriptor.versions.schema_protocol}


@lru_cache(maxsize=8)
def _native_binary_hash(path: str, mtime_ns: int, size: int) -> str:
    """Bind qualification to the loaded artifact, including local development builds."""
    return sha256_file(path)


def _governance(descriptor: DatasetDescriptor) -> dict[str, Any]:
    gov = descriptor.governance
    return {
        "license": gov.license,
        "tier": descriptor.tier.value,
        "permitted_use": gov.permitted_use,
        "access_policy": gov.access_policy,
        "redistribution_rights": gov.redistribution_rights,
    }


def _provenance(descriptor: DatasetDescriptor) -> dict[str, Any]:
    """Surfaced origin + citation block (where the bytes live + how to cite), with its own warnings."""
    prov = descriptor.provenance
    return {
        "contributor": prov.contributor,
        "reference_method": prov.reference_method,
        "conversion_status": prov.conversion_status.value if prov.conversion_status is not None else None,
        "origin_sources": [{"kind": s.kind.value, "locator": s.locator, "access": s.access.value, "license": s.license, "title": s.title} for s in descriptor.origin_sources],
        "publications": [{"doi": p.doi, "title": p.title, "year": p.year} for p in descriptor.publications],
        "warnings": list(prov.warnings),
    }


def _source_coverage(source_samples: dict[str, set[str]], available: bool) -> dict[str, Any]:
    """Which sample units each spectral source measures, and how the sources overlap.

    Sources of one database may be partially disjoint (an instrument missed some samples); overlap is
    counted on declared sample identity only, so it is ``None`` when that identity is unavailable.
    """
    ids = list(source_samples)
    union = set().union(*source_samples.values()) if source_samples else set()
    shared = set.intersection(*source_samples.values()) if source_samples else set()
    return {
        "n_sources": len(ids),
        "per_source": {sid: len(samples) for sid, samples in source_samples.items()},
        "in_all_sources": len(shared) if available else None,
        "in_one_source_only": sum(1 for unit in union if sum(unit in s for s in source_samples.values()) == 1) if available else None,
        "pairwise_shared": [[a, b, len(source_samples[a] & source_samples[b])] for i, a in enumerate(ids) for b in ids[i + 1:]] if available else None,
    }


def _alignment(config: dict[str, Any], sample_ids: set[str], reps_counts: list[int], descriptor: DatasetDescriptor, source_profiles: list[dict[str, Any]] | None = None, source_samples: dict[str, set[str]] | None = None) -> dict[str, Any]:
    n_observations_total = int(sum(int(s.get("n_observations") or 0) for s in config.get("sources", [])))
    reps = registry.metrics_for("dataset")["reps_per_sample"](np.asarray(reps_counts, dtype="float64")) if reps_counts else None
    from nirs4all_datasets.qualify import metrics

    identity = (config.get("curation") or {}).get("identity")
    available = bool(identity.get("sample_id_available")) if identity else bool(descriptor.ids.sample_id_available)
    return {
        "level": config.get("alignment_level"),
        "sample_id_available": available,
        "identity": identity,
        "n_observation_groups": len(sample_ids),
        "repetition_semantics": "exported_rows_per_unit_per_source; technical/biological independence requires source evidence",
        "n_samples": identity.get("n_samples") if identity and available else (len(sample_ids) if available else None),
        "n_known_sample_units": identity.get("n_samples") if identity else None,
        "n_observations_total": n_observations_total,
        "reps_per_sample": reps if available else None,
        "technical_repetitions": identity.get("technical_repetitions") if identity else None,
        "identity_status": identity.get("status") if identity else ("available" if available else "unavailable"),
        "unit": identity.get("unit") if identity else None,
        "profile_scores": metrics.aggregate_profile_scores(source_profiles or []),
        "source_coverage": _source_coverage(source_samples or {}, available),
    }


def _source_axis(spectral_cols: list[str]) -> np.ndarray:
    """The numeric wavelength axis parsed from the spectral column headers, or the feature index."""
    parsed: list[float] = []
    for col in spectral_cols:
        try:
            parsed.append(float(col))
        except (TypeError, ValueError):
            return np.arange(len(spectral_cols), dtype="float64")
    return np.asarray(parsed, dtype="float64") if parsed else np.arange(len(spectral_cols), dtype="float64")


def _dimensionality(pca: dict[str, Any] | None) -> dict[str, Any]:
    """Compact PCA dimensionality summary derived from the explained-variance ratios.

    ``effective_rank`` is the entropy-based participation ratio of the variance spectrum (≈ how many
    components really matter); ``n_components_95/99`` are the components to reach that cumulative
    variance; ``cumulative_top10`` is the variance captured by the first 10 components.
    """
    nulls = {"effective_rank": None, "n_components_95": None, "n_components_99": None, "cumulative_top10": None}
    if not pca:
        return nulls
    evr = [float(v) for v in (pca.get("explained_variance_ratio") or []) if isinstance(v, (int, float)) and not isinstance(v, bool)]
    if not evr:
        return nulls
    arr = np.asarray(evr, dtype="float64")
    cum = np.cumsum(arr)
    p = arr / arr.sum()
    effective_rank = float(np.exp(-np.sum(p * np.log(p + 1e-12))))
    n95 = int(np.searchsorted(cum, 0.95) + 1) if cum[-1] >= 0.95 else None
    n99 = int(np.searchsorted(cum, 0.99) + 1) if cum[-1] >= 0.99 else None
    return {"effective_rank": round(effective_rank, 2), "n_components_95": n95, "n_components_99": n99, "cumulative_top10": float(cum[min(9, len(cum) - 1)])}


def _source_section(entry: dict[str, Any], descriptor: DatasetDescriptor, warnings: list[str], *, compute_pca: bool, compute_curve: bool = False, shared_profile: dict[str, Any] | None = None, shared: bool = False) -> tuple[dict[str, Any], pd.DataFrame, set[str]]:
    """Build one ``sources[]`` card entry from a source Parquet; return ``(section, frame, sample_ids)``.

    Reads the Parquet, computes the registered ``value_range``/``spectral_quality`` source metrics and
    (optionally) a PCA explained-variance summary, and pulls the declared :class:`Source` metadata
    (name/instrument/modality). ``sample_ids`` is the set of sample_ids backed by this source's spectra.
    """
    src_warnings: list[str] = []
    source_id = entry["source_id"]
    declared = next((s for s in descriptor.sources if s.source_id == source_id), None)
    df = pd.read_parquet(entry["path"])
    spectral_cols = [c for c in df.columns if c not in (_OBS_KEY, _SAMPLE_KEY)]
    spectra = df[spectral_cols].to_numpy(dtype="float64") if spectral_cols else np.empty((len(df), 0))
    sample_ids = set(df[_SAMPLE_KEY].astype(str)) if _SAMPLE_KEY in df.columns else set()
    sample_id_rows = df[_SAMPLE_KEY].astype(str).tolist() if _SAMPLE_KEY in df.columns else None

    source_metrics = registry.metrics_for("source")
    value_range = source_metrics["value_range"](spectra)
    n_outliers = None if shared else _x_outliers(spectra, src_warnings)
    pca = _source_pca(spectra, src_warnings) if compute_pca and not shared else None

    from nirs4all_datasets.qualify import metrics

    axis = _source_axis(spectral_cols) if spectral_cols else np.empty(0, dtype="float64")
    spectral: dict[str, Any] = {
        "value_min": value_range["value_min"],
        "value_max": value_range["value_max"],
        "mean_min": value_range["mean_min"],
        "mean_max": value_range["mean_max"],
        "n_outliers": n_outliers,
        "pca": pca,
        "quality": None if shared else metrics.spectral_quality(spectra),
        "spacing": metrics.wavelength_spacing(axis),
        "dimensionality": _dimensionality(pca),
        "profile": shared_profile if shared else source_metrics["spectral_profile"](spectra, axis, sample_ids=sample_id_rows),
        "xy": [],
    }
    noise = ((spectral.get("profile") or {}).get("noise") or {})
    if not shared and isinstance(noise.get("producer"), dict):
        from n4m import library_path

        binary = Path(library_path())
        info = binary.stat()
        noise["producer"]["library_sha256"] = _native_binary_hash(str(binary), info.st_mtime_ns, info.st_size)
    if noise.get("availability") in {"unavailable", "partial"}:
        src_warnings.append(str(noise["unavailable_reason"]))
    if compute_curve and spectral_cols:
        curve = metrics.spectral_curve(spectra, axis)
        if curve is not None:
            spectral["curve"] = curve
        score_plot = None if shared else metrics.pca_score_plot(spectra)
        if score_plot is not None:
            spectral["score_plot"] = score_plot
    signal_type, signal_conf = _detect_signal_type(spectral_cols, spectra, src_warnings)
    warnings.extend(f"source {source_id}: {w}" for w in src_warnings)
    section = {
        "source_id": source_id,
        "name": declared.name if declared else None,
        "instrument_name": declared.instrument_name if declared else None,
        "modality": declared.modality.value if declared else None,
        "signal_type": signal_type,
        "signal_type_confidence": signal_conf,
        "axis_unit": entry.get("axis_unit"),
        "axis_min": entry.get("axis_min"),
        "axis_max": entry.get("axis_max"),
        "n_observations": int(entry.get("n_observations") or len(df)),
        "n_variables": int(entry.get("n_variables") or len(spectral_cols)),
        "spectral": spectral,
        "assets": [],
        "warnings": src_warnings,
    }
    return section, df, sample_ids


def _attach_xy_metrics(source_sections: list[dict[str, Any]], source_frames: list[pd.DataFrame], variable_sections: list[dict[str, Any]], variables_df: pd.DataFrame | None) -> None:
    """Attach lightweight X-Y metrics to each source: per-target spectral correlation curves."""
    if variables_df is None or _SAMPLE_KEY not in variables_df.columns:
        return
    from nirs4all_datasets.qualify import metrics

    numeric_targets = [v for v in variable_sections if v.get("role") == VariableRole.TARGET.value and v.get("type") == VarType.NUMERIC.value and v.get("name") in variables_df.columns]
    if not numeric_targets:
        return
    join_key = _OBS_KEY if _OBS_KEY in variables_df else _SAMPLE_KEY
    y_frame = variables_df[[join_key, *[str(v["name"]) for v in numeric_targets]]].copy()
    y_frame[join_key] = y_frame[join_key].astype(str)
    if not y_frame[join_key].is_unique:
        raise ValueError("Variable join keys must be unique for X/Y diagnostics")
    y_frame = y_frame.set_index(join_key)
    for section, df in zip(source_sections, source_frames, strict=False):
        if _SAMPLE_KEY not in df.columns:
            continue
        spectral_cols = [c for c in df.columns if c not in (_OBS_KEY, _SAMPLE_KEY)]
        if not spectral_cols:
            continue
        grouped = df[[join_key, *spectral_cols]].copy()
        grouped[join_key] = grouped[join_key].astype(str)
        x_by_sample = grouped.groupby(join_key, sort=True)[spectral_cols].mean()
        common = x_by_sample.index.intersection(y_frame.index)
        if len(common) < 3:
            continue
        axis = _source_axis(spectral_cols)
        xy: list[dict[str, Any]] = []
        x_arr = x_by_sample.loc[common].to_numpy(dtype="float64")
        for target in numeric_targets:
            name = str(target["name"])
            y = pd.to_numeric(y_frame.loc[common, name], errors="coerce").to_numpy(dtype="float64")
            corr = metrics.spectral_target_correlation(x_arr, y, axis)
            if corr is not None:
                xy.append({"target": name, **corr})
        if xy:
            section.setdefault("spectral", {})["xy"] = xy


def _x_outliers(spectra: np.ndarray, warnings: list[str]) -> int | None:
    """Count multivariate outliers via Methods' ``XOutlierFilter`` (NaN-imputed); None if unavailable."""
    if spectra.ndim != 2 or spectra.shape[0] < 3 or spectra.shape[1] < 2:
        return None
    from nirs4all_datasets.qualify import metrics

    filled, _ = metrics.impute_columns(spectra)
    try:
        from n4m.roles import XOutlierFilter

        keep = XOutlierFilter(method="robust_mahalanobis", seed=0, preset="sklearn_1_9").fit(filled).get_mask(filled)
    except Exception as exc:  # noqa: BLE001 - outlier detection is best-effort
        warnings.append(f"x-outlier detection failed: {type(exc).__name__}")
        return None
    return int((~keep).sum())


def _source_pca(spectra: np.ndarray, warnings: list[str]) -> dict[str, Any] | None:
    """PCA explained-variance summary of a source's (NaN-imputed, subsampled) spectra; None if unavailable."""
    if spectra.ndim != 2 or spectra.shape[0] < 2 or spectra.shape[1] < 2:
        return None
    from nirs4all_datasets.qualify import metrics

    filled, _ = metrics.impute_columns(spectra)
    n = filled.shape[0]
    idx = np.sort(np.random.RandomState(0).choice(n, _PCA_MAX_ROWS, replace=False)) if n > _PCA_MAX_ROWS else np.arange(n)
    sub = filled[idx]
    k = int(min(_PCA_MAX_COMPONENTS, sub.shape[0] - 1, sub.shape[1]))
    if k < 1:
        return None
    try:
        from n4m.roles import FlexiblePCA

        scores = np.asarray(FlexiblePCA(n_components=k).fit_transform(np.asarray(sub, dtype="float64")))
    except Exception as exc:  # noqa: BLE001 - PCA is best-effort
        warnings.append(f"PCA failed: {type(exc).__name__}")
        return None
    total = float(sub.var(axis=0).sum())
    evr = [float(v) / total if total > 0 else math.nan for v in scores.var(axis=0)]
    return {"n_components": scores.shape[1], "explained_variance_ratio": evr}


def _detect_signal_type(spectral_cols: list[str], spectra: np.ndarray, warnings: list[str]) -> tuple[str | None, float]:
    """Detect the spectral signal type (absorbance / reflectance / transmittance / …) from the data,
    via nirs4all. The descriptors all carry ``auto`` (undeclared), so this is the only honest source.
    Returns ``(type|None, confidence)``; ``None`` when undeterminable or nirs4all is absent."""
    if spectra.ndim != 2 or spectra.shape[0] < 1 or spectra.shape[1] < 3:
        return None, 0.0
    try:
        import nirs4all

        dataset = nirs4all.dataset(pd.DataFrame(spectra, columns=spectral_cols))
        st, conf, _ = dataset.detect_signal_type(force_redetect=True)
        return st.value, conf
    except Exception as exc:  # noqa: BLE001 - detection is best-effort
        warnings.append(f"signal-type detection failed: {type(exc).__name__}")
        return None, 0.0


def _variable_type(var: Variable) -> bool:
    """Whether a declared variable is treated as numeric (``False`` => categorical dataviz/stats)."""
    return var.type is VarType.NUMERIC


def _variable_section(var: Variable, values: pd.Series, warnings: list[str], *, compute_histogram: bool = False) -> dict[str, Any]:
    """Build one ``variables[]`` card entry. Numeric or categorical stats per the declared type, but a
    variable *declared* numeric whose values do not parse as numbers is profiled as CATEGORICAL instead
    (the card's ``type`` records the effective type) — the descriptor's guess never yields empty stats.

    When ``compute_histogram`` and the effective type is numeric, a ``histogram`` block (``edges``/``counts``)
    is attached for the site's interactive distribution chart (categorical vars use ``stats.top_classes``)."""
    from nirs4all_datasets.qualify import metrics

    values = values.mask(values.astype("string").str.strip().eq(""))
    variable_metrics = registry.metrics_for("variable")
    effective_type = var.type
    histogram: dict[str, Any] | None = None
    shape: dict[str, Any] | None = None
    balance: dict[str, Any] | None = None
    if var.type is VarType.NUMERIC:
        numeric = pd.to_numeric(values, errors="coerce")
        if values.notna().any() and numeric.notna().sum() == 0:
            effective_type = VarType.CATEGORICAL
            stats = variable_metrics["categorical_stats"](values)
            balance = _class_balance(values)
        else:
            arr = numeric.to_numpy(dtype="float64")
            stats = variable_metrics["numeric_stats"](arr)
            shape = _distribution_shape(arr, stats)
            if compute_histogram:
                histogram = metrics.histogram_bins(arr)
    else:
        stats = variable_metrics["categorical_stats"](values)
        balance = _class_balance(values)
    section: dict[str, Any] = {
        "name": var.name,
        "role": var.role.value,
        "type": effective_type.value,
        "unit": var.unit,
        "stats": stats,
        "assets": [],
    }
    if var.role is VariableRole.TARGET and effective_type is VarType.NUMERIC:
        # Task inference is per target; the descriptor's numeric storage type remains intact.
        finite = numeric.to_numpy(dtype="float64")
        finite = finite[np.isfinite(finite)]
        if finite.size >= 3 and set(finite.tolist()) == {0.0, 1.0}:
            try:
                from nirs4all_io import detect_task_type

                if detect_task_type(finite)[0] == "binary":
                    section["task_type"] = "classification"
                    finite_values = numeric.where(np.isfinite(numeric))
                    section["class_stats"] = variable_metrics["categorical_stats"](finite_values)
                    section["balance"] = _class_balance(finite_values)
            except ImportError:
                section["task_type"] = "unavailable"
                warning = "numeric target task inference unavailable (install nirs4all-io)"
                if warning not in warnings:
                    warnings.append(warning)
    if histogram is not None:
        section["histogram"] = histogram
    if shape is not None:
        section["shape"] = shape
    if balance is not None:
        section["balance"] = balance
    return section


def _distribution_shape(arr: np.ndarray, stats: dict[str, Any]) -> dict[str, Any]:
    """Skewness / kurtosis / normality + coefficient of variation for a numeric variable."""
    from nirs4all_datasets.qualify import metrics

    sh = metrics.distribution_shape(arr)
    mean, std = stats.get("mean"), stats.get("std")
    cv = float(std / abs(mean)) if (isinstance(mean, (int, float)) and isinstance(std, (int, float)) and mean) else None
    return {"skewness": sh.get("skewness"), "kurtosis": sh.get("kurtosis"), "normality_p": sh.get("normality_p"), "is_normal": sh.get("is_normal"), "cv": cv}


def _class_balance(values: pd.Series) -> dict[str, Any] | None:
    """Class-balance metrics (entropy / imbalance / gini) from a categorical column's full counts."""
    from nirs4all_datasets.qualify import metrics

    counts = pd.Series(values).dropna().astype(str).value_counts().to_numpy()
    if counts.size == 0:
        return None
    return metrics.class_balance(counts)


def _splits_sections(config: dict[str, Any], warnings: list[str]) -> list[dict[str, Any]]:
    """Per-split partition counts from each ``splits/<name>.parquet`` (``applied`` is always False)."""
    sections: list[dict[str, Any]] = []
    for split in config.get("splits", []):
        name = split.get("name")
        try:
            df = pd.read_parquet(split["path"])
            counts = df["partition"].astype(str).value_counts()
            partitions = {str(k): int(v) for k, v in counts.items()}
        except Exception as exc:  # noqa: BLE001 - a malformed split must not fail the card
            warnings.append(f"split {name!r}: could not read partitions ({type(exc).__name__})")
            partitions = {}
        sections.append({"name": name, "applied": False, "partitions": partitions})
    return sections


def _content_hash(canonical_hashes: dict[str, str]) -> str:
    """Stable content hash: sha256 over the canonical basename->sha256 map sorted by basename."""
    payload = json.dumps(dict(sorted(canonical_hashes.items())), sort_keys=True, separators=(",", ":"))
    return sha256_bytes(payload.encode("utf-8"))


def _integrity(dataset_dir: Path, descriptor: DatasetDescriptor, warnings: list[str]) -> dict[str, Any]:
    """Integrity block: content hash (from the manifest's canonical hashes) + processing/metadata hashes."""
    manifest_path = dataset_dir / "manifest.json"
    canonical_hashes: dict[str, str] = {}
    if manifest_path.exists():
        try:
            canonical_hashes = dict(read_manifest(manifest_path).canonical_hashes)
        except Exception as exc:  # noqa: BLE001 - unreadable manifest -> content hash unavailable
            warnings.append(f"manifest unreadable; content_hash unavailable ({type(exc).__name__})")
    else:
        warnings.append("manifest.json absent; content_hash unavailable")
    return {
        "content_hash": _content_hash(canonical_hashes) if canonical_hashes else None,
        "processing_hash": processing_hash(descriptor),
        "metadata_hash": metadata_hash(descriptor),
        "manifest": "manifest.json",
    }


# =============================================================================
# Freshness predicate (consumed by catalog/cli) — name + semantics preserved
# =============================================================================
def card_metadata_fresh(card_path_or_dir: str | Path, descriptor: DatasetDescriptor) -> bool:
    """Whether an existing card displays up-to-date metadata for ``descriptor``.

    The card stores ``integrity.metadata_hash``; a metadata-only descriptor edit leaves the canonical
    bytes untouched yet must refresh the card. Accepts either the ``card.json`` path or the dataset
    directory (``<dir>/card.json``). A missing/unreadable card, or one lacking the field, is **not**
    fresh (so it gets rebuilt and picks up the current sections).
    """
    path = Path(card_path_or_dir)
    if path.is_dir():
        path = path / "card.json"
    if not path.exists():
        return False
    try:
        card = json.loads(path.read_text(encoding="utf-8"))
    except Exception:  # noqa: BLE001 - unreadable card -> rebuild
        return False
    return (card.get("integrity") or {}).get("metadata_hash") == metadata_hash(descriptor)


# =============================================================================
# Card assembly
# =============================================================================
def build_card(
    dataset_dir: str | Path,
    descriptor: DatasetDescriptor,
    *,
    compute_assets: bool = True,
    compute_pca: bool = True,
    assessment_mode: str = "legacy",
    diagnostic_domain: str | None = None,
    assessment_selector: dict[str, str] | None = None,
    assessment_view: str = "native",
) -> dict[str, Any]:
    """Build the identity card for a dataset directory from its canonical Parquet.

    Reads ``canonical/dataset.json`` (via :func:`resolve_config`) and each source/variables/splits
    Parquet; computes the alignment, per-source spectral, per-variable, split and integrity sections;
    optionally renders the plot assets (:mod:`plots`). Returns a finite-sanitized dict matching the
    schema-2.0 card contract (it does not write — :func:`write_card` / :func:`qualify` do).

    Args:
        dataset_dir: The dataset directory containing ``canonical/``.
        descriptor: The dataset descriptor (identity, variables, governance, provenance).
        compute_assets: Render the per-source/per-variable PNGs (off => no plot files, no asset paths).
        compute_pca: Compute the per-source PCA explained-variance summary (off => ``pca: null``).
        assessment_mode: Legacy Python calculations or explicit shared intrinsic reports.
        diagnostic_domain: Optional VERA25 exploration context; specificity stays unvalidated.
        assessment_selector: Explicit producer/engine/protocol/population/context selection.
            Ambiguous source contexts are rejected rather than choosing the newest report.
        assessment_view: Metric view ID to project; other views remain in the sidecar.
    """
    dataset_dir = Path(dataset_dir)
    config = resolve_config(dataset_dir)
    if assessment_mode not in {"legacy", "shared"}:
        raise ValueError("assessment_mode must be legacy or shared")
    from nirs4all_datasets.qualify.assessments import card_assessments, intrinsic_profile, read_assessments

    reports = read_assessments(dataset_dir, descriptor.id) if assessment_mode == "shared" else []
    selector = assessment_selector or {}
    allowed_selectors = {"producer", "engine_version", "protocol_version", "population_id", "context_id"}
    if set(selector) - allowed_selectors:
        raise ValueError("unsupported assessment_selector field")
    intrinsic = [r for r in reports if r["scope"] == "intrinsic" and all(r.get(key) == value for key, value in selector.items())]
    if selector and not intrinsic:
        raise ValueError("assessment_selector matches no intrinsic assessment context")
    by_source: dict[str, dict[str, Any]] = {}
    for report in intrinsic:
        if report["metrics"] and not any(metric["view_id"] == assessment_view for metric in report["metrics"]):
            raise ValueError("assessment_view matches no metric in the selected context")
        if report["source_id"] in by_source:
            raise ValueError("select exactly one intrinsic assessment context per source")
        by_source[report["source_id"]] = intrinsic_profile(report, view_id=assessment_view)
    warnings: list[str] = []
    manifest_path = dataset_dir / "manifest.json"
    if manifest_path.exists():
        try:
            warnings.extend(f"conversion: {warning}" for warning in read_manifest(manifest_path).conversion_warnings)
        except Exception:  # noqa: BLE001 - integrity section records an unreadable manifest
            warnings.append("conversion warnings unavailable: manifest unreadable")

    # --- sources (per spectral block) ---
    source_sections: list[dict[str, Any]] = []
    source_frames: list[pd.DataFrame] = []
    source_profiles: list[dict[str, Any]] = []
    all_sample_ids: set[str] = set()
    source_samples: dict[str, set[str]] = {}
    reps_counts: list[int] = []
    for entry in config.get("sources", []):
        section, df, src_samples = _source_section(entry, descriptor, warnings, compute_pca=compute_pca, compute_curve=compute_assets, shared_profile=by_source.get(entry["source_id"]), shared=assessment_mode == "shared")
        source_sections.append(section)
        source_frames.append(df)
        profile = (section.get("spectral") or {}).get("profile")
        if isinstance(profile, dict):
            if diagnostic_domain is not None:
                profile["diagnostics"] = metrics.diagnostic_hypotheses(profile, top_k=8, domain_context=diagnostic_domain)
            source_profiles.append(profile)
        all_sample_ids |= src_samples
        source_samples[entry["source_id"]] = src_samples
        if _SAMPLE_KEY in df.columns:
            reps_counts.extend(int(c) for c in df[_SAMPLE_KEY].astype(str).value_counts().to_numpy())

    # --- variables (Y + metadata; only those actually present in the canonical variables.parquet) ---
    variable_sections: list[dict[str, Any]] = []
    variables_block = config.get("variables")
    variables_df: pd.DataFrame | None = None
    if variables_block is not None and variables_block.get("path"):
        variables_df = pd.read_parquet(variables_block["path"])
    present_cols = set(variables_df.columns) if variables_df is not None else set()
    for var in descriptor.variables:
        if var.name not in present_cols:
            warnings.append(f"variable {var.name!r} declared but absent from canonical variables.parquet; skipped")
            continue
        variable_sections.append(_variable_section(var, variables_df[var.name], warnings, compute_histogram=compute_assets))  # type: ignore[index]

    curation_path = dataset_dir / "canonical" / "curation.json"
    if curation_path.exists():
        curation = json.loads(curation_path.read_text(encoding="utf-8"))
        by_name = {item["name"]: item for item in curation.get("variables", [])}
        for section in variable_sections:
            if section["name"] in by_name:
                section["normalization"] = {k: v for k, v in by_name[section["name"]].items() if k != "rows"}
                section["denominator"] = "canonical_observations" if variables_block and variables_block.get("join_key") == _OBS_KEY else "canonical_sample_units"
    if assessment_mode == "legacy":
        _attach_xy_metrics(source_sections, source_frames, variable_sections, variables_df)
    else:
        warnings.append("shared assessment mode: unavailable metrics are not recomputed by legacy kernels")

    # Visuals are inline SVG on the site, rendered from the card's own data (per-source spectral
    # quantile curves + per-variable histogram bins) — no matplotlib PNG assets. The ``assets`` block
    # is retained (empty) for schema stability.
    assets: dict[str, Any] = {"sources": {}, "variables": []}

    card: dict[str, Any] = {
        "schema_version": SCHEMA_VERSION,
        "protocol_version": registry.PROTOCOL_VERSION,
        "qualification_provenance": {
            "assessment_mode": assessment_mode,
            "legacy_calculation_protocol": registry.PROTOCOL_VERSION if assessment_mode == "legacy" else None,
            "diagnostic_domain": diagnostic_domain,
            "interpretation": "uncalibrated_heuristic_signature",
        },
        "generated_at": datetime.now(UTC).isoformat(),
        "identity": _identity(descriptor),
        "versions": _versions(descriptor),
        "alignment": _alignment(config, all_sample_ids, reps_counts, descriptor, source_profiles, source_samples),
        "sources": source_sections,
        "variables": variable_sections,
        "variable_join_key": variables_block.get("join_key", _SAMPLE_KEY) if variables_block else _SAMPLE_KEY,
        "curation": card_curation(json.loads(Path(config["curation"]["mapping"]).read_text(encoding="utf-8"))) if config.get("curation") else None,
        "splits": _splits_sections(config, warnings),
        "provenance": _provenance(descriptor),
        "integrity": _integrity(dataset_dir, descriptor, warnings),
        "governance": _governance(descriptor),
        "assets": assets,
        "warnings": warnings,
    }
    if assessment_mode == "shared":
        if descriptor.tier == Tier.PUBLIC and selector.get("context_id", "").startswith("intrinsic/io-train/v1/"):
            from nirs4all_datasets.qualify.native import score_plot

            by_id = {section["source_id"]: section for section in source_sections}
            for assessment in intrinsic:
                plot = score_plot(assessment)
                if plot is not None:
                    by_id[assessment["source_id"]]["spectral"]["score_plot"] = plot
        card["assessments"] = card_assessments(intrinsic, view_id=assessment_view)
        card["assessment_selection"] = {"selector": selector, "view_id": assessment_view}
        card["assessment_mode"] = "shared"
    sanitized: dict[str, Any] = _jsonify(card)
    return sanitized


def write_card(card: dict[str, Any], path: str | Path) -> None:
    """Atomically write a card as pretty, finite JSON (temp file + ``os.replace``; ``allow_nan=False``)."""
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_name(path.name + ".tmp")
    tmp.write_text(json.dumps(card, indent=2, sort_keys=True, allow_nan=False), encoding="utf-8")
    os.replace(tmp, path)


def qualify(dataset_dir: str | Path, descriptor: DatasetDescriptor, *, compute_assets: bool = True, compute_pca: bool = True, native: bool = False, synthetic: bool = False) -> dict[str, Any]:
    """Build, render assets for, and write ``<dataset_dir>/card.json``; return the card.

    The single qualify-stage entry point: it (re)derives the card from the canonical bytes (so a
    protocol refresh needs no rebuild), renders the per-source/per-variable plot assets into
    ``<dataset_dir>/assets/`` (when ``compute_assets``), and writes the full artifact set —
    ``card.json`` (machine-readable), ``card.md`` (Datasheets-for-Datasets), and ``croissant.json``
    (MLCommons Croissant JSON-LD).

    For the ``anonymized`` tier the written artifacts are the *public-safe* views (masked variable names,
    z-scored stats, no identifying free text): the tracked ``card.json``/``card.md``/``croissant.json`` are
    derived from :func:`anonymize.public_card` + :func:`anonymize.public_descriptor`, so an anonymized
    dataset cannot leak through any tracked or served artifact. Returns the written (public) card.
    """
    dataset_dir = Path(dataset_dir)
    if native:
        from nirs4all_datasets.qualify.native import assess_sources, retain_historical_display

        selector = assess_sources(dataset_dir, descriptor, synthetic=synthetic)
        full_card = build_card(dataset_dir, descriptor, compute_assets=False, compute_pca=False, assessment_mode="shared", assessment_selector=selector)
        if compute_assets and descriptor.tier != Tier.ANONYMIZED:
            retain_historical_display(dataset_dir, full_card)
    else:
        if synthetic:
            raise ValueError("synthetic origin labeling requires native assessment")
        full_card = build_card(dataset_dir, descriptor, compute_assets=compute_assets, compute_pca=compute_pca)
    card = anonymize.public_card(full_card, descriptor.tier, descriptor=descriptor)
    pub_descriptor = anonymize.public_descriptor(descriptor)
    write_card(card, dataset_dir / "card.json")

    manifest_path = dataset_dir / "manifest.json"
    hashes = read_manifest(manifest_path).canonical_hashes if manifest_path.exists() else {}
    (dataset_dir / "card.md").write_text(datasheet.render_datasheet(card, pub_descriptor), encoding="utf-8")
    croissant_doc = croissant.render_croissant(card, pub_descriptor, hashes=hashes, file_ids={}, instance=pub_descriptor.dataverse.instance)
    (dataset_dir / "croissant.json").write_text(json.dumps(croissant_doc, indent=2, sort_keys=True), encoding="utf-8")
    return card
