# SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
"""Catalog host for native IO → Preflight reports and the shared card contract."""

from __future__ import annotations

import json
import math
import os
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory
from typing import Any

from nirs4all_datasets.canonical import resolve_config
from nirs4all_datasets.dataset import NirsDataset
from nirs4all_datasets.qualify.assessments import canonical_content_hash, read_assessments, write_assessments
from nirs4all_datasets.schema import DatasetDescriptor


def _execute(*args: str | Path) -> dict[str, Any]:
    process = subprocess.run(args, capture_output=True, check=False)
    if process.returncode:
        raise RuntimeError(f"{args[0]} {args[1]} exited with {process.returncode}: {process.stderr.decode(errors='replace')}")
    result: dict[str, Any] = json.loads(process.stdout)
    return result


def assess_sources(dataset_dir: Path, descriptor: DatasetDescriptor, *, synthetic: bool = False) -> dict[str, str]:
    """Qualify canonical sources independently and return their shared card selector.

    Only IO's development rows reach Preflight. Native split labels are required
    when a split exists. Custom masks require an explicit view-aware producer.
    """
    dataset = NirsDataset(dataset_dir, descriptor)
    config = resolve_config(dataset_dir)
    if config["id"] != descriptor.id or not config["sources"]:
        raise ValueError("expected canonical sources for the selected dataset")
    if (dataset_dir / "canonical/assessment_views").exists():
        raise ValueError("explicit assessment views require a view-aware producer")
    splits = config.get("splits", [])
    if splits and [s["name"] for s in splits] != ["original"]:
        raise ValueError("select a single original partition before intrinsic assessment")
    producer = os.environ.get("NIRS4ALL_PREFLIGHT_CLI", "n4pf")
    owner = os.environ.get("NIRS4ALL_DATASETS_CLI", "n4ds")
    digest = canonical_content_hash(dataset_dir)
    context_id = "intrinsic/io-train/v1/" + ("synthetic" if synthetic else "user-provided")
    selector = {"producer": "nirs4all-preflight", "context_id": context_id}
    existing = read_assessments(dataset_dir, descriptor.id)
    reports = [r for r in existing if not all(r[k] == v for k, v in selector.items())]
    with TemporaryDirectory(prefix="n4ds-qualify-") as work:
        spec_path = Path(work) / "io.json"
        report_path = Path(work) / "report.json"
        context_path = Path(work) / "context.json"
        for source in dataset.sources():
            spec = dataset._io_spec(source, "original", bool(splits), include_variables=False)
            spec_path.write_text(json.dumps(spec, allow_nan=False), encoding="utf-8")
            envelope = _execute(owner, "qualify", "--spec", spec_path, "--preflight", producer, *(["--synthetic"] if synthetic else []))
            if envelope["schema"] != "nirs4all.datasets.intrinsic-card.v1" or envelope["dataset_id"] != descriptor.id or envelope["population"] != "train":
                raise ValueError("unexpected native assessment identity")
            report = envelope["report"]
            if report["schema_version"] != 1 or not report["validation"]["valid"] or report["data_origin"] != ("synthetic" if synthetic else "user_provided"):
                raise ValueError("unsupported or invalid Preflight report")
            context = {**selector, "scope": "intrinsic", "dataset_id": descriptor.id, "source_id": source, "content_hash": digest, "population_id": "development_real", "semantics": {}}
            context_path.write_text(json.dumps(context), encoding="utf-8")
            report_path.write_text(json.dumps(report, allow_nan=False), encoding="utf-8")
            assessment = _execute(producer, "extract-assessment", report_path, context_path)
            if assessment["source_id"] != source or not assessment["metrics"] or any(assessment[k] != v for k, v in selector.items()):
                raise ValueError(f"{source}: no matching intrinsic assessment")
            reports.append(assessment)
    write_assessments(dataset_dir, descriptor.id, reports)
    return selector


def score_plot(assessment: dict[str, Any]) -> dict[str, Any] | None:
    """Map Preflight's centered development score rows to anonymous display points."""
    if assessment["producer"] != "nirs4all-preflight" or assessment["scope"] != "intrinsic":
        return None
    report = assessment.get("report") or {}
    rows = [metric for metric in report.get("metrics", [])
            if metric.get("metric_id") == "structure.pca_scores" and metric.get("protocol_version") == "0.1.0"
            and metric.get("source_id") == assessment["source_id"] and metric.get("target_id") is None
            and metric.get("population_id") == assessment["population_id"] == "development_real"
            and metric.get("view_id") == "canonical:centered" and metric.get("status") == "computed"]
    if len(rows) != 1:
        return None
    metric = rows[0]
    scores = metric["value"]["scores"]
    n = len(scores)
    if n < 3 or n != metric["denominators"]["n_aggregated_samples"] or any(len(row) < 2 for row in scores):
        return None
    if any(type(v) not in (int, float) or not math.isfinite(v) for row in scores for v in row[:2]):
        return None
    # Decimate only the rendered plot. The producer's fit and sidecar include all eligible units.
    shown = min(n, 800)
    points = [scores[i * (n - 1) // (shown - 1)] for i in range(shown)]
    return {"producer": assessment["producer"], "engine_version": assessment["engine_version"],
            "metric_id": metric["metric_id"], "protocol_version": metric["protocol_version"], "view_id": metric["view_id"],
            "population_id": metric["population_id"], "n_aggregated_samples": n, "selection": "evenly-spaced-in-report-order",
            "points": [{"x": row[0], "y": row[1]} for row in points]}
