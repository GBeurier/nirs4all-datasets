"""Select reviewed catalog statistics for Pages. Run locally after validating the private review."""

from __future__ import annotations

import hashlib
import json
import re
from pathlib import Path
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[1]
META = ROOT / "catalog" / "display"
ROW = ("matrixRows", "cubeCount", "bandCounts", "productIDs", "reportedDevices", "referenceVariables", "originLicense", "originReview")
REVIEW = ("version", "documents", "candidate_only", "conflicts", "combined")
SOURCE = ("name", "instrument_name", "previewUnit", "n_observations", "n_variables", "axis_unit", "axis_min", "axis_max")
SPECTRAL = ("curve", "score_plot", "xy")
IMAGE = ("shape", "window", "axis", "indices", "rgb", "planes", "composite", "layout", "unit")
OPEN_LICENSE = "CC-BY-4.0"


def select(obj, keys):
    return {k: obj[k] for k in keys if k in obj}


def encode(obj):
    return json.dumps(obj, ensure_ascii=False, allow_nan=False, separators=(",", ":"))


def digest(obj):
    canonical = json.dumps(obj, ensure_ascii=False, allow_nan=False, separators=(",", ":"), sort_keys=True)
    return hashlib.sha256(canonical.encode()).hexdigest()


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def restricted_preview(tier, action, review, status):
    """Keep redaction independent of provider forms and access requests."""
    return tier == "private" or action == "Token" or review == "restricted" or (tier == "public_origin" and status == "documented_only")


def public_statistics(spectral, tier, restricted):
    """Keep summary statistics and apply the source policy to existing PCA scores."""
    result = dict(spectral)
    scores = result.get("score_plot")
    if scores and (tier in ("public_origin", "private") or restricted):
        aggregate = select(scores, ("explained_variance_ratio",))
        if not restricted and scores.get("grid") == 32 and isinstance(scores.get("projected"), int):
            cells = [
                select(cell, ("x", "y", "count"))
                for cell in scores.get("points", [])
                if type(cell.get("count")) is int and cell["count"] > 1
            ]
            if cells:
                aggregate.update(grid=scores["grid"], projected=scores["projected"], points=cells)
        result["score_plot"] = aggregate
    if restricted:
        # The profile's numeric sections are aggregate metrics. Diagnostics can carry evidence references.
        profile = result.get("profile")
        if profile:
            result["profile"] = {key: value for key, value in profile.items() if key != "diagnostics"}
        if result.get("curve"):
            result["curve"] = select(result["curve"], ("axis", "mean", "median", "q05", "q25", "q75", "q95", "relative", "nativeAxis"))
    return result


def project_card(card, tier, restricted):
    """Remove restricted observation metadata before any public metrics are counted."""
    for source in card.get("sources", []):
        if source.get("spectral"):
            source["spectral"] = public_statistics(source["spectral"], tier, restricted)
    if not restricted:
        return
    for key in ("curation", "variable_join_key", "assets", "warnings"):
        card.pop(key, None)
    if card.get("alignment"):
        alignment = card["alignment"]
        for key in ("identity", "repetition_semantics", "source_coverage"):
            alignment.pop(key, None)
    for source in card.get("sources", []):
        source.pop("assets", None)
        source.pop("warnings", None)
    for variable in card.get("variables", []):
        for key in ("assets", "classes", "class_stats", "normalization", "warnings"):
            variable.pop(key, None)
        if variable.get("stats"):
            variable["stats"].pop("top_classes", None)


def project_descriptor(descriptor, restricted):
    """Keep declared sources and variable definitions without restricted class values and IDs."""
    if restricted and descriptor:
        descriptor.pop("ids", None)
        for variable in descriptor.get("variables", []):
            variable.pop("classes", None)


def image_credit(tier, restricted, origin_license, study, descriptor):
    """Require independent CC BY evidence and an attributable study."""
    declared = study.get("source_license") or ((descriptor or {}).get("governance") or {}).get("license")
    if tier in ("public_origin", "private") or restricted or origin_license != OPEN_LICENSE or declared != OPEN_LICENSE:
        return None
    title, url = study.get("title"), study.get("url")
    if title and url and (parsed := urlsplit(url)).scheme in ("https", "http") and parsed.hostname:
        return {"title": title, "url": url}
    return None


def image_names(slug, images):
    """Validate all image references and enumerate the delivery file names."""
    for i, image in enumerate(images.values()):
        for j, path in enumerate([image["composite"], *image["planes"]]):
            name = f"{slug}-scene-{i}-{j}.png"
            if path != f"data/{name}" or not re.fullmatch(r"[a-zA-Z0-9_-]+", slug):
                raise ValueError(f"{slug} has an unexpected preview path")
            yield name


def preview_bytes(path):
    """Read an 8-bit panel within the existing spatial preview bounds."""
    content = path.read_bytes()
    if (
        len(content) < 33
        or content[:16] != b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR"
        or not all(0 < int.from_bytes(content[i : i + 4], "big") <= 200 for i in (16, 20))
        or content[24] != 8
        or content[25] not in (4, 6)
    ):
        raise ValueError(f"Expected a reduced display PNG at {path.name}")
    return content


def select_images(private, slug, detail, assets):
    """Publish only the named, reduced PNGs produced by the geometry-checked review."""
    names = {source["source_id"]: f"Block {i}" for i, source in enumerate(detail["visualSources"] or [], 1)}
    images = {names[key] if names else key: select(image, IMAGE) for key, image in detail["images"].items()}
    files = {}
    for name in image_names(slug, images):
        content = preview_bytes(private / name)
        files[name] = hashlib.sha256(content).hexdigest()
        assets[name] = content
    return {"images": images, "image_files": files}


def copy_images(slug, display, out):
    """Copy only the preview files whose content matches the versioned allow-list."""
    images = display["images"]
    files = display["image_files"]
    names = list(image_names(slug, images))
    if set(names) != files.keys():
        raise ValueError(f"{slug} has an inconsistent preview manifest")
    for name in names:
        content = preview_bytes(META / "images" / name)
        if hashlib.sha256(content).hexdigest() != files[name]:
            raise ValueError(f"{slug} has an unexpected SHA-256 for {name}")
        (out / name).write_bytes(content)
    return images


def refresh():
    private = ROOT / "prototype/out/data"
    audit = read(private / "audit.json")
    studies = {study["id"]: study for study in read(ROOT / "catalog/studies.json")["studies"]}
    records = {}
    displays = {}
    assets = {}
    for row in read(private / "catalog.json"):
        slug = row["id"]
        detail = read(private / f"{slug}.json")
        tier = row["tier"]
        restricted = restricted_preview(tier, row["access"], row["originReview"], row["retrievalStatus"])
        if tier == "anonymized":
            raise ValueError(slug)
        records[slug] = {
            **select(row, ROW),
            "review": select(detail["review"], REVIEW),
            "coverage": {k: v for k, v in detail["coverage"].items() if v != "not_extracted"},
        }
        study = studies.get(row.get("sid"), {})
        display = {}
        if detail["modes"]:
            display["modes"] = select(detail["modes"], ("count", "structures", "columns"))
        elif detail["visualSources"]:
            display["blocks"] = [
                {
                    **select(s, SOURCE),
                    "source_id": f"Block {i}",
                    "spectral": public_statistics(select(s["spectral"], SPECTRAL), tier, restricted),
                }
                for i, s in enumerate(detail["visualSources"], 1)
            ]
        elif detail["supplement"]:
            original = read(ROOT / "datasets" / slug / "card.json")
            card = detail["card"]
            if tier not in ("public_origin", "private", "public"):
                raise ValueError(slug)
            display["card"] = digest(original)
            project_card(original, tier, restricted)
            project_card(card, tier, restricted)
            before = {s["source_id"]: s["spectral"] for s in original["sources"]}
            sources = {}
            for s in card["sources"]:
                key = s["source_id"]
                patch = {k: v for k, v in select(s["spectral"], SPECTRAL).items() if v != before[key].get(k)}
                if patch:
                    sources[key] = patch
            existing = {v["name"] for v in original["variables"] if v.get("histogram")}
            targets = {v["name"]: v["histogram"] for v in card["variables"] if v.get("histogram") and v["role"] == "target" and v["name"] not in existing}
            display.update(sources=sources, targets=targets)
        if detail["images"] and image_credit(tier, restricted, row["originLicense"], study, detail["descriptor"]):
            display.update(select_images(private, slug, detail, assets))
            if detail["card"] and "card" not in display:
                display["card"] = digest(read(ROOT / "datasets" / slug / "card.json"))
        if any(key in display for key in ("blocks", "modes", "images")):
            if not study or detail["study"] != study:
                raise ValueError(f"Refresh the reviewed display for the new edition of {slug}")
            display["study"] = digest(study)
        if display:
            displays[slug] = display
    META.mkdir(exist_ok=True)
    metadata = {"date": audit["date"], "fields": audit["fields"], "registry": audit["totals"]["registry"], "records": records}
    for name, items in (("coverage", metadata), ("summaries", displays)):
        (META / f"{name}.json").write_text(encode(items) + "\n", encoding="utf-8")
    if assets:
        (META / "images").mkdir(exist_ok=True)
        for name, content in assets.items():
            (META / "images" / name).write_bytes(content)


def apply_display(slug, card, display, study, *, original_card=None):
    """Bind the selected display to the current source edition."""
    if any(key in display for key in ("blocks", "modes", "images")) and (not study or digest(study) != display.get("study")):
        raise ValueError(f"Review the display summaries for the new study edition of {slug}")
    if "blocks" in display:
        if card:
            raise ValueError(f"{slug} has a new card. Review the selected blocks.")
        return display["blocks"]
    if "card" in display:
        if digest(card if original_card is None else original_card) != display["card"]:
            raise ValueError(f"Refresh display summaries for the new edition of {slug}")
        sources = {s["source_id"]: s["spectral"] for s in card["sources"]}
        for key, patch in display.get("sources", {}).items():
            sources[key].update(select(patch, SPECTRAL))
        targets = {v["name"]: v for v in card["variables"] if v["role"] == "target"}
        for name, hist in display.get("targets", {}).items():
            targets[name]["histogram"] = hist
    return card.get("sources") or []


if __name__ == "__main__":
    refresh()
