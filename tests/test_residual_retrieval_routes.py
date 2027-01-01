"""Focused guards for residual public-source raw retrieval routes."""
from __future__ import annotations

from pathlib import Path

import yaml

from nirs4all_datasets.index import _retrieval
from nirs4all_datasets.schema import DatasetDescriptor, RetrievalMethod, RetrievalProvider, RetrievalStatus

ROOT = Path(__file__).resolve().parents[1]


def _descriptor(dataset_id: str) -> DatasetDescriptor:
    path = ROOT / "catalog" / "datasets" / f"{dataset_id}.yaml"
    return DatasetDescriptor(**(yaml.safe_load(path.read_text(encoding="utf-8")) or {}))


def test_openspecy_raw_routes_are_machine_retrievable() -> None:
    for dataset_id, modality in [("openspecy_ftir", "FTIR"), ("openspecy_raman", "RAMAN")]:
        descriptor = _descriptor(dataset_id)
        route = descriptor.retrieval.routes[0]
        resource = route.resources[0]

        assert descriptor.retrieval.status is RetrievalStatus.RAW_REPRODUCIBLE
        assert descriptor.retrieval.public_retrievable is True
        assert descriptor.retrieval.blockers == []
        assert route.method is RetrievalMethod.RAW_RETRIEVE
        assert route.provider is RetrievalProvider.URL
        assert route.redistribution_allowed is False
        assert route.canonicalization is not None
        assert route.canonicalization.engine.value == "nirs4all_formats"
        assert route.canonicalization.delegate == "source_to_standard.py"
        assert modality in (route.canonicalization.notes or "")
        assert resource.file_name == "nobaseline.rds"
        assert resource.format.value == "openspecy_rds"
        assert resource.selector.value == "https://d2jrxerjcsjhs7.cloudfront.net/nobaseline.rds"
        assert resource.sha256 == "aa6d66a3cf2a977a5349ed5398d8025df80003fb1d7356ff4aca9f7ebc529cdf"
        assert resource.size == 25865439


def test_pnnl_quant_ir_declares_the_selected_jcamp_sources() -> None:
    descriptor = _descriptor("pnnl_quant_ir")
    route = descriptor.retrieval.routes[0]

    assert descriptor.retrieval.status is RetrievalStatus.RAW_REPRODUCIBLE
    assert descriptor.retrieval.public_retrievable is True
    assert descriptor.retrieval.public_redistributable is False
    assert descriptor.retrieval.blockers == []
    assert route.method is RetrievalMethod.RAW_RETRIEVE
    assert route.provider is RetrievalProvider.URL
    assert route.redistribution_allowed is False
    assert route.max_total_bytes == 5_000_000
    assert route.canonicalization is not None
    assert route.canonicalization.engine.value == "nirs4all_formats"
    assert route.canonicalization.delegate == "source_to_standard.py"

    resources = route.resources
    assert len(resources) == 20
    assert resources[0].file_name == "001_74_85_1_quant_ir.jdx"
    assert resources[0].selector.value == "https://webbook.nist.gov/cgi/cbook.cgi?JCAMP=C74851&Index=1&Type=IR"
    assert resources[0].sha256 == "99a38318e014ed08e19bd365f2d02744697ba6543c5d44e0695bd854cba78b26"
    assert resources[0].size == 31267
    assert resources[-1].file_name == "020_7446_09_5_quant_ir.jdx"
    assert resources[-1].selector.value == "https://webbook.nist.gov/cgi/cbook.cgi?JCAMP=C7446095&Index=2&Type=IR"
    assert resources[-1].sha256 == "b6bb057031fd45549c3912ade1c36a42fc703d6271bb6d08883549efd8c298b6"
    assert resources[-1].size == 30600


def test_embedded_raw_manifest_routes_do_not_require_nirs_db(tmp_path: Path) -> None:
    dataset_id = "ecosis_spectral_characterization_of_multiple_corn_varieties_we_reflectance_nirs"
    descriptor = _descriptor(dataset_id)
    source_manifest = ROOT / "datasets" / dataset_id / "raw" / "raw_manifest.csv"
    target_manifest = tmp_path / "datasets" / dataset_id / "raw" / "raw_manifest.csv"
    target_manifest.parent.mkdir(parents=True)
    target_manifest.write_bytes(source_manifest.read_bytes())

    retrieval = _retrieval(tmp_path, descriptor)

    assert retrieval["status"] == "raw_reproducible"
    assert retrieval["routes"][0]["id"] == "nirs_db_raw_manifest"
    assert retrieval["routes"][0]["resources"]


def test_published_manifests_do_not_reveal_workstation_paths() -> None:
    """Only origin URLs and portable filenames belong in the tracked resource inventory."""
    import csv
    import re
    import subprocess

    local_path = re.compile(r"^(?:[A-Za-z]:[\\/]|/(?:home|mnt|Users|media|tmp)/|\\\\)")
    if not (ROOT / ".git").exists():
        import pytest

        pytest.skip("Requires the tracked file inventory")
    tracked = subprocess.check_output(["git", "ls-files", "-z", "datasets/*/raw/raw_manifest.csv"], cwd=ROOT)
    for name in tracked.decode().split("\0"):
        path = ROOT / name
        if path.is_file():
            with path.open(encoding="utf-8-sig", newline="") as stream:
                for row_no, row in enumerate(csv.reader(stream, delimiter=";"), 1):
                    if any(local_path.match(value.strip()) for value in row):
                        raise AssertionError(f"Local path in {path.parent.parent.name} raw manifest row {row_no}")
