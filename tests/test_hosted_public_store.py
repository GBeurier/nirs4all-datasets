"""Source-only author coverage for explicit independent public payload storage.

All payloads are synthetic; run with the cohort's external /var/tmp basetemp.
"""
from __future__ import annotations

import copy
import hashlib
import json
import os
import shutil
from concurrent.futures import ThreadPoolExecutor
from types import SimpleNamespace

import pytest

from nirs4all_datasets.private_store import PrivateStore, PrivateStoreError, StoreContext
from nirs4all_datasets.public_protocol import PUBLIC_ASSURANCE, PUBLIC_SCHEMA, PublicDatasetError, public_record_sha256, validate_public_record
from nirs4all_datasets.public_store import PublicDatasetStore

A = StoreContext("publisher-a", "operator-a")
B = StoreContext("publisher-b", "operator-b")
PAYLOAD = b"Synthetic public release bytes\x00\xff\n"
DIGEST = hashlib.sha256(PAYLOAD).hexdigest()


def descriptor(version="1.0.0"):
    return {
        "id": "synthetic_public", "name": "Synthetic public payload", "description": "Synthetic opaque test content",
        "tier": "private", "versions": {"content": version}, "sources": [{"source_id": "X"}],
        "provenance": {"contributor": "Synthetic publisher"}, "governance": {"license": "NOASSERTION"},
        "reproducibility": {"io_profile": "asserted_profile", "payload_path": "payload/cohort.bin"},
    }


def release(value):
    result = copy.deepcopy(value)
    result["tier"] = "public"
    result["governance"] = {
        "license": "CC0-1.0", "redistribution_rights": "Publisher asserts all listed files may be redistributed",
        "consent_ethics_status": "Synthetic test data", "anonymization_status": "Synthetic, no personal data",
        "permitted_use": "Any use", "owner_steward": "Synthetic publisher", "access_policy": "Public anonymous downloads",
    }
    return result


def commit(source, context=A, value=None, payload=PAYLOAD, files=None):
    value = copy.deepcopy(value if value is not None else descriptor())
    digest = hashlib.sha256(payload).hexdigest()
    files = copy.deepcopy(files if files is not None else [{"path": "payload/cohort.bin", "sha256": digest, "size": len(payload), "byte_source": "user_provided"}])
    pending = source.begin(context, {"descriptor": value, "files": files})
    if pending["status"] == "pending":
        for sha256 in {file["sha256"] for file in files}:
            source.put_file(context, pending["submission_id"], sha256, [payload[:3], payload[3:]])
        return source.commit(context, pending["submission_id"])["record"]
    return pending["record"]


@pytest.fixture
def cohort(tmp_path):
    source = PrivateStore(tmp_path / "private-content")
    public = PublicDatasetStore(tmp_path / "public-content")
    record = commit(source)
    return source, public, record, release(record["descriptor"])


def refuses(code, callback, status=None):
    with pytest.raises(PublicDatasetError) as error:
        callback()
    assert error.value.code == code
    assert str(error.value) == code
    if status is not None:
        assert error.value.status == status


def publish(cohort):
    source, public, record, released = cohort
    return public.publish(source, A, record["record_id"], released, public_release=True)["publication"]


def test_read_and_preview_create_no_public_state(cohort):
    source, public, record, released = cohort
    assert not public.root.exists()
    assert public.list() == {"items": [], "next_cursor": None}
    assert public.list_owned(A) == {"items": [], "next_cursor": None}
    refuses("not_found", lambda: public.get("0" * 32), 404)
    preview = public.preview(source, A, record["record_id"], released)
    assert set(preview) == {"record_id", "descriptor", "files", "assurance"}
    assert preview["descriptor"] == released
    assert preview["files"] == [{"path": "payload/cohort.bin", "sha256": DIGEST, "size": len(PAYLOAD)}]
    assert preview["record_id"] != record["record_id"]
    assert preview["assurance"] == PUBLIC_ASSURANCE
    assert not public.root.exists()
    assert source.get_record(A, record["record_id"])["descriptor"]["tier"] == "private"


@pytest.mark.parametrize("consent", [False, None, 0, 1, "true"])
def test_whole_payload_consent_is_exact_and_precedes_any_write(cohort, consent):
    source, public, record, released = cohort
    refuses("public_release_required", lambda: public.publish(source, A, record["record_id"], released, public_release=consent))
    assert not public.root.exists()


@pytest.mark.parametrize("change,code", [
    (lambda value: value.update(tier="private"), "public_tier_required"),
    (lambda value: value["governance"].update(license="NOASSERTION"), "publication_blocked"),
    (lambda value: value["governance"].pop("redistribution_rights"), "publication_blocked"),
    (lambda value: value.update(name="Changed scientific descriptor"), "release_descriptor_mismatch"),
    (lambda value: value["versions"].update(content="2.0.0"), "release_descriptor_mismatch"),
    (lambda value: value["reproducibility"].update(payload_path="other.bin"), "release_descriptor_mismatch"),
])
def test_release_gates_refuse_before_copy(cohort, change, code):
    source, public, record, released = cohort
    change(released)
    refuses(code, lambda: public.publish(source, A, record["record_id"], released, public_release=True))
    assert not public.root.exists()


def test_version_must_be_explicit_not_injected(tmp_path):
    source, public = PrivateStore(tmp_path / "private"), PublicDatasetStore(tmp_path / "public")
    value = descriptor()
    value.pop("versions")
    record = commit(source, value=value)
    refuses("content_version_required", lambda: public.preview(source, A, record["record_id"], release(value)))
    assert not public.root.exists()


def test_unknown_source_bytes_and_metadata_only_cannot_be_released(tmp_path):
    for index, files in enumerate([[], [{"path": "input.bin", "sha256": DIGEST, "size": len(PAYLOAD), "byte_source": "unknown"}]]):
        source, public = PrivateStore(tmp_path / f"private-{index}"), PublicDatasetStore(tmp_path / f"public-{index}")
        record = commit(source, files=files)
        refuses("files_required" if not files else "byte_source_unsupported", lambda: public.preview(source, A, record["record_id"], release(record["descriptor"])))
        assert not public.root.exists()


def test_private_store_keeps_nonprivate_bytes_guard(tmp_path):
    source = PrivateStore(tmp_path / "private")
    with pytest.raises(PrivateStoreError, match="tier_unsupported_for_bytes"):
        commit(source, value=release(descriptor()))
    assert not source.root.exists()


def test_open_origins_are_assertions_but_closed_origins_block(tmp_path):
    source, public = PrivateStore(tmp_path / "private"), PublicDatasetStore(tmp_path / "public")
    value = descriptor()
    value["origin_sources"] = [{"kind": "zenodo", "locator": "https://example.invalid/asserted", "access": "token", "credential_ref": "synthetic-token-reference"}]
    record = commit(source, value=value)
    refuses("publication_blocked", lambda: public.preview(source, A, record["record_id"], release(value)))
    assert not public.root.exists()


def test_public_copy_is_independent_and_exact(cohort):
    source, public, private_record, released = cohort
    record = publish(cohort)
    assert validate_public_record(record) == record
    assert set(record) == {"schema", "publication_id", "record_id", "descriptor", "files", "assurance"}
    assert record["schema"] == PUBLIC_SCHEMA
    assert record["descriptor"] == released
    assert "byte_source" not in record["files"][0]
    source_blob = source.root / "projects" / hashlib.sha256(A.project_id.encode()).hexdigest() / "blobs" / "sha256" / DIGEST[:2] / DIGEST
    public_blob = public.root / "blobs" / record["publication_id"] / DIGEST
    assert os.stat(source_blob).st_ino != os.stat(public_blob).st_ino
    shutil.rmtree(source.root)
    assert public.get(record["publication_id"]) == record
    with public.open_file(record["publication_id"], DIGEST) as (stream, size):
        assert size == len(PAYLOAD)
        assert stream.read() == PAYLOAD
    assert stream.closed
    # Returned records are copies; callers cannot mutate persisted identity.
    record["descriptor"]["name"] = "Caller mutation"
    assert public.get(record["publication_id"])["descriptor"] == released


def test_identical_publish_is_idempotent_and_concurrent(cohort):
    source, public, record, released = cohort
    def run():
        return public.publish(source, A, record["record_id"], released, public_release=True)
    with ThreadPoolExecutor(max_workers=2) as pool:
        results = list(pool.map(lambda _: run(), range(2)))
    assert sorted(result["status"] for result in results) == ["already_published", "published"]
    assert results[0]["publication"] == results[1]["publication"]
    assert len(public.list()["items"]) == 1


def test_project_bound_release_withdrawal_and_global_conflict(cohort, tmp_path):
    source, public, private_record, released = cohort
    refuses("not_found", lambda: public.preview(source, B, private_record["record_id"], released), 404)
    assert not public.root.exists()
    record = publish(cohort)
    refuses("not_found", lambda: public.withdraw(B, record["publication_id"]), 404)
    other = PrivateStore(tmp_path / "other-private")
    same = commit(other, context=B)
    refuses("publication_conflict", lambda: public.publish(other, B, same["record_id"], released, public_release=True), 409)
    assert public.list_owned(B) == {"items": [], "next_cursor": None}
    assert public.withdraw(A, record["publication_id"]) == {"publication_id": record["publication_id"], "status": "withdrawn"}
    assert public.withdraw(A, record["publication_id"])["status"] == "withdrawn"
    assert public.list()["items"] == []
    assert public.list_owned(A)["items"][0]["status"] == "withdrawn"
    refuses("not_found", lambda: public.get(record["publication_id"]), 404)
    refuses("not_found", lambda: public.resolve("synthetic_public"), 404)
    with pytest.raises(PublicDatasetError, match="not_found"):
        with public.open_file(record["publication_id"], DIGEST):
            pytest.fail("Withdrawn file was opened")
    refuses("publication_conflict", lambda: public.publish(other, B, same["record_id"], released, public_release=True), 409)
    again = public.publish(source, A, private_record["record_id"], released, public_release=True)
    assert again["status"] == "published"
    assert again["publication"] == record


def test_same_owner_cannot_replace_immutable_content(cohort, tmp_path):
    source, public, private_record, released = cohort
    record = publish(cohort)
    other = PrivateStore(tmp_path / "other-private")
    changed = commit(other, payload=b"Different synthetic bytes")
    refuses("publication_conflict", lambda: public.publish(other, A, changed["record_id"], released, public_release=True), 409)
    assert public.get(record["publication_id"]) == record


def test_resolve_requires_agreeing_selectors_and_never_guesses_latest(cohort):
    source, public, private_record, released = cohort
    first = publish(cohort)
    second_private = commit(source, value=descriptor("2.0.0"))
    second = public.publish(source, A, second_private["record_id"], release(second_private["descriptor"]), public_release=True)["publication"]
    refuses("ambiguous_selection", lambda: public.resolve("synthetic_public"), 409)
    assert public.resolve("synthetic_public", version="1.0.0") == first
    assert public.resolve("synthetic_public", record_id=second["record_id"]) == second
    refuses("not_found", lambda: public.resolve("synthetic_public", version="2.0.0", record_id=first["record_id"]), 404)
    refuses("not_found", lambda: public.resolve("different_code", record_id=first["record_id"]), 404)
    refuses("not_found", lambda: public.resolve("synthetic_public", record_id=private_record["record_id"]), 404)
    page = public.list(limit=1)
    assert len(page["items"]) == 1 and page["next_cursor"]
    end = public.list(limit=1, cursor=page["next_cursor"])
    assert len(end["items"]) == 1 and end["next_cursor"] is None
    assert page["items"][0]["publication_id"] != end["items"][0]["publication_id"]
    assert set(page["items"][0]) == {"publication_id", "record_id", "code", "version", "name", "file_count", "size_bytes"}


def test_source_verification_is_once_for_multiple_logical_files(cohort, monkeypatch):
    source, public, _, _ = cohort
    value = descriptor("3.0.0")
    files = [{"path": path, "sha256": DIGEST, "size": len(PAYLOAD), "byte_source": "user_provided"} for path in ["payload/a.bin", "payload/b.bin"]]
    record = commit(source, value=value, files=files)
    original = source.get_record
    calls = []
    def tracked(*args, **kwargs):
        calls.append(args)
        return original(*args, **kwargs)
    monkeypatch.setattr(source, "get_record", tracked)
    result = public.publish(source, A, record["record_id"], release(value), public_release=True)["publication"]
    assert len(calls) == 1
    assert len(result["files"]) == 2
    assert len(list((public.root / "blobs" / result["publication_id"]).iterdir())) == 1


def test_corrupt_source_refuses_before_public_writes(cohort):
    source, public, record, released = cohort
    blob = next((source.root / "projects").glob("*/blobs/sha256/*/*"))
    blob.write_bytes(b"corrupt")
    refuses("corrupt_record", lambda: public.publish(source, A, record["record_id"], released, public_release=True), 409)
    assert not public.root.exists()


@pytest.mark.parametrize("damage", ["bytes", "symlink", "hardlink"])
def test_corrupt_or_unsafe_public_payload_is_never_served(cohort, tmp_path, damage):
    _, public, _, _ = cohort
    record = publish(cohort)
    blob = public.root / "blobs" / record["publication_id"] / DIGEST
    if damage == "bytes":
        blob.write_bytes(b"corrupt")
    else:
        external = tmp_path / "external-synthetic"
        external.write_bytes(PAYLOAD)
        blob.unlink()
        if damage == "symlink":
            blob.symlink_to(external)
        else:
            os.link(external, blob)
    # Manifest identity is independent of current file availability. Only file
    # transfer validates the anchored payload; a catalogue refresh does not.
    assert public.get(record["publication_id"]) == record
    with pytest.raises(PublicDatasetError):
        with public.open_file(record["publication_id"], DIGEST):
            pytest.fail("Unsafe payload was opened")


def test_catalogue_and_manifest_reads_never_scan_payloads(cohort, monkeypatch):
    _, public, _, _ = cohort
    record = publish(cohort)
    def reject_payload_scan(*args, **kwargs):
        pytest.fail("Metadata-only read attempted a payload scan")
    monkeypatch.setattr(public, "_verify", reject_payload_scan)
    monkeypatch.setattr(public, "_blob", reject_payload_scan)
    assert public.get(record["publication_id"]) == record
    assert public.resolve("synthetic_public", version="1.0.0") == record
    assert public.list()["items"][0]["record_id"] == record["record_id"]
    assert public.list_owned(A)["items"][0]["status"] == "published"


def test_manifest_identity_damage_still_refuses_metadata_reads(cohort):
    _, public, _, _ = cohort
    record = publish(cohort)
    path = public.root / "publications" / (record["publication_id"] + ".json")
    envelope = json.loads(path.read_text())
    envelope["publication"]["descriptor"]["name"] = "Changed without public identity update"
    path.write_text(json.dumps(envelope))
    refuses("corrupt_record", lambda: public.get(record["publication_id"]), 409)
    refuses("corrupt_record", lambda: public.resolve("synthetic_public"), 409)
    refuses("corrupt_record", lambda: public.list(), 409)


def test_copy_is_bounded_and_failed_copy_cannot_publish(cohort, monkeypatch):
    source, public, record, released = cohort
    original = public._fs._atomic
    def reject_copy(parts, name, chunks):
        if parts[0] == "blobs":
            iterator = iter(chunks)
            assert len(next(iterator)) <= 65_536
            raise PublicDatasetError("insufficient_storage", 507)
        return original(parts, name, chunks)
    monkeypatch.setattr(public._fs, "_atomic", reject_copy)
    refuses("insufficient_storage", lambda: public.publish(source, A, record["record_id"], released, public_release=True), 507)
    assert public.list()["items"] == []


def test_large_opaque_copy_uses_multiple_bounded_chunks(cohort, monkeypatch):
    source, public, _, _ = cohort
    payload = b"Synthetic chunk boundary\x00" * 10_000
    value = descriptor("4.0.0")
    record = commit(source, value=value, payload=payload)
    original = public._fs._atomic
    sizes = []
    def observe(parts, name, chunks):
        if parts[0] != "blobs":
            return original(parts, name, chunks)
        def observed():
            for chunk in chunks:
                sizes.append(len(chunk))
                yield chunk
        return original(parts, name, observed())
    monkeypatch.setattr(public._fs, "_atomic", observe)
    published = public.publish(source, A, record["record_id"], release(value), public_release=True)["publication"]
    assert len(sizes) > 1 and max(sizes) <= 65_536 and sum(sizes) == len(payload)
    with public.open_file(published["publication_id"], hashlib.sha256(payload).hexdigest()) as (stream, size):
        assert size == len(payload) and stream.read() == payload


def test_separate_store_root_is_mandatory(cohort):
    source, _, record, released = cohort
    for root in [source.root, source.root / "nested"]:
        public = PublicDatasetStore(root)
        refuses("separate_public_store_required", lambda: public.preview(source, A, record["record_id"], released))


def test_public_host_disk_floor_zero_does_not_change_private_policy(cohort, tmp_path, monkeypatch):
    source, _, _, _ = cohort
    public = PublicDatasetStore(tmp_path / "host-floor-zero", disk_floor_bytes=0)
    monkeypatch.setattr(os, "fstatvfs", lambda fd: SimpleNamespace(f_bavail=1_000_000_000, f_frsize=1))
    with source._directory(()) as directory:
        public._fs._disk(directory)
        with pytest.raises(PrivateStoreError, match="insufficient_storage"):
            source._disk(directory)
    assert not public.root.exists()


@pytest.mark.parametrize("floor", [-1, True, 1.0, "0"])
def test_public_disk_floor_requires_nonnegative_integer(tmp_path, floor):
    refuses("invalid_disk_floor", lambda: PublicDatasetStore(tmp_path / "public", disk_floor_bytes=floor))


def test_public_protocol_hash_is_explicit_ascii_canonical(cohort):
    record = publish(cohort)
    record["descriptor"]["description"] = "Synthetic Unicode é"
    expected = hashlib.sha256(json.dumps({"descriptor": record["descriptor"], "files": record["files"]}, ensure_ascii=True, allow_nan=False, sort_keys=True, separators=(",", ":")).encode()).hexdigest()
    assert public_record_sha256(record["descriptor"], record["files"]) == expected
    record["record_id"] = expected
    assert validate_public_record(record) == record


@pytest.mark.parametrize("mutate", [
    lambda value: value.update(project_id="private-authority"),
    lambda value: value["assurance"].update(origin="verified"),
    lambda value: value["files"][0].update(byte_source="user_provided"),
    lambda value: value["files"][0].update(size=True),
    lambda value: value["files"][0].update(path="../escape"),
    lambda value: value["files"].append(dict(value["files"][0], path="PAYLOAD/cohort.bin")),
    lambda value: value["files"].append(dict(value["files"][0], path="payload/cohort.bin/child")),
    lambda value: value["descriptor"].update(tier="private"),
    lambda value: value["descriptor"].update(description=float("nan")),
])
def test_public_protocol_rejects_malformed_or_overclaiming_records(cohort, mutate):
    value = publish(cohort)
    mutate(value)
    with pytest.raises(PublicDatasetError):
        validate_public_record(value)


@pytest.mark.parametrize("limit,cursor", [(0, None), (101, None), (True, None), (1, "../cursor")])
def test_pagination_policy_is_separate_from_payload_limits(cohort, limit, cursor):
    _, public, _, _ = cohort
    refuses("invalid_pagination", lambda: public.list(limit=limit, cursor=cursor))
    assert not public.root.exists()
