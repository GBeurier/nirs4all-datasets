"""Assemble the catalog index from descriptors + generated cards/manifests/health (schema 2.0).

The catalog (``catalog/datasets.yaml``) is a small, git-tracked index aggregating each descriptor
(``catalog/datasets/<id>.yaml``) with key fields from its generated card and manifest
(``datasets/<id>/card.json`` / ``manifest.json``) and the origin health report
(``catalog/health.json``). It is the source of truth for ``list``/``search`` and for the static site.
Building it is cheap (reads small YAML/JSON), so it is regenerated wholesale.

An edited descriptor invalidates its qualification. A reviewed edition may carry
forward a specific historical sample count and its evidence, without treating
old qualification statistics or curated variables as current.
"""
from __future__ import annotations

import json
from copy import deepcopy
from functools import lru_cache
from pathlib import Path
from statistics import median
from typing import Any

import yaml

from nirs4all_datasets.manifest import metadata_hash, processing_hash, sha256_bytes
from nirs4all_datasets.schema import DatasetDescriptor, Tier

SCHEMA_VERSION = "2.0"


def _read_json(path: Path) -> dict[str, Any] | None:
    if not path.exists():
        return None
    data: dict[str, Any] = json.loads(path.read_text(encoding="utf-8"))
    return data


def descriptor_paths(root: str | Path) -> list[Path]:
    """All descriptor YAML files under ``<root>/catalog/datasets``."""
    return sorted((Path(root) / "catalog" / "datasets").glob("*.yaml"))


def _bundled_catalog_file(name: str) -> Path:
    """Locate a bundled catalog file in a source checkout or an installed wheel."""
    checkout = Path(__file__).resolve().parents[2] / "catalog" / name
    if checkout.is_file():
        return checkout
    from importlib.metadata import distribution

    return Path(str(distribution("nirs4all-datasets").locate_file(f"catalog/{name}")))


def withheld_ids(root: str | Path, *, bundled: bool = False) -> set[str]:
    """Return dataset IDs excluded from discovery by the selected catalog."""
    path = _bundled_catalog_file("withheld.yaml") if bundled else Path(root) / "catalog" / "withheld.yaml"
    return set(yaml.safe_load(path.read_text(encoding="utf-8")) or []) if path.is_file() else set()


APPLICATION_DOMAINS_FILE = Path("catalog") / "application_domains.yaml"
NOT_CURATED = "Not curated"
UNDISCLOSED = "Undisclosed"


def load_application_domains(root: str | Path) -> dict[str, Any] | None:
    """Read the curated ``catalog/application_domains.yaml`` (closed domain list + per-dataset entries), or ``None``."""
    path = Path(root) / APPLICATION_DOMAINS_FILE
    if not path.exists():
        return None
    data = yaml.safe_load(path.read_text(encoding="utf-8")) or {}
    if not isinstance(data, dict):
        raise ValueError(f"{path}: top-level YAML must be a mapping.")
    return data


def application_domain_errors(mapping: dict[str, Any], dataset_ids: set[str]) -> list[str]:
    """Coverage and closed-list errors: every catalog dataset needs exactly one known primary domain."""
    allowed = set(mapping.get("domains") or [])
    entries = mapping.get("datasets") or {}
    errors = [f"{dataset_id}: no curated application domain." for dataset_id in sorted(dataset_ids - set(entries))]
    errors += [f"{dataset_id}: curated application domain for an unknown dataset." for dataset_id in sorted(set(entries) - dataset_ids)]
    for dataset_id, entry in sorted(entries.items()):
        domains = [entry.get("primary"), *(entry.get("secondary") or [])] if isinstance(entry, dict) else [None]
        errors += [f"{dataset_id}: domain {domain!r} is not in the closed list." for domain in domains if domain not in allowed]
        if isinstance(entry, dict) and not entry.get("evidence"):
            errors.append(f"{dataset_id}: application domain has no evidence.")
    return errors


def _application_domain(mapping: dict[str, Any] | None, entry: dict[str, Any]) -> str | None:
    """Curated primary domain for the index entry; masked for the anonymized tier like the descriptor domain."""
    if mapping is None:
        return None
    if entry.get("tier") == "anonymized":
        return UNDISCLOSED
    curated = (mapping.get("datasets") or {}).get(entry["id"])
    return str(curated["primary"]) if isinstance(curated, dict) and curated.get("primary") else NOT_CURATED


def _spectro_family(descriptor: DatasetDescriptor) -> str:
    """Declared technique families, with known ranges refining broad source labels."""
    from nirs4all_datasets.spectroscopy import spectroscopy_family

    return spectroscopy_family([source.model_dump(mode="json") for source in descriptor.sources])


def _reviewed_editions(root: Path) -> dict[str, Any]:
    return _read_json(root / "catalog" / "reviewed-editions.json") or {}


def _text_hash(path: Path) -> str | None:
    """Hash tracked UTF-8 metadata with LF line endings across platforms."""
    return sha256_bytes(path.read_text(encoding="utf-8").encode("utf-8")) if path.is_file() else None


def _qualification_hashes(card: dict[str, Any]) -> dict[str, Any]:
    integrity = card.get("integrity") or {}
    return {"processing_hash": integrity.get("processing_hash"), "metadata_hash": integrity.get("metadata_hash")}


def _edition_card_binding(card: dict[str, Any], card_sha256: str | None) -> dict[str, Any]:
    return {
        "card_sha256": card_sha256,
        **{f"qualification_{key}": value for key, value in _qualification_hashes(card).items()},
        "n_samples": (card.get("alignment") or {}).get("n_samples"),
    }


def _matches_reviewed_edition(
    edition: dict[str, Any], card: dict[str, Any], *, descriptor_sha256: str | None,
    processing: str, metadata: str, manifest_sha256: str | None, card_sha256: str | None,
) -> bool:
    return bool(card) and edition == {
        "descriptor_sha256": descriptor_sha256,
        "processing_hash": processing,
        "metadata_hash": metadata,
        "manifest_sha256": manifest_sha256,
        **_edition_card_binding(card, card_sha256),
    }


def catalog_entry(root: str | Path, descriptor: DatasetDescriptor, *, health: dict[str, Any] | None = None) -> dict[str, Any]:
    """Build one catalog index entry, enriched only by *fresh* card/manifest data + origin health.

    Multi-source and multi-Y aware: sources[], variables (targets + metadata), tier, both version axes,
    derived ``spectro_family``, and origin/health facts the site's whole-bank dataviz consumes.
    """
    return _catalog_entry(Path(root), descriptor, health, _reviewed_editions(Path(root)).get(descriptor.id))


def _catalog_entry(root: Path, descriptor: DatasetDescriptor, health: dict[str, Any] | None, edition: dict[str, Any] | None) -> dict[str, Any]:
    data_dir = root / "datasets" / descriptor.id
    card = _read_json(data_dir / "card.json") or {}
    manifest = _read_json(data_dir / "manifest.json") or {}
    current = processing_hash(descriptor)
    current_meta = metadata_hash(descriptor)
    integ = card.get("integrity") or {}
    card_fresh = bool(card) and integ.get("processing_hash") == current
    manifest_fresh = bool(manifest) and manifest.get("processing_hash") == current
    card_meta_stale = bool(card) and "metadata_hash" in integ and integ.get("metadata_hash") != current_meta
    is_stale = (bool(card) and not card_fresh) or card_meta_stale or (bool(manifest) and not manifest_fresh)
    historical = False
    if edition is not None:
        historical = _matches_reviewed_edition(
            edition, card,
            descriptor_sha256=_text_hash(root / "catalog" / "datasets" / f"{descriptor.id}.yaml"),
            processing=current, metadata=current_meta, manifest_sha256=_text_hash(data_dir / "manifest.json"),
            card_sha256=_text_hash(data_dir / "card.json"),
        )
        # A new qualification retires its review record explicitly. A changed
        # card, manifest, count or descriptor cannot silently renew approval.
        is_stale = not historical
        card_fresh = False

    # Display fields come from the PUBLIC descriptor (masked name/targets/domain for the anonymized tier);
    # the integrity hashes above stay keyed to the real descriptor (the card/manifest were hashed from it).
    from nirs4all_datasets.index import _retrieval  # lazy: share the cross-language acquisition planner
    from nirs4all_datasets.qualify.anonymize import public_descriptor  # lazy: keeps `import catalog` light
    from nirs4all_datasets.schema import VarType

    pub = public_descriptor(descriptor)
    retrieval = _retrieval(root, pub)
    alignment = card.get("alignment", {}) if card_fresh else {}
    targets = pub.targets
    metadata_vars = pub.metadata_variables
    n_features_total = sum(s.n_variables for s in pub.sources if s.n_variables is not None) or None

    # task type from the target dtypes (categorical/text -> classification, else regression)
    _class_types = {VarType.CATEGORICAL, VarType.TEXT, VarType.IDENTIFIER}
    task_kinds = sorted({("classification" if t.type in _class_types else "regression") for t in targets})
    if card_fresh and not card_meta_stale:
        from nirs4all_datasets.card_tasks import card_task_kinds, project_card_tasks

        observed = card_task_kinds(project_card_tasks(card), [t.name for t in targets])
        if observed is not None:
            task_kinds = sorted(observed)
    task = "+".join(task_kinds) if task_kinds else None
    # detected spectral signal type(s) (absorbance/reflectance/…), from a fresh card, kept only when confident
    signal_types = sorted({s["signal_type"] for s in (card.get("sources") or []) if card_fresh and s.get("signal_type") and (s.get("signal_type_confidence") or 0) >= 0.5}) if card_fresh else []

    entry: dict[str, Any] = {
        "id": pub.id,
        "name": pub.name,
        "domain": pub.domain,
        "tier": pub.tier.value,
        "license": pub.governance.license,
        "content_version": pub.versions.content,
        "schema_protocol": pub.versions.schema_protocol,
        "spectro_family": _spectro_family(pub),
        "modalities": sorted({s.modality.value for s in pub.sources}),
        "n_sources": len(pub.sources),
        "source_ids": [s.source_id for s in pub.sources],
        "n_features_total": n_features_total,
        "alignment_level": pub.alignment_level.value,
        "n_targets": len(targets),
        "targets": [t.name for t in targets],
        "task": task,
        "signal_types": signal_types,
        "profile_scores": alignment.get("profile_scores") if card_fresh else None,
        "n_metadata": len(metadata_vars),
        "has_split": bool(pub.splits),
        "splits": [s.name for s in pub.splits],
        "n_samples": edition["n_samples"] if historical and edition else alignment.get("n_samples"),
        "doi": pub.dataverse.doi,
        "retrieval_status": retrieval.get("status"),
        "retrieval_public_retrievable": retrieval.get("public_retrievable"),
        "retrieval_public_redistributable": retrieval.get("public_redistributable"),
        "retrieval_canonical_hosted": bool(retrieval.get("canonical_hosted")),
        "retrieval_route_count": len(retrieval.get("routes") or []),
        "origin_kinds": sorted({s.kind.value for s in pub.origin_sources}),
        "origin_access": sorted({s.access.value for s in pub.origin_sources}),
        "n_publications": len(pub.publications),
        "card_protocol": card.get("protocol_version") if card_fresh else None,
        "content_hash": integ.get("content_hash") if card_fresh else None,
        "processing_hash": current,
        "metadata_hash": current_meta,
        "has_card": bool(card),
        "has_manifest": bool(manifest),
        "is_stale": is_stale,
        "publishable": not descriptor.publication_blockers(),
    }
    if historical:
        entry["qualification"] = {
            "status": "reviewed_historical",
            "processing_hash": integ["processing_hash"],
            "metadata_hash": integ.get("metadata_hash"),
        }
        entry["card_protocol"] = card["protocol_version"]
        if card["protocol_version"] == "native-1":
            entry["analysis_scope"] = "Reviewed source summaries"
    review = card.get("qualification_provenance") or {}
    if (card_fresh or historical) and review.get("assessment_mode") == "source_review":
        entry["analysis_scope"] = review["scope"]
    if health is not None and pub.tier is not Tier.ANONYMIZED:
        entry["health"] = health
    curation = card.get("curation") if card_fresh else None
    if curation and curation.get("views"):
        entry.update({"n_curated_metadata": len(curation["views"].get("M", [])), "n_curated_targets": len(curation["views"].get("Y", [])), "curated_metadata": curation["views"].get("M", []), "curated_targets": curation["views"].get("Y", []), "identity_status": alignment.get("identity_status"), "technical_repetitions": alignment.get("technical_repetitions")})
    return entry


def _counter(values: Any) -> dict[str, int]:
    """Frequency map, ordered by descending count then key (stable for the site dataviz)."""
    out: dict[str, int] = {}
    for v in values:
        out[v] = out.get(v, 0) + 1
    return dict(sorted(out.items(), key=lambda kv: (-kv[1], kv[0])))


def _distribution(xs: list[int]) -> dict[str, int | float] | None:
    """min/median/max/total of a list of counts, or ``None`` when empty."""
    if not xs:
        return None
    s = sorted(xs)
    return {"min": s[0], "median": median(s), "max": s[-1], "total": sum(xs)}


def bank_summary(entries: list[dict[str, Any]]) -> dict[str, Any]:
    """Whole-bank (global) aggregate metrics over all catalog entries — powers the site's dataviz.

    Counts by tier / spectroscopy family / domain / license / origin kind, the #samples and
    #wavelengths distributions, and structural mixes (multi- vs single-source, with-target vs
    metadata-only, native split, degraded health). Pure aggregation of the per-dataset index.
    """
    return {
        "n_datasets": len(entries),
        "n_with_card": sum(1 for e in entries if e.get("has_card")),
        "n_stale": sum(1 for e in entries if e.get("is_stale")),
        "n_publishable": sum(1 for e in entries if e.get("publishable")),
        "n_multi_source": sum(1 for e in entries if (e.get("n_sources") or 0) > 1),
        "n_with_targets": sum(1 for e in entries if (e.get("n_targets") or 0) > 0),
        "n_metadata_only": sum(1 for e in entries if (e.get("n_targets") or 0) == 0),
        "n_with_split": sum(1 for e in entries if e.get("has_split")),
        "n_degraded": sum(1 for e in entries if (e.get("health") or {}).get("degraded")),
        "by_tier": _counter(e["tier"] for e in entries),
        "by_spectro_family": _counter(e["spectro_family"] for e in entries),
        "by_domain": _counter((e.get("domain") or "unknown") for e in entries),
        "by_application_domain": _counter(e["application_domain"] for e in entries if e.get("application_domain")),
        "by_retrieval_status": _counter(e.get("retrieval_status") or "unknown" for e in entries),
        "license_mix": _counter(e["license"] for e in entries),
        "origin_kinds": _counter(k for e in entries for k in e.get("origin_kinds", [])),
        "samples": _distribution([e["n_samples"] for e in entries if e.get("n_samples")]),
        "n_unknown_sample_identity": sum(e.get("n_samples") is None for e in entries),
        "features": _distribution([e["n_features_total"] for e in entries if e.get("n_features_total")]),
        "total_sources": sum(e.get("n_sources") or 0 for e in entries),
        "total_targets": sum(e.get("n_targets") or 0 for e in entries),
        "total_publications": sum(e.get("n_publications") or 0 for e in entries),
    }


def build_catalog(root: str | Path, *, write: bool = True) -> dict[str, Any]:
    """Assemble (and optionally write) ``catalog/datasets.yaml`` from all descriptors + health."""
    root = Path(root)
    health_map = (_read_json(root / "catalog" / "health.json") or {}).get("datasets", {})
    editions = _reviewed_editions(root)
    entries = [
        _catalog_entry(root, DatasetDescriptor(**(yaml.safe_load(p.read_text(encoding="utf-8")) or {})), health_map.get(p.stem), editions.get(p.stem))
        for p in descriptor_paths(root)
    ]
    unknown = editions.keys() - {row["id"] for row in entries}
    if unknown:
        raise ValueError(f"Reviewed editions have no descriptor for {sorted(unknown)}")
    domains = load_application_domains(root)
    if domains is not None:
        for entry in entries:
            entry["application_domain"] = _application_domain(domains, entry)
    catalog = {"schema_version": SCHEMA_VERSION, "n_datasets": len(entries), "summary": bank_summary(entries), "datasets": entries}
    if write:
        from nirs4all_datasets.index import build_index  # lazy: avoid a module-load cycle (index imports catalog)

        (root / "catalog").mkdir(parents=True, exist_ok=True)
        (root / "catalog" / "datasets.yaml").write_text(yaml.safe_dump(catalog, sort_keys=False, allow_unicode=True), encoding="utf-8")
        build_index(root, write=True)  # the cross-language download contract, kept in lock-step with the index
    return catalog


def load_catalog(root: str | Path) -> dict[str, Any]:
    """Read the assembled catalog from the selected registry or the bundled snapshot."""
    root = Path(root)
    base = root / "catalog"
    path = base / "datasets.yaml" if base.exists() or root.is_file() else _bundled_catalog_file("datasets.yaml")
    if not path.is_file():
        from nirs4all_datasets.index import load_index

        try:
            index = load_index(root)
        except FileNotFoundError:
            return {"schema_version": SCHEMA_VERSION, "n_datasets": 0, "datasets": []}
        entries = []
        for item in index["datasets"].values():
            descriptor = item["descriptor"]
            entries.append(catalog_entry(root, DatasetDescriptor(**descriptor)))
        return {"schema_version": SCHEMA_VERSION, "n_datasets": len(entries), "datasets": entries}
    result: dict[str, Any] = yaml.safe_load(path.read_text(encoding="utf-8"))
    return result


def search(root: str | Path, *, modality: str | None = None, tier: str | None = None, domain: str | None = None, spectro_family: str | None = None, has_target: bool | None = None) -> list[dict[str, Any]]:
    """Filter discoverable catalog entries and local cards by their declared properties."""
    entries: list[dict[str, Any]] = load_catalog(root).get("datasets", [])
    from nirs4all_datasets import studies
    from nirs4all_datasets.multimodal import local_cards

    base = Path(root) / "catalog"
    study_file = base / "studies.json"
    if study_file.is_file():
        entries = studies.catalog_entries(entries, json.loads(study_file.read_text(encoding="utf-8"))["studies"])
    elif not base.exists():
        records = studies.search()
        # A custom or partial index must not inherit unrelated provider records.
        if {r["dataset"] for r in records if r["dataset"]} <= {e["id"] for e in entries}:
            entries = studies.catalog_entries(entries, records)
    held = withheld_ids(root, bundled=not base.exists() and not Path(root).is_file())
    entries = [entry for entry in entries if entry["id"] not in held]
    for entry in entries:
        entry.setdefault("modalities", ["spectroscopy"])
    entries.extend(local_cards(root))
    if modality is not None:
        entries = [e for e in entries if modality in e["modalities"]]
    if tier is not None:
        entries = [e for e in entries if e.get("tier") == tier]
    if domain is not None:
        entries = [e for e in entries if e.get("domain") == domain]
    if spectro_family is not None:
        entries = [e for e in entries if e.get("spectro_family") == spectro_family]
    if has_target is not None:
        entries = [e for e in entries if e.get("n_targets") is not None and (e["n_targets"] > 0) == has_target]
    return entries


def _is_current_card(card: dict[str, Any], processing: str | None, metadata: str | None) -> bool:
    integrity = card.get("integrity") or {}
    return processing is not None and integrity.get("processing_hash") == processing and integrity.get("metadata_hash", metadata) == metadata


@lru_cache(maxsize=4)
def _bundled_card_rows(path: Path, _modified_ns: int, _size: int) -> dict[str, dict[str, Any]]:
    """Index packaged catalog rows once per file revision for repeated card reads."""
    data = yaml.safe_load(path.read_text(encoding="utf-8"))
    return {row["id"]: row for row in data["datasets"]}


def _card_qualification(
    root: Path, dataset_id: str, path: Path, card: dict[str, Any], card_sha256: str, *, bundled: bool,
    opened: DatasetDescriptor | None = None,
) -> tuple[dict[str, Any], Tier | None]:
    review = _reviewed_editions(root).get(dataset_id)
    hashes = _qualification_hashes(card)
    reviewed = {"status": "reviewed_historical", **hashes}
    status = "unverified"
    tier = (card.get("identity") or {}).get("tier") or (card.get("governance") or {}).get("tier")
    descriptor_path = root / "catalog" / "datasets" / f"{dataset_id}.yaml"
    if opened is not None or descriptor_path.is_file():
        descriptor_text = descriptor_path.read_text(encoding="utf-8") if descriptor_path.is_file() else ""
        descriptor = opened or DatasetDescriptor(**yaml.safe_load(descriptor_text))
        tier = descriptor.tier
        current = processing_hash(descriptor)
        metadata = metadata_hash(descriptor)
        manifest_path = path.with_name("manifest.json")
        status = "stale"
        if review is not None:
            if _matches_reviewed_edition(
                review, card, descriptor_sha256=sha256_bytes(descriptor_text.encode("utf-8")),
                processing=current, metadata=metadata, manifest_sha256=_text_hash(manifest_path), card_sha256=card_sha256,
            ):
                return {**reviewed, "edition": review}, Tier(tier)
        else:
            manifest = _read_json(manifest_path) or {}
            if _is_current_card(card, current, metadata) and (not manifest or manifest.get("processing_hash") == current):
                status = "current"
    elif bundled:
        # Wheels carry the validated catalog snapshot and review register without the
        # original descriptor YAML or manifests. Bind the actual card to both.
        catalog_path = root / "catalog" / "datasets.yaml"
        if catalog_path.is_file():
            stat = catalog_path.stat()
            row = _bundled_card_rows(catalog_path, stat.st_mtime_ns, stat.st_size).get(dataset_id)
            if row is not None:
                tier = row["tier"]
                status = "stale"
                if row.get("has_card") and not row.get("is_stale"):
                    if review is not None:
                        if (
                            row.get("qualification") == reviewed
                            and row.get("n_samples") == review.get("n_samples")
                            and row.get("processing_hash") == review.get("processing_hash")
                            and row.get("metadata_hash") == review.get("metadata_hash")
                            and all(review.get(key) == value for key, value in _edition_card_binding(card, card_sha256).items())
                        ):
                            return {**reviewed, "edition": review}, Tier(tier)
                    elif "qualification" not in row and _is_current_card(card, row.get("processing_hash"), row.get("metadata_hash")):
                        status = "current"
    return {"status": status, **hashes}, Tier(tier) if tier in (Tier.PUBLIC_ORIGIN, Tier.ANONYMIZED) else None


def get_card(root: str | Path, dataset_id: str) -> dict[str, Any] | None:
    """Return a generated identity card with its qualification status and any verified historical edition."""
    from nirs4all_datasets.multimodal import local_card
    from nirs4all_datasets.qualify.anonymize import public_card
    from nirs4all_datasets.studies import match

    local = local_card(root, dataset_id)
    if local is not None:
        return local
    record = match(dataset_id, root)
    if record:
        if not record["dataset"]:
            return deepcopy(record)
        dataset_id = record["dataset"]
    registry = Path(root)
    path = registry / "datasets" / dataset_id / "card.json"
    bundled = False
    if not path.is_file() and not (registry / "catalog").exists() and Path(dataset_id).name == dataset_id:
        from importlib.metadata import distribution

        checkout = Path(__file__).resolve().parents[2] / "datasets" / dataset_id / "card.json"
        path = checkout if checkout.is_file() else Path(str(distribution("nirs4all-datasets").locate_file(f"datasets/{dataset_id}/card.json")))
        registry = path.parents[2]
        bundled = True
    if not path.is_file():
        return None
    text = path.read_text(encoding="utf-8")
    card: dict[str, Any] = json.loads(text)
    if not card:
        return card
    qualification, tier = _card_qualification(registry, dataset_id, path, card, sha256_bytes(text.encode("utf-8")), bundled=bundled)
    card = public_card(card, tier)
    card["qualification"] = qualification
    # A study record names the title and provider that the anonymized tier withholds.
    if record and tier is not Tier.ANONYMIZED:
        card["study"] = deepcopy(record)
    return card
