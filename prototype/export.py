"""Build the offline review or project the public catalog from versioned statistics."""

from __future__ import annotations

import argparse
import base64
import csv
import gzip
import hashlib
import html
import json
import re
from collections import Counter, defaultdict
from pathlib import Path
from typing import Any

import yaml

from nirs4all_datasets import public_pull
from nirs4all_datasets.catalog import bank_summary, withheld_ids
from nirs4all_datasets.passports import PassportCatalog
from nirs4all_datasets.public_pull.measured import recipes as measured_recipes
from nirs4all_datasets.qualify.anonymize import public_card
from nirs4all_datasets.schema import Tier
from nirs4all_datasets.site.explanations import COMPUTED_METRIC_HELP
from nirs4all_datasets.site.model import _dataset_view
from nirs4all_datasets.site.pages import _dataviz, _index_kpis
from nirs4all_datasets.studies import catalog_entries

if __package__:
    from .public_metadata import META, apply_display, copy_images, image_credit, project_card, project_descriptor, public_statistics, restricted_preview
else:
    from public_metadata import META, apply_display, copy_images, image_credit, project_card, project_descriptor, public_statistics, restricted_preview

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "prototype/out/data"


def read(path: Path) -> Any:
    return json.loads(path.read_text(encoding="utf-8"))


def write(name: str, obj: Any) -> None:
    if not re.fullmatch(r"[a-zA-Z0-9_-]+", name):
        raise ValueError(name)
    (OUT / f"{name}.json").write_text(json.dumps(obj, ensure_ascii=False, allow_nan=False, separators=(",", ":")), encoding="utf-8")


def rows(path: Path) -> list[dict[str, str]]:
    with path.open(encoding="utf-8-sig", newline="") as stream:
        return list(csv.DictReader(stream, delimiter=";"))


def access_info(entry: dict, index: dict, study_record: dict, rights: dict) -> dict:
    """Distinguish a callable preparation recipe from raw retrieval and redistribution rights."""
    study = entry.get("access")
    plan = index.get("retrieval", {})
    routes = plan.get("routes", [])
    recipe = next(
        (r for r in routes if r["id"] == "public_origin_recipe" and (r["method"] == "delegate" or (r["method"] == "raw_retrieve" and (r.get("canonicalization") or {}).get("engine") == "rust_recipe"))),
        None,
    )
    descriptor_tier = (index.get("descriptor") or {}).get("tier")
    local_recipe = descriptor_tier == "public" and public_pull.available(entry["id"])
    # The raw API resolves study-only originals from the bundled study registry.
    # Dataset IDs instead use the bundled index and its open routes.
    if not study_record.get("dataset") and study_record.get("raw_count") and study_record.get("id") == entry["id"]:
        raw_routes = [study_record.get("route") or {}]
    else:
        raw_routes = routes
    has_open_originals = any(
        route.get("method") == "raw_retrieve"
        and route.get("access", "open") == "open"
        and route.get("automated_download_allowed", True)
        for route in raw_routes
    )
    mode = "external"
    if study in ("Duplicate", "Embargo", "Withdrawn"):
        mode, action = "archive", study
    elif plan.get("status") == "token_required":
        mode, action = "gated", "Token"
    elif rights.get("category") == "restricted" or descriptor_tier == "private":
        mode, action = "gated", "Provider"
    elif study == "Request access":
        mode, action = "gated", "Request"
    elif recipe:
        if local_recipe and plan.get("status") == "raw_reproducible" and plan.get("public_retrievable") and recipe["access"] == "open" and recipe.get("automated_download_allowed"):
            mode, action = "direct", "Recipe"
        elif plan.get("status") == "manual_only":
            mode, action = "gated", "Guestbook"
        else:
            action = "Provider"
    elif not local_recipe and has_open_originals:
        action = "Files"
    else:
        action = "Provider"
    return {
        "access": action,
        "accessMode": mode,
        "retrievalStatus": plan.get("status"),
        "localRecipe": local_recipe and (mode in ("direct", "external") or action == "Guestbook"),
        "recipeVersion": (recipe["canonicalization"] or {}).get("recipe_version") if recipe else None,
    }


def signal_status(blocks: list[dict], visible: int, descriptor: dict) -> str:
    """Summarize curve coverage separately from licensing or access."""
    if not blocks:
        return "Descriptor only" if descriptor else "Source record"
    if visible:
        return "All sources" if visible == len(blocks) else "Some sources"
    if all(((x.get("spectral") or {}).get("profile") or {}).get("integrity", {}).get("finite_ratio") == 0 for x in blocks):
        return "No finite signal"
    return "No curve in review"


def evidence(source: Path, keys: dict, passports: PassportCatalog) -> dict:
    """Preserve each reviewed fact and prior examples, including unresolved disagreements."""
    review = source / "integration/passport_review"
    facts: dict = defaultdict(lambda: defaultdict(list))
    for table in ["hist", "hist_extra", "hist_pdf", "struct", "struct_extra", "struct_rtb", "paper", "web"]:
        file = review / f"{table}_facts.csv"
        for line, row in enumerate(rows(file), 2):
            facts[row["dataset_id"]][row["field_path"]].append([row["state"], row["subject"], row["value"], f"{file.name} · L{line}", row["sha256"], row["source"], row["locator"], row["url"]])
    for key in keys:
        for line in passports.markdown(key).splitlines():
            if line.startswith("| `") and ("déjà signalé" in line or "désaccord initial" in line):
                parts = line.strip("| ").split(" | ")
                if len(parts) == 4:
                    field, state, val, citation = parts
                    facts[key][field.strip("`")].append(["prior", state.partition(" · ")[2], html.unescape(val), citation])
    return facts


def claim_files(source: Path, review: dict) -> int:
    """Keep the original documentary evidence separately compressed for on-demand inspection."""
    archive = source / "transfer/archive_20261214/parsing/current"
    versions = {r["dataset_id"]: r for r in rows(source / "integration/passport_review/hist_versions.csv")}
    current = {r["dataset_id"]: r["sha256"] for r in rows(source / "integration/abc/passports.csv")}
    retained = {}
    with gzip.open(archive / "dossiers.jsonl.gz") as stream:
        for record in map(json.loads, stream):
            retained[record["dataset_id"]] = set(record["unchanged_document_claims"] + record["unchanged_index_claims"])

    def bundles(index):
        for file, lines in index.items():
            path = (source / file).resolve()
            if not path.is_relative_to(source.resolve()):
                raise ValueError("Bundle outside the documentary checkout")
            with gzip.open(path) as stream:
                for n, line in enumerate(stream, 1):
                    if n not in lines:
                        continue
                    key, digest = lines.pop(n)
                    if hashlib.sha256(line.rstrip()).hexdigest() != digest:
                        raise ValueError(f"{key} bundle digest mismatch")
                    bundle = json.loads(line)
                    if any(c["subject"]["dataset_id"] != key for c in bundle["claims"]):
                        raise ValueError(f"{key} foreign claim")
                    yield key, bundle
            if lines:
                raise ValueError(f"Missing lines in {file}")

    prior: dict = defaultdict(dict)
    for key, ids in retained.items():
        v = versions[key]
        if ids:
            if v["comparison"] != "same":
                raise ValueError("Cross-version carryover")
            prior[v["prior_bundle"]][int(v["prior_line"])] = (key, v["prior_line_sha256"])
    extra = {}
    for key, bundle in bundles(prior):
        claims = [c for c in bundle["claims"] if c["claim_id"] in retained[key]]
        if len(claims) != len(retained[key]) or any(c["subject"]["content_version"] != versions[key]["version"] for c in claims):
            raise ValueError(f"{key} retained claims mismatch")
        extra[key] = claims
    index: dict = defaultdict(dict)
    for r in review.values():
        key = r["dataset_id"]
        digest = current[key] if r["ID"] else versions[key]["current_line_sha256"]
        index[r["bundle"]][int(r["line"])] = (key, digest)
    total = 0
    for key, bundle in bundles(index):
        if not re.fullmatch(r"[a-zA-Z0-9_-]+", key):
            raise ValueError(key)
        bundle["retained_claims"] = extra.get(key, [])
        total += len(bundle["claims"]) + len(bundle["retained_claims"])
        with gzip.open(OUT / f"{key}.claims.gz", "wt", encoding="utf-8", compresslevel=3) as stream:
            json.dump(bundle, stream, ensure_ascii=False, allow_nan=False, separators=(",", ":"))
    return total


def scene_preview(root: Path, name: str, blocks: list[dict]) -> dict:
    """Bind an explicitly selected local cube to one reviewed block by identity and geometry."""
    import numpy as np

    from nirs4all_datasets import get

    if not re.fullmatch(r"[a-zA-Z0-9_-]+", name) or not (root / "multimodal" / name / "cohort.json").is_file():
        raise FileNotFoundError("The requested local review scene is missing.")
    ds = get(name, root=root)
    cubes = [s for s in ds.sources.values() if s.representation_id == "cube_hwb"]
    if len(cubes) != 1 or len(ds.sample_ids) != 1:
        raise ValueError("Select a single-scene cohort with one hyperspectral source")
    src = cubes[0]
    cube = src.values[0]
    axis = np.asarray(src.axis_coordinates["band"])
    sample = ds.sample_ids[0]
    matches = [b for b in blocks if sample in b["source"].split("/") and b["shape"] == "x".join(map(str, cube.shape))]
    if len(matches) != 1 or axis.shape != (cube.shape[2],) or not axis.size or not np.isfinite(axis).all():
        raise ValueError("Missing or ambiguous source scene or band grid")
    block = matches[0]
    unit = src.axis_units["band"]
    if unit != block["axis_unit"] or (axis[0], axis[-1]) != (float(block["first"]), float(block["last"])):
        raise ValueError("Scene axis does not match the reviewed bounds and units")
    indices = np.linspace(0, len(axis) - 1, min(15, len(axis))).round().astype(int)
    planes = cube[:, :, indices].transpose(2, 0, 1)
    if not np.isfinite(planes).all():
        raise ValueError("Display planes contain missing pixels")
    lo, hi = float(planes.min()), float(planes.max())
    pixels = np.rint(255 * (planes - lo) / (hi - lo or 1)).astype("uint8")
    return {"sample": sample, "unit": unit, "axis": axis[indices].tolist(), "shape": cube.shape, "lo": lo, "hi": hi, "pixels": pixels.reshape(len(planes), -1).tolist()}


def attach_visuals(slug: str, data: dict, card: dict, review: dict) -> list[dict]:
    """Bind display summaries to the reviewed edition. Only mutate the preview copy."""
    if data["id"] != slug:
        raise ValueError(f"{slug} visual identity mismatch")
    incoming = data["sources"]
    sources = card.get("sources", [])
    targets: dict[str, dict] = {}
    if sources:
        if not data.get("manifest") or data["manifest"] != review["registry"]["manifest"]:
            raise ValueError(f"{slug} source manifest mismatch")
        if set(incoming) != {s["source_id"] for s in sources}:
            raise ValueError(f"{slug} source set mismatch")
        targets = {v["name"]: v for v in card["variables"] if v["role"] == "target" and v["type"] == "numeric"}
        for name, hist in data["targets"].items():
            variable = targets[name]
            stats = variable["stats"]
            if sum(hist["counts"]) != stats["n"] - stats["n_missing"]:
                raise ValueError(f"{slug} target count mismatch")
            if not variable.get("histogram"):
                variable["histogram"] = hist
    else:
        blocks = {b["source"]: b for b in review["blocks"]}
        for name, item in incoming.items():
            block = blocks[name]
            n, width = item["shape"]
            axis = item["curve"]["axis"]
            if width != int(block["shape"].split("x")[-1]) or (axis[0], axis[-1]) != (float(block["first"]), float(block["last"])):
                raise ValueError(f"{slug} block grid mismatch")
            sources.append(
                {
                    "source_id": name,
                    "name": item["role"].replace("_", " "),
                    "instrument_name": block["instrument"],
                    "previewUnit": item["unit"],
                    "n_observations": n,
                    "n_variables": width,
                    "axis_unit": {"non précisée": "unit unspecified", "eV (en-tête, conflit README)": "eV (header conflicts with README)"}.get(block["axis_unit"], block["axis_unit"]),
                    "axis_min": min(axis),
                    "axis_max": max(axis),
                    "spectral": {},
                }
            )
    for src in sources:
        item = incoming[src["source_id"]]
        curve = item["curve"]
        axis = curve["axis"]
        if item["shape"] != [src["n_observations"], src["n_variables"]] or (min(axis), max(axis)) != (src["axis_min"], src["axis_max"]):
            raise ValueError(f"{slug} incompatible source dimensions")
        if axis not in (sorted(axis), sorted(axis, reverse=True)):
            # An overlapping detector grid cannot be drawn as a function of wavelength.
            import numpy as np

            curve["nativeAxis"] = axis
            curve["axis"] = np.linspace(0, src["n_variables"] - 1, len(axis)).round().astype(int).tolist()
        sp = src["spectral"]
        if not sp.get("curve") or curve.get("relative"):
            sp["curve"] = curve
        if item.get("score_plot") and not sp.get("score_plot"):
            sp["score_plot"] = item["score_plot"]
        existing = {p["target"] for p in sp.get("xy") or []}
        for pair in item.get("xy", []):
            if pair["target"] not in targets:
                raise ValueError(f"{slug} unknown target")
            if pair["target"] not in existing:
                sp.setdefault("xy", []).append(pair)
    return sources


def bind_images(visuals: Path | None, slug: str, study_id: str, blocks: list[dict], sources: list[dict]) -> dict:
    """Bind spatial previews to a reviewed source, independent of the PCA or curve selection."""
    path = visuals / "spatial" / (slug + ".json") if visuals else None
    if not path or not path.is_file():
        return {}
    obj = read(path)
    if obj["id"] != slug or not re.fullmatch(r"[a-zA-Z0-9_-]+", slug):
        raise ValueError("Spatial identity mismatch")
    inventory = {b["source"]: b for b in blocks}
    indexed = {s["source_id"]: s for s in sources}
    images = obj["images"]
    for i, (name, image) in enumerate(images.items()):
        block, src = inventory[name], indexed[name]
        h, w, bands = image["shape"]
        y, x, height, width = image["window"]
        indices, axis = image["indices"], image["axis"]
        layout = image.get("layout", "cube")
        geometry = block["shape"] == f"{h}x{w}x{bands}" and layout == "cube"
        if layout in ("pixel grid", "original cube") and image["study"] == study_id == block["ID"]:
            # Converted rows can represent all pixels, or a spatial summary of the original cube.
            expected = h * w if layout == "pixel grid" else src["n_observations"]
            geometry = block["shape"] == f"{expected}x{bands}"
        if (
            not geometry
            or bands != src["n_variables"]
            or not (0 <= y < y + height <= h and 0 <= x < x + width <= w)
            or len(indices) != len(axis)
            or len(axis) != len(image["planes"])
            or indices != sorted(set(indices))
            or (indices[0], indices[-1]) != (0, bands - 1)
            or (axis[0], axis[-1]) != (float(block["first"]), float(block["last"]))
        ):
            raise ValueError(f"{slug} spatial grid mismatch")
        image["unit"] = src["axis_unit"]
        files = []
        for j, payload in enumerate([image["composite"], *image["planes"]]):
            binary = base64.b64decode(payload, validate=True)
            if not binary.startswith(b"\x89PNG\r\n\x1a\n"):
                raise ValueError("Expected a PNG display image")
            filename = f"{slug}-scene-{i}-{j}.png"
            (OUT / filename).write_bytes(binary)
            files.append("data/" + filename)
        image["composite"], image["planes"] = files[0], files[1:]
    return images


def inventory_counts(blocks: list[dict]) -> dict:
    """Keep row totals separate from spatial blocks and from distinct sample IDs."""
    shapes = [tuple(map(int, b["shape"].split("x"))) for b in blocks]
    matrices = [s for s in shapes if len(s) == 2]
    cubes = [s for s in shapes if len(s) == 3]
    return {
        "matrixRows": sum(s[0] for s in matrices) if matrices else None,
        "cubeCount": len(cubes) or None,
        "bandCounts": sorted({s[-1] for s in cubes or matrices}),
    }


def export(source: Path | None, scene_root: Path | None, scenes: dict[str, str], visuals: Path | None = None) -> None:
    OUT.mkdir(exist_ok=True, parents=True, mode=0o700)
    doc = read(ROOT / "catalog/studies.json")
    bank = yaml.load((ROOT / "catalog/datasets.yaml").read_text(), Loader=yaml.CSafeLoader)
    index = read(ROOT / "catalog/index.json")["datasets"]
    held = withheld_ids(ROOT)
    studies = {r["id"]: r for r in doc["studies"]}
    if scenes and (not scene_root or scenes.keys() - studies.keys()):
        raise ValueError("A local root and known study identifiers are required for scene previews")
    entries = catalog_entries(bank["datasets"], doc["studies"])
    public = source is None
    if public:
        if scenes or visuals or scene_root:
            raise ValueError("The public catalog uses only versioned inputs")
        metadata = read(META / "coverage.json")
        displays = read(META / "summaries.json")
        records = metadata["records"]
        if metadata["date"] != doc["as_of"] or set(records) != {e["id"] for e in entries} - held or displays.keys() - records.keys():
            raise ValueError("Refresh the reviewed catalog statistics")
        fields = metadata["fields"]
        coverage = {k: {f: r["coverage"].get(f, "not_extracted") for f in fields} for k, r in records.items()}
        registry_size = metadata["registry"]
        review = {k: r["review"] for k, r in records.items()}
        terms = {k: {"license": r["originLicense"], "category": r["originReview"]} for k, r in records.items()}
        copies, local, matched = {}, {}, {k: r.get("productIDs") for k, r in records.items()}
        panels = defaultdict(dict)
        facts = defaultdict(dict)
        abc = defaultdict(dict)
    else:
        reg = read(source / "registries/field-registry-v2-20261104/field_registry.v2.json")
        fields = {r["field_id"]: [r["definition"], r["deposit_requirement"]["level"], r["deposit_requirement"]["module"]] for r in reg["fields"] if r["claimable"]}
        terms = {r["ID"]: r for r in rows(source / "integration/abc/terms.csv")}
        # Product codes were reconciled across sensors against the same reference table.
        matched = {
            r["ID"]: int(r["matched"]) for r in rows(source / "integration/abc/spectrofood.csv") if r["complete"] == "True" and r["matched"] == r["references"] and all(r[k] == "0" for k in ("extra", "absent", "ambiguous"))
        }
        catalog = PassportCatalog(source)
        modes = {x["ID"]: x for x in rows(source / "integration/decisions.csv") if x["conversion"] == "modes"}
        if visuals:
            required = {e["id"] for e in entries if e.get("analysis_scope") or studies.get(e.get("study_id"), {}).get("representation") in ("Specialized", "Discrete modes")}
            if missing := sorted(name for name in required if not (visuals / (name + ".json")).is_file()):
                raise ValueError(f"Missing display summaries for {len(missing)} records, starting with {missing[:3]}")
        coverage = {r.pop("dataset_id"): r for r in rows(source / "integration/passport_review/coverage.csv")}
        facts = evidence(source, coverage, catalog)
        review = {r["ID"] or r["dataset_id"]: r for r in rows(source / "integration/passport_review/passports.csv")}
        local = read(scene_root / "inventory.json") if scene_root and (scene_root / "inventory.json").is_file() else {}
        copies = {r["ID"] or r["dataset_id"]: r["local"] for r in local.get("datasets", [])}
        if copies and set(copies) != set(review):
            raise ValueError("Local inventory does not match the reviewed edition")
        abc: dict = defaultdict(lambda: defaultdict(list))
        for name in ("instruments", "priority_a", "units", "analytical_units", "science_review", "series_checks", "series", "series_folds", "populations", "partitions", "evidence"):
            for record in rows(source / f"integration/abc/{name}.csv"):
                abc[record["ID"]][name].append(record)
                if name in ("series", "series_folds"):
                    abc[record["other"]][name].append(record)
        food = source / "parsing/enrichment/food_post_recolte"
        panels: dict = defaultdict(lambda: defaultdict(list))
        for name in ("tasks", "metrics", "manifest", "targets", "proofs", "domains", "blocks", "exclusions", "duplicates", "provenance"):
            for record in rows(food / (name + ".csv")):
                panels[record["ID"]][name].append(record)
        registry_size = len(reg["fields"])
    inventory = read(ROOT / "src/nirs4all_datasets/qualify/metric_inventory.json")
    summary: list = []
    views = []
    counts: Counter = Counter()
    by_field: dict = defaultdict(Counter)
    for entry in entries:
        slug = entry["id"]
        key = entry.get("study_id", slug)
        study = studies.get(key, {})
        if public and slug in held:
            if entry.get("has_card"):
                raise ValueError(f"{slug} has a new card. Reassess the catalog hold.")
            continue
        review_key = slug if public else key
        info = review[review_key]
        rid = slug if public else info["dataset_id"]
        covered = coverage[rid]
        if set(covered) != set(fields):
            raise ValueError(f"{key} field registry mismatch")
        if entry["tier"] == "anonymized":
            raise ValueError("This private crosswalk does not authorize identity joins on anonymized datasets.")
        desc = index.get(slug, {})
        if entry.get("is_stale"):
            raise ValueError(f"{slug} has a stale descriptor, manifest or card")
        original_card = read(ROOT / "datasets" / slug / "card.json") if entry.get("has_card") else {}
        card = public_card(original_card, Tier(entry["tier"])) if original_card else {}
        descriptor = desc.get("descriptor") or {}
        if descriptor and not card and descriptor.get("reproducibility", {}).get("qualification_status") != "not_run":
            raise ValueError(f"{slug} has no qualification card or documented reason")
        if slug in held:
            if card:
                raise ValueError(f"{slug} has a new card. Reassess the catalog hold.")
            review.pop(key)
            coverage.pop(rid)
            for filename in (f"{slug}.json", f"{rid}.claims.gz"):
                (OUT / filename).unlink(missing_ok=True)
            continue
        block = card.get("sources") or []
        access = access_info(entry, desc, study, terms.get(review_key, {}))
        tier = entry["tier"] if desc else None
        restricted = restricted_preview(tier, access["access"], terms.get(review_key, {}).get("category"), access["retrievalStatus"])
        declared_channels = entry.get("n_features_total")
        if block and all(src.get("n_variables") is not None for src in block):
            # Report the analyzed grid in both the landing charts and the catalog.
            entry = {**entry, "n_features_total": sum(src["n_variables"] for src in block)}
        if descriptor:
            views.append(_dataset_view(ROOT, entry, index))
        credit = None
        if public:
            record = records[slug]
            review_data = {"blocks": [], "references": [], "registry": {}}
            display = displays.get(slug, {})
            mode_summary = display.get("modes")
            block = apply_display(slug, card, display, study, original_card=original_card)
            selected = bool(block and not card)
            project_card(card, tier, restricted)
            project_descriptor(descriptor, restricted)
            if selected:
                block = [
                    {**s, "spectral": public_statistics(s["spectral"], tier, restricted)}
                    for s in block
                ]
            images = {}
            if "images" in display:
                credit = image_credit(tier, restricted, record["originLicense"], study, descriptor)
                if not credit or display["images"].keys() - {s["source_id"] for s in block}:
                    raise ValueError(f"{slug} has an unauthorized or unbound preview")
                images = copy_images(slug, display, OUT)
            inventory_facts = {k: record[k] for k in ("matrixRows", "cubeCount", "bandCounts") if k in record}
            devices, references = record["reportedDevices"], record["referenceVariables"]
        else:
            review_data = catalog.lookup(rid)
            extra = visuals / (slug + ".json") if visuals else None
            display = read(extra) if extra and extra.is_file() else {}
            mode_summary = display.get("modes")
            if mode_summary:
                if display["id"] != slug or mode_summary["count"] != int(modes[key]["modes"]) or mode_summary["structures"] != int(modes[key]["structures"]):
                    raise ValueError(f"{slug} mode summary mismatch")
            elif display:
                block = attach_visuals(slug, display, card, review_data)
            selected = bool(block and not card)
            images = bind_images(visuals, slug, key, review_data["blocks"], block)
            inventory_facts = inventory_counts(review_data["blocks"]) if not descriptor and review_data["blocks"] else {}
            devices = sorted({x["model"].strip() for x in abc[key].get("instruments", []) if x["model"].strip()})
            references = len({x["variable"] for x in review_data["references"] if x.get("variable")})
        metrics = [s.get("spectral") or {} for s in block]
        profiled = [x for x in block if any(v is not None for v in ((x.get("spectral") or {}).get("curve") or {}).get("median", []))]
        variables = card.get("variables") or []
        features = {
            "Spatial image": bool(images),
            "Observation count": bool(card.get("alignment", {}).get("n_observations_total")),
            "Structured descriptor": bool(desc),
            "Identity card": bool(card),
            "Sample count": entry.get("n_samples") is not None,
            "At least one target": bool(entry.get("n_targets")),
            "Supplied split": bool(entry.get("has_split")),
            "Quantile curve": bool(profiled),
            "Calculated modes": bool(mode_summary),
            "Target histogram": any(v.get("histogram") for v in variables if v.get("role") == "target"),
            "Spectral profile": any(m.get("profile") for m in metrics),
            "PCA scores": any((m.get("score_plot") or {}).get("points") for m in metrics),
            "Channel correlations": any(m.get("xy") for m in metrics),
            "Postharvest tasks": bool(panels[key].get("tasks")),
            "Documentary conflict": bool(int(info["conflicts"])),
            "Multiple sources": len(block) > 1,
        }
        counts.update(label for label, available in features.items() if available)
        for field, state in covered.items():
            by_field[field][state] += 1
        detail = {
            "card": card,
            "supplement": bool(display and not mode_summary),
            "modes": mode_summary,
            "images": images,
            "visualSources": block if selected else None,
            "descriptor": desc.get("descriptor"),
            "retrieval": desc.get("retrieval"),
            "recipeFiles": [{"file_name": f["filename"], "size": f["size"], "sha256": f["sha256"]}
                            for f in measured_recipes().get(slug, {}).get("files", [])] if entry["tier"] == "public" else [],
            "study": study,
            "review": info,
            "references": review_data["references"],
            "coverage": covered,
            "facts": facts[rid],
            "experiments": panels[key],
            "limitations": review_data["registry"].get("limits"),
            "papers": (study.get("review") or doc["historical"][slug])["papers"],
        }
        detail.update(blocks=review_data["blocks"], science=abc[key])
        if key in scenes and scene_root:
            detail["scene"] = scene_preview(scene_root, scenes[key], review_data["blocks"])
        write(slug, detail)
        # Label catalog previews with the source they actually summarize.
        available = profiled or block or descriptor.get("sources") or []
        first = available[0] if available else {}
        preview = first["spectral"]["curve"] if profiled else {}
        name = entry["name"]
        licenses = {x["license"] for x in descriptor.get("origin_sources", []) if x.get("license")}
        spatial = next(iter(images), None)
        modalities = list(study.get("modalities", ["spectroscopy"]))
        if images and "hyperspectral" not in modalities:
            modalities.append("hyperspectral")
        if not images and any(s["modality"] == "hyperspectral" for s in descriptor.get("sources", [])):
            modalities.append("hyperspectral spectra")
        row = {
            "id": slug,
            **inventory_facts,
            "productIDs": matched.get(review_key),
            "reportedDevices": devices,
            "referenceVariables": references or None,
            "documents": int(info["documents"]),
            "imageSource": spatial,
            "image": images[spatial]["composite"] if spatial else None,
            "imageCredit": credit,
            "imageShape": images[spatial]["shape"] if spatial else None,
            "cropped": images[spatial]["window"][2:] != images[spatial]["shape"][:2] if spatial else False,
            "modeSummary": {"structures": mode_summary["structures"], "count": mode_summary["count"], "bins": mode_summary["columns"]["frequency"]["histogram"]["counts"]} if mode_summary else None,
            "sid": entry.get("study_id"),
            "name": name,
            "domain": entry.get("application_domain") or entry.get("domain"),
            "collection": entry.get("domain") if descriptor else None,
            "family": entry.get("spectro_family") if descriptor else None,
            "totalChannels": entry.get("n_features_total"),
            "declaredChannels": declared_channels,
            "signalTypes": sorted({x["signal_type"] for x in descriptor.get("sources", []) if x.get("signal_type") not in (None, "auto", "unknown")} or set(study.get("signals", []))),
            "catalogLicense": entry.get("license"),
            "technique": study.get("technique") or entry.get("spectro_family"),
            "modalities": modalities,
            "n": entry.get("n_samples"),
            "obs": None if selected else (card.get("alignment") or {}).get("n_observations_total") if card else first.get("n_observations") if len(available) == 1 else None,
            "sources": entry.get("n_sources"),
            "channels": first.get("n_variables"),
            "unit": first.get("axis_unit"),
            "lo": first.get("axis_min"),
            "hi": first.get("axis_max"),
            "instrument": first.get("instrument_name"),
            "previewSource": first.get("source_id") if preview else None,
            "signalStatus": "Selected blocks" if selected else signal_status(block, len(profiled), descriptor),
            "curveCount": len(profiled),
            "pcaCount": sum(bool((m.get("score_plot") or {}).get("points")) for m in metrics),
            "histogramCount": sum(bool(v.get("histogram")) for v in variables if v.get("role") == "target"),
            "correlationCount": sum(len(m.get("xy") or []) for m in metrics),
            "targets": entry.get("targets"),
            "targetCount": entry.get("n_targets"),
            "task": entry.get("task"),
            **access,
            "tier": tier,
            "covered": int(info["combined"]),
            "conflicts": int(info["conflicts"]),
            "conflictFields": [k for k, state in covered.items() if state == "conflict"],
            "features": [k for k in features if features[k]],
            "originLicense": terms.get(review_key, {}).get("license") or study.get("source_license") or (licenses.pop() if len(licenses) == 1 else None),
            "originReview": terms.get(review_key, {}).get("category"),
            "scope": "Calculated modes"
            if mode_summary
            else "Selected blocks"
            if selected
            else entry.get("analysis_scope") or ("Protocol " + str(card["protocol_version"]) if card else "Descriptor only" if descriptor else None),
            "local": copies.get(key),
            "material": study.get("representation") or "Historical",
            "group": study.get("group"),
            "version": entry.get("content_version"),
            "search": " ".join([study.get("url", ""), entry.get("doi") or "", *study.get("devices", []), *((card.get("identity") or {}).get("keywords") or [])]),
            "preview": [preview.get("axis"), preview.get("median")],
        }
        summary.append(row)
    if len({r["id"] for r in summary}) != len(coverage) or len(summary) != len(coverage):
        raise ValueError("Catalog and documentary IDs do not form a bijection")
    print("records", len(summary), "actions", Counter(r["access"] for r in summary), "features", counts)
    print("field states", sum(by_field.values(), Counter()), "metrics", len(inventory["metrics"]))
    print("experiments", {k: sum(len(v.get(k, [])) for v in panels.values()) for k in ("manifest", "tasks", "metrics")})
    field_states = sum(by_field.values(), Counter())
    totals = {
        "historical": sum(r["sid"] is None for r in summary),
        "recent": len(studies),
        "conflicts": field_states["conflict"],
        "documented": sum(field_states[k] for k in ("prior", "revisited", "added")),
        "added": field_states["added"],
        "gained": sum("added" in v.values() for v in coverage.values()),
        "registry": registry_size,
        "tasks": sum(len(v.get("tasks", [])) for v in panels.values()),
    }
    if not public:
        totals["claims"] = claim_files(source, review)
        print("assertions", totals["claims"])
    # Use the same SVG charts and scientific groupings as the production landing page.
    # Only structured datasets participate in the bank statistics.
    bank_stats = bank_summary([v.entry for v in views])
    charts = re.sub(r'href="dataset/([a-zA-Z0-9_-]+)\.html"', r'href="#/record/\1/Overview"', _dataviz(bank_stats, views))
    write("landing", {"charts": charts, "kpis": _index_kpis(bank_stats, views), "knownSamples": sum(bool(v.entry.get("n_samples")) for v in views)})
    write("catalog", summary)
    write(
        "audit",
        {
            "totals": totals,
            "inventory": local.get("as_of"),
            "fields": fields,
            "coverage": by_field,
            "counts": counts,
            "metrics": inventory["metrics"],
            "help": COMPUTED_METRIC_HELP,
            "date": doc["as_of"],
            "public": public,
            "policy": None if public else read(food / "protocol.json"),
        },
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("--scene-root", type=Path)
    parser.add_argument("--scene", nargs=2, metavar=("STUDY", "COHORT"), action="append", default=[])
    parser.add_argument("--visuals", type=Path, help="Local workstation display summaries")
    args = parser.parse_args()
    export(args.source, args.scene_root, dict(args.scene), args.visuals)
