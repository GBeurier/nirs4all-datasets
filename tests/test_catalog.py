"""Tests for catalog assembly and querying (schema 2.0).

Hermetic: a temp registry is built from synthetic v2.0 leaves via the real
bootstrap -> organize -> qualify pipeline, so every dataset has a real schema-2.0
descriptor YAML under ``catalog/datasets/<id>.yaml`` plus a real ``card.json`` +
``manifest.json``. No network. The fleet is three datasets:

* ``wheat`` — multi-source (X1+X2), public tier, one numeric target, native split.
* ``barley`` — single-source, provider terms, one numeric target.
* ``soil`` — single-source, provider terms, metadata-only (no declared target).
"""
from __future__ import annotations

import hashlib
import json
from pathlib import Path
from typing import Any

import pytest
import yaml
from conftest import make_v2_leaf  # the shared synthetic-leaf factory

from nirs4all_datasets.bootstrap import build_descriptor_from_card
from nirs4all_datasets.catalog import (
    bank_summary,
    build_catalog,
    catalog_entry,
    get_card,
    load_catalog,
    search,
)
from nirs4all_datasets.manifest import metadata_hash, processing_hash
from nirs4all_datasets.organize import organize
from nirs4all_datasets.qualify.profile import qualify
from nirs4all_datasets.schema import DatasetDescriptor, Tier

# The documented per-dataset index entry contract (catalog_entry output).
_ENTRY_KEYS = {
    "id", "name", "domain", "tier", "license", "content_version", "schema_protocol",
    "spectro_family", "modalities", "n_sources", "source_ids", "n_features_total",
    "alignment_level", "n_targets", "targets", "task", "signal_types", "profile_scores", "n_metadata", "has_split", "splits",
    "n_samples", "doi", "retrieval_status", "retrieval_public_retrievable", "retrieval_public_redistributable", "retrieval_canonical_hosted", "retrieval_route_count", "origin_kinds", "origin_access", "n_publications",
    "card_protocol", "content_hash", "processing_hash", "metadata_hash", "has_card", "has_manifest",
    "is_stale", "publishable",
    "n_curated_metadata", "n_curated_targets", "curated_metadata", "curated_targets", "identity_status", "technical_repetitions",
}


def _author(root: Path, name: str, **leaf_kwargs: Any) -> DatasetDescriptor:
    """Build one real dataset (descriptor YAML + canonical + card + manifest) under ``root``.

    Writes a synthetic v2.0 leaf, authors a schema-2.0 descriptor from its card, persists the
    descriptor to ``catalog/datasets/<id>.yaml``, then organizes (canonical + manifest) and
    qualifies (card.json) under ``datasets/<id>/`` — i.e. the on-disk layout the catalog reads.
    """
    leaf = make_v2_leaf(root / "src" / name, **leaf_kwargs)
    descriptor, _ = build_descriptor_from_card(leaf)

    desc_dir = root / "catalog" / "datasets"
    desc_dir.mkdir(parents=True, exist_ok=True)
    (desc_dir / f"{descriptor.id}.yaml").write_text(
        yaml.safe_dump(descriptor.model_dump(mode="json", exclude_none=True), sort_keys=False), encoding="utf-8"
    )

    organize(leaf, descriptor, root / "datasets")
    qualify(root / "datasets" / descriptor.id, descriptor, compute_assets=False, compute_pca=False)
    return descriptor


@pytest.fixture
def fleet(tmp_path: Path) -> tuple[Path, dict[str, DatasetDescriptor]]:
    """A temp registry with three real datasets: a multi-source public one, one under provider terms, and a
    metadata-only one. Returns ``(root, {id: descriptor})``."""
    descriptors = {
        "wheat": _author(
            tmp_path, "wheat",
            blocks=("X1", "X2"), sample_of={"o1": "s1", "o2": "s2"},
            targets={"protein": "numeric"}, split={"o1": "calibration", "o2": "test"}, public=True,
        ),
        "barley": _author(
            tmp_path, "barley",
            sample_of={"o1": "s1", "o2": "s2"}, targets={"moisture": "numeric"},
        ),
        "soil": _author(tmp_path, "soil", targets={}),
    }
    return tmp_path, descriptors


# =============================================================================
# catalog_entry — per-dataset index entry
# =============================================================================
def test_catalog_entry_documented_keys_and_values(fleet: tuple[Path, dict[str, DatasetDescriptor]]) -> None:
    root, descriptors = fleet
    entry = catalog_entry(root, descriptors["wheat"])

    # exactly the documented key set.
    assert set(entry) == _ENTRY_KEYS

    # values derived from the descriptor.
    assert entry["id"] == "wheat"
    assert entry["tier"] == "public"
    assert entry["n_sources"] == 2
    assert entry["source_ids"] == ["X1", "X2"]
    assert entry["spectro_family"] == "NIR"
    assert entry["modalities"] == ["NIR"]
    assert entry["n_targets"] == 1
    assert entry["targets"] == ["protein"]
    assert entry["task"] == "regression"  # numeric target -> regression
    assert entry["signal_types"] == []  # no fresh card in this fixture
    assert entry["profile_scores"] is not None
    assert entry["content_version"] == "1.0.0"
    assert entry["alignment_level"] == "sample"
    assert entry["has_split"] is True
    assert entry["splits"] == ["original"]
    assert entry["license"] == "CC-BY-4.0"
    assert entry["origin_kinds"] == ["zenodo"]
    assert entry["origin_access"] == ["open"]
    assert entry["n_features_total"] == 4  # 2 sources x 2 spectral variables

    # values from the fresh card / manifest.
    assert entry["n_samples"] == 2
    assert entry["has_card"] is True
    assert entry["has_manifest"] is True
    assert entry["is_stale"] is False
    assert entry["content_hash"]
    assert entry["card_protocol"]
    assert entry["processing_hash"] == processing_hash(descriptors["wheat"])
    assert entry["publishable"] is True


def test_catalog_entry_metadata_only(fleet: tuple[Path, dict[str, DatasetDescriptor]]) -> None:
    root, descriptors = fleet
    entry = catalog_entry(root, descriptors["soil"])
    assert entry["n_targets"] == 0
    assert entry["targets"] == []
    assert entry["tier"] == "public_origin"
    assert entry["has_card"] is True
    assert entry["is_stale"] is False
    assert entry["publishable"] is False
    assert entry["retrieval_public_retrievable"] is True
    assert entry["retrieval_public_redistributable"] is False


def test_provider_tier_projects_historical_card_without_rewriting_it(fleet: tuple[Path, dict[str, DatasetDescriptor]]) -> None:
    root, _ = fleet
    path = root / "datasets" / "barley" / "card.json"
    card = json.loads(path.read_text())
    card["identity"]["tier"] = card["governance"]["tier"] = "private"
    path.write_text(json.dumps(card))
    displayed = get_card(root, "barley")
    assert displayed is not None
    assert displayed["identity"]["tier"] == displayed["governance"]["tier"] == "public_origin"
    assert displayed["integrity"] == card["integrity"]
    assert json.loads(path.read_text()) == card


def test_catalog_entry_health_passthrough(fleet: tuple[Path, dict[str, DatasetDescriptor]]) -> None:
    root, descriptors = fleet
    health = {"alive": True, "degraded": False, "origins": []}
    entry = catalog_entry(root, descriptors["wheat"], health=health)
    assert entry["health"] == health
    # omitted when not supplied.
    assert "health" not in catalog_entry(root, descriptors["wheat"])


# =============================================================================
# staleness
# =============================================================================
def test_metadata_edit_flags_stale_but_keeps_stats(fleet: tuple[Path, dict[str, DatasetDescriptor]]) -> None:
    # Editing keywords changes metadata_hash but NOT processing_hash, so the card's canonical-derived
    # stats stay trusted while the entry is flagged stale (the card no longer reflects the descriptor's
    # displayed metadata).
    root, descriptors = fleet
    wheat = descriptors["wheat"]
    edited = wheat.model_copy(update={"keywords": ["nir", "edited", "drift"]})

    assert processing_hash(edited) == processing_hash(wheat)
    assert metadata_hash(edited) != metadata_hash(wheat)

    entry = catalog_entry(root, edited)
    assert entry["is_stale"] is True
    assert entry["n_samples"] == 2  # processing_hash still matches -> stats not discarded


def test_processing_edit_drops_stale_stats(fleet: tuple[Path, dict[str, DatasetDescriptor]]) -> None:
    # Bumping the content version changes processing_hash, so the card is wholly stale and its
    # canonical-derived enrichment is dropped (n_samples falls back to the descriptor, which has none).
    root, descriptors = fleet
    wheat = descriptors["wheat"]
    bumped = wheat.model_copy(update={"versions": wheat.versions.model_copy(update={"content": "2.0.0"})})

    assert processing_hash(bumped) != processing_hash(wheat)

    entry = catalog_entry(root, bumped)
    assert entry["is_stale"] is True
    assert entry["n_samples"] is None
    assert entry["content_hash"] is None
    assert entry["card_protocol"] is None


def test_reviewed_count_is_bound_to_one_descriptor_card_and_manifest(
    fleet: tuple[Path, dict[str, DatasetDescriptor]], monkeypatch: pytest.MonkeyPatch,
) -> None:
    from typer.testing import CliRunner

    from nirs4all_datasets import card as dataset_card
    from nirs4all_datasets import catalog as catalog_module
    from nirs4all_datasets.cli import app

    root, descriptors = fleet
    wheat = descriptors["wheat"]
    descriptor_path = root / "catalog/datasets/wheat.yaml"
    card_path = root / "datasets/wheat/card.json"
    manifest_path = root / "datasets/wheat/manifest.json"
    original = json.loads(card_path.read_text(encoding="utf-8"))
    data = yaml.safe_load(descriptor_path.read_text(encoding="utf-8"))
    data["variables"][0]["unit"] = "g/kg"
    descriptor_path.write_text(yaml.safe_dump(data), encoding="utf-8")
    revision = DatasetDescriptor(**data)

    def digest(path: Path) -> str:
        return hashlib.sha256(path.read_text(encoding="utf-8").encode("utf-8")).hexdigest()

    record = {
        "descriptor_sha256": digest(descriptor_path),
        "processing_hash": processing_hash(revision),
        "metadata_hash": metadata_hash(revision),
        "card_sha256": digest(card_path),
        "manifest_sha256": digest(manifest_path),
        "qualification_processing_hash": processing_hash(wheat),
        "qualification_metadata_hash": metadata_hash(wheat),
        "n_samples": 2,
    }
    assert catalog_entry(root, revision)["is_stale"]
    (root / "catalog/reviewed-editions.json").write_text(json.dumps({"wheat": record}), encoding="utf-8")
    entry = catalog_entry(root, revision)
    assert entry == next(row for row in build_catalog(root, write=False)["datasets"] if row["id"] == "wheat")
    assert not entry["is_stale"] and entry["n_samples"] == 2
    assert entry["processing_hash"] != entry["qualification"]["processing_hash"] == processing_hash(wheat)
    assert entry["qualification"]["status"] == "reviewed_historical"
    assert entry["profile_scores"] is None and entry["content_hash"] is None and "curated_targets" not in entry
    expected_qualification = {**entry["qualification"], "edition": record}
    card = dataset_card("wheat", root=root)
    assert card == {**original, "qualification": expected_qualification}
    result = CliRunner().invoke(app, ["card", "wheat", "--root", str(root)])
    assert result.exit_code == 0, result.output
    assert json.loads(result.output) == card

    # A wheel ships the approved catalog, review register and card but no descriptor YAML or manifest.
    bundle = root / "wheel"
    (bundle / "catalog").mkdir(parents=True)
    (bundle / "catalog/datasets.yaml").write_text(yaml.safe_dump({"datasets": [entry]}), encoding="utf-8")
    (bundle / "catalog/reviewed-editions.json").write_text(json.dumps({"wheat": record}), encoding="utf-8")
    bundled_card = bundle / "datasets/wheat/card.json"
    bundled_card.parent.mkdir(parents=True)
    bundled_card.write_bytes(card_path.read_bytes())
    monkeypatch.setattr(catalog_module, "__file__", str(bundle / "src/nirs4all_datasets/catalog.py"))
    outside = root / "outside"
    assert dataset_card("wheat", root=outside) == card
    bundled_card.write_text(json.dumps({**original, "name": "replacement"}), encoding="utf-8")
    changed = dataset_card("wheat", root=outside)
    assert changed is not None
    assert changed["qualification"]["status"] == "stale"
    assert "edition" not in changed["qualification"]

    assert catalog_entry(root, revision.model_copy(update={"keywords": ["edited"]}))["is_stale"]
    revision.variables[0].unit = "mg/kg"
    assert catalog_entry(root, revision)["is_stale"]
    revision.variables[0].unit = "g/kg"
    original["alignment"]["n_samples"] = 42
    card_bytes = card_path.read_bytes()
    card_path.write_text(json.dumps(original), encoding="utf-8")
    assert catalog_entry(root, revision)["n_samples"] is None
    stale = dataset_card("wheat", root=root)
    assert stale is not None
    assert stale["qualification"]["status"] == "stale"
    assert "edition" not in stale["qualification"]
    card_path.write_bytes(card_bytes)
    manifest_path.unlink()
    assert catalog_entry(root, revision)["is_stale"]
    descriptor_path.unlink()
    unverified = dataset_card("wheat", root=root)
    assert unverified is not None
    assert unverified["qualification"]["status"] == "unverified"
    assert "edition" not in unverified["qualification"]


# =============================================================================
# bank_summary — whole-bank aggregation
# =============================================================================
def test_bank_summary_aggregates(fleet: tuple[Path, dict[str, DatasetDescriptor]]) -> None:
    root, descriptors = fleet
    entries = [catalog_entry(root, d) for d in descriptors.values()]
    summary = bank_summary(entries)

    assert summary["n_datasets"] == 3
    assert summary["by_tier"] == {"public_origin": 2, "public": 1}
    assert summary["by_retrieval_status"] == {"raw_reproducible": 3}
    assert summary["n_multi_source"] == 1  # only wheat (X1+X2)
    assert summary["n_with_targets"] == 2  # wheat + barley
    assert summary["n_metadata_only"] == 1  # soil
    assert summary["n_with_split"] == 1  # wheat
    assert summary["by_spectro_family"] == {"NIR": 3}
    assert summary["by_domain"] == {"barley": 1, "soil": 1, "wheat": 1}
    assert summary["license_mix"]["CC-BY-4.0"] == 1
    assert summary["total_sources"] == 4  # 2 + 1 + 1

    # Soil has only observation IDs: it cannot establish physical sample counts.
    assert summary["samples"] == {"min": 2, "median": 2, "max": 2, "total": 4}
    assert summary["n_unknown_sample_identity"] == 1


def test_bank_summary_empty() -> None:
    summary = bank_summary([])
    assert summary["n_datasets"] == 0
    assert summary["samples"] is None
    assert summary["by_tier"] == {}


# =============================================================================
# build_catalog + load_catalog + search + get_card
# =============================================================================
def test_build_catalog_writes_index(fleet: tuple[Path, dict[str, DatasetDescriptor]]) -> None:
    root, _ = fleet
    catalog = build_catalog(root)

    assert catalog["schema_version"] == "2.0"
    assert catalog["n_datasets"] == 3
    assert "summary" in catalog
    assert {e["id"] for e in catalog["datasets"]} == {"wheat", "barley", "soil"}
    assert (root / "catalog" / "datasets.yaml").exists()

    # round-trips through the written index.
    loaded = load_catalog(root)
    assert len(loaded["datasets"]) == 3
    assert loaded["summary"]["n_datasets"] == 3


def test_build_catalog_counts_primary_domains(fleet: tuple[Path, dict[str, DatasetDescriptor]]) -> None:
    root, _ = fleet
    mapping = {
        "domains": ["Agriculture", "Soil science"],
        "datasets": {
            "wheat": {"primary": "Agriculture", "secondary": ["Soil science"], "evidence": "name"},
            "barley": {"primary": "Agriculture", "evidence": "name"},
            "soil": {"primary": "Soil science", "evidence": "name"},
        },
    }
    (root / "catalog" / "application_domains.yaml").write_text(yaml.safe_dump(mapping), encoding="utf-8")
    catalog = build_catalog(root, write=False)
    assert catalog["summary"]["by_application_domain"] == {"Agriculture": 2, "Soil science": 1}  # secondary domains are not counted
    assert {e["id"]: e["application_domain"] for e in catalog["datasets"]} == {"wheat": "Agriculture", "barley": "Agriculture", "soil": "Soil science"}


def test_build_catalog_no_write(fleet: tuple[Path, dict[str, DatasetDescriptor]]) -> None:
    root, _ = fleet
    (root / "catalog" / "datasets.yaml").unlink(missing_ok=True)
    catalog = build_catalog(root, write=False)
    assert catalog["n_datasets"] == 3
    assert not (root / "catalog" / "datasets.yaml").exists()


def test_search_filters(fleet: tuple[Path, dict[str, DatasetDescriptor]]) -> None:
    root, _ = fleet
    build_catalog(root)

    assert {e["id"] for e in search(root)} == {"wheat", "barley", "soil"}
    assert {e["id"] for e in search(root, tier="public")} == {"wheat"}
    assert {e["id"] for e in search(root, tier="public_origin")} == {"barley", "soil"}
    assert {e["id"] for e in search(root, domain="wheat")} == {"wheat"}
    assert {e["id"] for e in search(root, spectro_family="NIR")} == {"wheat", "barley", "soil"}
    assert search(root, spectro_family="MIR") == []
    assert {e["id"] for e in search(root, has_target=True)} == {"wheat", "barley"}
    assert {e["id"] for e in search(root, has_target=False)} == {"soil"}
    # combined filters intersect.
    assert {e["id"] for e in search(root, tier="public_origin", has_target=True)} == {"barley"}


def test_search_uses_bundled_snapshot_and_preserves_partial_index(
    fleet: tuple[Path, dict[str, DatasetDescriptor]], tmp_path: Path, monkeypatch: pytest.MonkeyPatch,
) -> None:
    from nirs4all_datasets import catalog as catalog_module
    from nirs4all_datasets.site.model import load_catalog as load_site_catalog

    root, _ = fleet
    build_catalog(root)
    (root / "catalog" / "withheld.yaml").write_text("- barley\n", encoding="utf-8")
    monkeypatch.setattr(catalog_module, "_bundled_catalog_file", lambda name: root / "catalog" / name)
    unrelated = tmp_path / "outside-registry"
    unrelated.mkdir()
    entries = {entry["id"]: entry for entry in search(unrelated)}
    assert entries.keys() == {"wheat", "soil"}
    assert entries["wheat"]["has_card"] is True
    assert entries["wheat"]["n_samples"] == 2
    assert load_catalog(root)["n_datasets"] == 3
    assert {entry["id"] for entry in search(root)} == {"wheat", "soil"}
    site_catalog = load_site_catalog(root)
    assert {view.id for view in site_catalog.datasets} == {"wheat", "soil"}
    assert site_catalog.summary["n_datasets"] == 2

    custom = unrelated / "custom"
    (custom / "catalog").mkdir(parents=True)
    index = json.loads((root / "catalog" / "index.json").read_text(encoding="utf-8"))
    index["datasets"] = {"barley": index["datasets"]["barley"]}
    (custom / "catalog" / "index.json").write_text(json.dumps(index), encoding="utf-8")
    assert [entry["id"] for entry in search(custom)] == ["barley"]

    local = unrelated / "multimodal" / "barley"
    local.mkdir(parents=True)
    (local / "card.json").write_text(json.dumps({"id": "barley", "tier": "private"}), encoding="utf-8")
    assert {entry["id"] for entry in search(unrelated)} == {"wheat", "soil", "barley"}


def test_get_card(fleet: tuple[Path, dict[str, DatasetDescriptor]]) -> None:
    root, _ = fleet
    card = get_card(root, "wheat")
    assert card is not None
    assert card["identity"]["id"] == "wheat"
    assert card["alignment"]["n_samples"] == 2
    assert card["qualification"]["status"] == "current"
    assert "edition" not in card["qualification"]
    assert get_card(root, "missing") is None


def test_get_card_masks_anonymized_tier_and_withholds_study(
    fleet: tuple[Path, dict[str, DatasetDescriptor]], monkeypatch: pytest.MonkeyPatch,
) -> None:
    from nirs4all_datasets import studies

    root, descriptors = fleet
    monkeypatch.setattr(studies, "match", lambda name, _root: {"id": "S9999", "dataset": name, "title": "Identifying title"})
    provider = get_card(root, "barley")
    assert provider is not None and provider["study"]["id"] == "S9999"

    anonymized = descriptors["barley"].model_copy(update={"tier": Tier.ANONYMIZED})
    (root / "catalog/datasets/barley.yaml").write_text(
        yaml.safe_dump(anonymized.model_dump(mode="json", exclude_none=True), sort_keys=False), encoding="utf-8"
    )
    # The card on disk still holds the full provider content.
    masked = get_card(root, "barley")
    assert masked is not None
    assert masked["qualification"]["status"] == "stale"
    assert all(variable["name"].startswith("var_") for variable in masked["variables"])
    assert "study" not in masked

    qualify(root / "datasets/barley", anonymized, compute_assets=False, compute_pca=False)
    written = json.loads((root / "datasets/barley/card.json").read_text(encoding="utf-8"))
    current = get_card(root, "barley")
    assert current is not None
    assert current["qualification"]["status"] == "current"
    assert written["curation"]["view_counts"]
    assert current["curation"] == written["curation"]
    assert "study" not in current
    from nirs4all_datasets.dataset import NirsDataset

    opened = NirsDataset(root / "datasets/barley", anonymized).card()
    assert opened is not None
    assert opened["qualification"] == current["qualification"]
    assert opened["curation"] == written["curation"]


def test_card_pending_coverage_reads_public_descriptor_without_index_schema_change(fleet):
    from nirs4all_datasets.catalog import build_catalog
    from nirs4all_datasets.schema import AxisUnit
    from nirs4all_datasets.site.model import load_catalog
    from nirs4all_datasets.site.pages import _coverage_category

    root, descriptors = fleet
    (root / "datasets/wheat/card.json").unlink()
    descriptor = descriptors["wheat"]
    descriptor.sources[0].axis_unit = AxisUnit.WAVELENGTH
    descriptor.sources[0].axis_min = 900
    descriptor.sources[0].axis_max = 1700
    from nirs4all_datasets.bootstrap import _write_descriptor
    _write_descriptor(descriptor, root / "catalog/datasets/wheat.yaml")
    catalog = build_catalog(root)
    assert all("sources" not in entry for entry in catalog["datasets"])
    view = next(view for view in load_catalog(root).datasets if view.id == "wheat")
    assert view.card is None
    assert _coverage_category(view) == "NIR"
