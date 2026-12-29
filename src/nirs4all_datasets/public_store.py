"""Independent offline storage for explicit public releases of private bytes.

The host supplies authenticated project context. This owner performs no network
acquisition, content parsing, origin detection or scientific qualification.
"""
from __future__ import annotations

import copy
import errno
import hashlib
import os
import re
import uuid
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path
from typing import Any, BinaryIO, cast

from filelock import Timeout

from nirs4all_datasets.private_store import DISK_FLOOR_BYTES, PrivateStore, PrivateStoreError, StoreContext, _ProjectLock
from nirs4all_datasets.public_protocol import (
    PUBLIC_ASSURANCE,
    PUBLIC_SCHEMA,
    PublicDatasetError,
    _canonical,
    _public_release_descriptor,
    public_record_sha256,
    validate_public_record,
)


@contextmanager
def _errors() -> Iterator[None]:
    """Keep transport errors free of filesystem and payload details."""
    try:
        yield
    except PrivateStoreError as exc:
        raise PublicDatasetError(exc.code, exc.status) from exc
    except Timeout as exc:
        raise PublicDatasetError("store_busy", 503) from exc
    except FileNotFoundError as exc:
        raise PublicDatasetError("not_found", 404) from exc
    except OSError as exc:
        code, status = ("insufficient_storage", 507) if exc.errno in (errno.ENOSPC, errno.EDQUOT) else ("storage_unavailable", 503)
        raise PublicDatasetError(code, status) from exc


class _PublicFiles(PrivateStore):
    """Owner filesystem primitives with the public host's disk-floor policy.

    Only directory/file/atomic-write helpers are used. Private intake and its
    separate fixed minimum remain unchanged in PrivateStore.
    """

    def __init__(self, root: Path, disk_floor_bytes: int) -> None:
        if type(disk_floor_bytes) is not int or disk_floor_bytes < 0:
            raise PublicDatasetError("invalid_disk_floor")
        self.disk_floor_bytes = disk_floor_bytes
        super().__init__(root)

    def _disk(self, fd: int, needed: int = 0) -> None:
        usage = os.fstatvfs(fd)
        if usage.f_bavail * usage.f_frsize - needed < self.disk_floor_bytes:
            raise PublicDatasetError("insufficient_storage", 507)


class PublicDatasetStore:
    """Project-bound publication management and anonymous immutable reads.

    Metadata is committed last, under a global store lock. The separate root
    uses the private owner's safe filesystem primitives, never its admission or
    project payload namespace. Construction and reads create no directories.
    """

    def __init__(self, root: Path, *, disk_floor_bytes: int = DISK_FLOOR_BYTES) -> None:
        with _errors():
            self.root = Path(root)
            self._fs = _PublicFiles(self.root, disk_floor_bytes)

    @staticmethod
    def _context(context: StoreContext) -> str:
        if not isinstance(context, StoreContext):
            raise PublicDatasetError("invalid_context")
        return context.project_id

    @staticmethod
    def _id(publication_id: str) -> str:
        if type(publication_id) is not str or re.fullmatch(r"[0-9a-f]{32}", publication_id) is None:
            raise PublicDatasetError("not_found", 404)
        return publication_id

    @contextmanager
    def _write(self) -> Iterator[None]:
        with self._fs._directory((), create=True) as directory, _ProjectLock(directory):
            self._fs._same_directory((), directory)
            self._fs._disk(directory)
            yield

    def _admit(self, source: PrivateStore, context: StoreContext, record_id: str, release_descriptor: dict[str, Any]) -> tuple[dict[str, Any], dict[str, Any]]:
        self._context(context)
        if not isinstance(source, PrivateStore):
            raise PublicDatasetError("invalid_source")
        if self.root == source.root or self.root in source.root.parents or source.root in self.root.parents:
            raise PublicDatasetError("separate_public_store_required")
        value = source.get_record(context, record_id)
        files = value["files"]
        if not files:
            raise PublicDatasetError("files_required")
        if any(file["byte_source"] != "user_provided" for file in files):
            raise PublicDatasetError("byte_source_unsupported")
        descriptor = _public_release_descriptor(release_descriptor)
        original = {key: item for key, item in value["descriptor"].items() if key not in {"tier", "governance"}}
        released = {key: item for key, item in descriptor.items() if key not in {"tier", "governance"}}
        if _canonical(original) != _canonical(released):
            raise PublicDatasetError("release_descriptor_mismatch")
        # Only tier/governance may be explicitly replaced. Scientific assertions
        # and byte ordering survive unchanged; file provenance stays internal.
        public_files = [{key: file[key] for key in ("path", "sha256", "size")} for file in files]
        preview = {"record_id": public_record_sha256(descriptor, public_files), "descriptor": descriptor, "files": public_files, "assurance": copy.deepcopy(PUBLIC_ASSURANCE)}
        validate_public_record({"schema": PUBLIC_SCHEMA, "publication_id": "0" * 32, **preview})
        return preview, value

    def preview(self, source: PrivateStore, context: StoreContext, record_id: str, release_descriptor: dict[str, Any]) -> dict[str, Any]:
        """Validate the full release and source integrity, without writing."""
        with _errors():
            preview, _ = self._admit(source, context, record_id, release_descriptor)
            return preview

    def _entry(self, publication_id: str) -> dict[str, Any]:
        self._id(publication_id)
        value = self._fs._read_json(("publications",), publication_id + ".json")
        try:
            if set(value) != {"project_id", "status", "publication"} or type(value["project_id"]) is not str or not value["project_id"].strip() or value["status"] not in ("published", "withdrawn"):
                raise PublicDatasetError("corrupt_record", 409)
            record = validate_public_record(value["publication"])
            if record["publication_id"] != publication_id:
                raise PublicDatasetError("corrupt_record", 409)
        except (PublicDatasetError, TypeError, KeyError) as exc:
            raise PublicDatasetError("corrupt_record", 409) from exc
        return {"project_id": value["project_id"], "status": value["status"], "publication": record}

    def _entries(self) -> Iterator[dict[str, Any]]:
        for name in self._fs._names(("publications",)):
            if re.fullmatch(r"[0-9a-f]{32}\.json", name) is None:
                raise PublicDatasetError("corrupt_record", 409)
            yield self._entry(name[:-5])

    @contextmanager
    def _blob(self, publication_id: str, file: dict[str, Any]) -> Iterator[tuple[BinaryIO, int]]:
        try:
            with self._fs._directory(("blobs", publication_id)) as directory, os.fdopen(self._fs._open(directory, file["sha256"]), "rb") as stream:
                digest, size = hashlib.sha256(), 0
                while chunk := stream.read(65_536):
                    size += len(chunk)
                    if size > file["size"]:
                        raise PublicDatasetError("corrupt_record", 409)
                    digest.update(chunk)
                if size != file["size"] or digest.hexdigest() != file["sha256"]:
                    raise PublicDatasetError("corrupt_record", 409)
                stream.seek(0)
                yield stream, size
        except FileNotFoundError as exc:
            raise PublicDatasetError("corrupt_record", 409) from exc

    def _verify(self, record: dict[str, Any]) -> None:
        checked: set[str] = set()
        for file in record["files"]:
            if file["sha256"] not in checked:
                with self._blob(record["publication_id"], file):
                    pass
                checked.add(file["sha256"])

    def _copy(self, source: PrivateStore, context: StoreContext, publication_id: str, files: list[dict[str, Any]]) -> None:
        checked: set[str] = set()
        for file in files:
            sha256 = file["sha256"]
            if sha256 in checked:
                continue
            checked.add(sha256)
            # Admission already verifies the whole source once. Open each source
            # inode directly, then independently verify while copying; calling
            # source.open_file for each file would rehash every record N times.
            with source._directory((*source._project(context), "blobs", "sha256", sha256[:2])) as directory, os.fdopen(source._open(directory, sha256), "rb") as stream:
                def chunks(stream: BinaryIO = stream, expected_size: int = file["size"], expected_sha256: str = sha256) -> Iterator[bytes]:
                    digest, count = hashlib.sha256(), 0
                    while chunk := stream.read(65_536):
                        count += len(chunk)
                        if count > expected_size:
                            raise PublicDatasetError("corrupt_record", 409)
                        digest.update(chunk)
                        yield chunk
                    if count != expected_size or digest.hexdigest() != expected_sha256:
                        raise PublicDatasetError("corrupt_record", 409)

                self._fs._atomic(("blobs", publication_id), sha256, chunks())

    def publish(self, source: PrivateStore, context: StoreContext, record_id: str, release_descriptor: dict[str, Any], *, public_release: bool) -> dict[str, Any]:
        """Copy all asserted user-provided bytes after explicit whole-release consent."""
        if public_release is not True:
            raise PublicDatasetError("public_release_required")
        with _errors():
            preview, _ = self._admit(source, context, record_id, release_descriptor)
            project = self._context(context)
            descriptor = preview["descriptor"]
            identity = descriptor["id"], descriptor["versions"]["content"]
            with self._write():
                for entry in self._entries():
                    record = entry["publication"]
                    existing = record["descriptor"]
                    if (existing["id"], existing["versions"]["content"]) != identity:
                        continue
                    if entry["project_id"] != project or record["record_id"] != preview["record_id"]:
                        raise PublicDatasetError("publication_conflict", 409)
                    self._verify(record)
                    status = "already_published"
                    if entry["status"] == "withdrawn":
                        entry["status"] = "published"
                        self._fs._atomic(("publications",), record["publication_id"] + ".json", [_canonical(entry)])
                        status = "published"
                    return {"status": status, "publication": record}
                publication_id = uuid.uuid4().hex
                record = validate_public_record({"schema": PUBLIC_SCHEMA, "publication_id": publication_id, **preview})
                self._copy(source, context, publication_id, record["files"])
                # Verify independent inodes before committing the public manifest.
                self._verify(record)
                entry = {"project_id": project, "status": "published", "publication": record}
                self._fs._atomic(("publications",), publication_id + ".json", [_canonical(entry)])
                return {"status": "published", "publication": record}

    def get(self, publication_id: str) -> dict[str, Any]:
        """Validate an active manifest's identity without reading payload files.

        Declared file hashes do not establish current byte availability.
        ``open_file`` verifies the selected payload before yielding bytes.
        """
        with _errors():
            entry = self._entry(publication_id)
            if entry["status"] != "published":
                raise PublicDatasetError("not_found", 404)
            return cast(dict[str, Any], entry["publication"])

    def resolve(self, code: str, *, version: str | None = None, record_id: str | None = None) -> dict[str, Any]:
        """Resolve exact manifest selectors without scanning payload bytes.

        Never choose a guessed latest version or imply live file verification.
        """
        if type(code) is not str or re.fullmatch(r"[a-z0-9]+(?:_[a-z0-9]+)*", code) is None:
            raise PublicDatasetError("invalid_selection")
        if version is not None and (type(version) is not str or not version.strip()) or record_id is not None and (type(record_id) is not str or re.fullmatch(r"[0-9a-f]{64}", record_id) is None):
            raise PublicDatasetError("invalid_selection")
        with _errors():
            found = None
            for entry in self._entries():
                record = entry["publication"]
                descriptor = record["descriptor"]
                if entry["status"] != "published" or descriptor["id"] != code:
                    continue
                if version is not None and descriptor["versions"]["content"] != version or record_id is not None and record["record_id"] != record_id:
                    continue
                if found is not None:
                    raise PublicDatasetError("ambiguous_selection", 409)
                found = record
            if found is None:
                raise PublicDatasetError("not_found", 404)
            return cast(dict[str, Any], found)

    @staticmethod
    def _summary(record: dict[str, Any]) -> dict[str, Any]:
        descriptor = record["descriptor"]
        return {"publication_id": record["publication_id"], "record_id": record["record_id"], "code": descriptor["id"], "version": descriptor["versions"]["content"], "name": descriptor["name"],
                "file_count": len(record["files"]), "size_bytes": sum(file["size"] for file in record["files"])}

    def _list(self, project: str | None, limit: int, cursor: str | None) -> dict[str, Any]:
        if type(limit) is not int or not 1 <= limit <= 100 or cursor is not None and (type(cursor) is not str or re.fullmatch(r"[0-9a-f]{32}", cursor) is None):
            raise PublicDatasetError("invalid_pagination")
        items = []
        for entry in self._entries():
            record = entry["publication"]
            if cursor is not None and record["publication_id"] <= cursor:
                continue
            if project is None and entry["status"] != "published" or project is not None and entry["project_id"] != project:
                continue
            item = self._summary(record)
            if project is not None:
                item["status"] = entry["status"]
            items.append(item)
            if len(items) > limit:
                break
        return {"items": items[:limit], "next_cursor": items[limit - 1]["publication_id"] if len(items) > limit else None}

    def list(self, limit: int = 25, cursor: str | None = None) -> dict[str, Any]:
        """List validated active manifest summaries without checking file bytes."""
        with _errors():
            return self._list(None, limit, cursor)

    def list_owned(self, context: StoreContext, *, limit: int = 25, cursor: str | None = None) -> dict[str, Any]:
        """List this project's manifest summaries and status without reading bytes."""
        with _errors():
            return self._list(self._context(context), limit, cursor)

    def withdraw(self, context: StoreContext, publication_id: str) -> dict[str, Any]:
        """Stop future anonymous reads; downloaded copies cannot be recalled."""
        with _errors():
            project = self._context(context)
            # Missing/foreign operations must not create a root or lock file.
            entry = self._entry(publication_id)
            if entry["project_id"] != project:
                raise PublicDatasetError("not_found", 404)
            with self._write():
                entry = self._entry(publication_id)
                if entry["project_id"] != project:
                    raise PublicDatasetError("not_found", 404)
                if entry["status"] != "withdrawn":
                    entry["status"] = "withdrawn"
                    self._fs._atomic(("publications",), publication_id + ".json", [_canonical(entry)])
            return {"publication_id": publication_id, "status": "withdrawn"}

    @contextmanager
    def open_file(self, publication_id: str, sha256: str) -> Iterator[tuple[BinaryIO, int]]:
        """Yield a verified anchored file handle; callers must close the context."""
        with _errors():
            entry = self._entry(publication_id)
            if entry["status"] != "published":
                raise PublicDatasetError("not_found", 404)
            if type(sha256) is not str or re.fullmatch(r"[0-9a-f]{64}", sha256) is None:
                raise PublicDatasetError("not_found", 404)
            file = next((file for file in entry["publication"]["files"] if file["sha256"] == sha256), None)
            if file is None:
                raise PublicDatasetError("not_found", 404)
            with self._blob(publication_id, file) as opened:
                yield opened
