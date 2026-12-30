"""Public Pages projections for source rights, study editions and restricted details."""

from __future__ import annotations

import base64

import pytest

from prototype import public_metadata as metadata


@pytest.mark.parametrize(
    ("tier", "access", "review_license", "study_license", "descriptor_license", "allowed"),
    [
        ("public", "direct", "CC-BY-4.0", None, "CC-BY-4.0", True),
        (None, "external", "CC-BY-4.0", "CC-BY-4.0", None, True),
        (None, "external", "CC-BY-4.0", None, None, False),
        (None, "external", "CC-BY-4.0", "CC-BY-NC-4.0", "CC-BY-4.0", False),
        (None, "external", "CC-BY-3.0", "CC-BY-4.0", None, False),
        ("private", "external", "CC-BY-4.0", "CC-BY-4.0", None, False),
        ("public", "private", "CC-BY-4.0", "CC-BY-4.0", None, False),
    ],
)
def test_image_credit_requires_reviewed_and_declared_rights(tier, access, review_license, study_license, descriptor_license, allowed):
    study = {"title": "Original study", "url": "https://example.org/study", "source_license": study_license}
    result = metadata.image_credit(tier, access, review_license, study, {"governance": {"license": descriptor_license}})
    assert result == ({"title": study["title"], "url": study["url"]} if allowed else None)
    if allowed:
        assert metadata.image_credit(tier, access, review_license, {**study, "url": ""}, {"governance": {"license": descriptor_license}}) is None


@pytest.mark.parametrize("kind", ["blocks", "images", "modes"])
def test_display_requires_current_study_digest(kind):
    study = {"id": "S123", "title": "Source study", "url": "https://example.org/study/1"}
    display = {kind: [], "study": metadata.digest(study)}
    assert metadata.apply_display("S123", {}, display, study) == []
    with pytest.raises(ValueError, match="new study edition"):
        metadata.apply_display("S123", {}, display, {**study, "url": "https://example.org/study/2"})


def test_preview_is_renamed_and_copied_only_when_digest_matches(tmp_path, monkeypatch):
    # Synthetic 1x1 8-bit grayscale-alpha PNG.
    png = base64.b64decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+jf5sAAAAASUVORK5CYII=")
    review = tmp_path / "review"
    release = tmp_path / "release"
    out = tmp_path / "public"
    review.mkdir()
    out.mkdir()
    image_dir = release / "images"
    image_dir.mkdir(parents=True)
    name = "S123-scene-0-0.png"
    (review / name).write_bytes(png)
    detail = {
        "visualSources": [{"source_id": "unpublished-file-id"}],
        "images": {"unpublished-file-id": {"composite": f"data/{name}", "planes": [], "study": "private-binding"}},
    }
    assets = {}
    display = metadata.select_images(review, "S123", detail, assets)
    assert display["images"] == {"Block 1": {"composite": f"data/{name}", "planes": []}}
    assert assets == {name: png}
    (image_dir / name).write_bytes(assets[name])
    monkeypatch.setattr(metadata, "META", release)
    assert metadata.copy_images("S123", display, out) == display["images"]
    assert (out / name).read_bytes() == png
    (image_dir / name).write_bytes(png + b"changed")
    with pytest.raises(ValueError, match="SHA-256"):
        metadata.copy_images("S123", display, out)


def test_private_pca_only_retains_reviewed_multi_observation_cells():
    scores = {
        "explained_variance_ratio": [0.8, 0.1],
        "points": [{"x": 1, "y": 2, "count": 1}, {"x": 2, "y": 3, "count": 3}],
        "projected": 4,
        "grid": 32,
    }
    external = metadata.public_statistics({"score_plot": scores}, "private", "external")["score_plot"]
    assert external["points"] == [{"x": 2, "y": 3, "count": 3}]
    native = {"explained_variance_ratio": [0.8, 0.1], "points": [{"x": 1, "y": 2}]}
    assert metadata.public_statistics({"score_plot": native}, "private", "external") == {"score_plot": {"explained_variance_ratio": [0.8, 0.1]}}
    assert metadata.public_statistics({"score_plot": scores}, "public", "direct")["score_plot"] == scores


def test_restricted_card_preserves_sources_and_aggregate_counts():
    card = {
        "alignment": {"n_observations_total": 3, "identity": {"sample_ids": ["one", "two"]}},
        "curation": {"source_values": ["one"]},
        "sources": [{"source_id": "X", "spectral": {
            "curve": {"axis": [800], "median": [0.1], "observations": [[0.08], [0.1], [0.12]]},
            "score_plot": {"points": [{"x": 1, "y": 2, "count": 3}], "projected": 3, "grid": 32, "explained_variance_ratio": [0.9]},
        }}],
        "variables": [{"name": "group", "stats": {"n_classes": 2, "top_classes": [{"name": "one"}]}}],
    }
    descriptor = {"ids": {"sample_id": "leaf"}, "variables": [{"name": "group", "classes": ["one", "two"]}]}
    metadata.project_card(card, "private", "private")
    metadata.project_descriptor(descriptor, "private")
    assert card["alignment"] == {"n_observations_total": 3}
    assert "curation" not in card
    assert card["variables"] == [{"name": "group", "stats": {"n_classes": 2}}]
    assert card["sources"] == [{
        "source_id": "X", "spectral": {"curve": {"axis": [800], "median": [0.1]}, "score_plot": {"explained_variance_ratio": [0.9]}},
    }]
    assert descriptor == {"variables": [{"name": "group"}]}
