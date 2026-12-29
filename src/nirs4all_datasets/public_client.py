"""Explicit anonymous acquisition of publisher-released hosted Dataset bytes.

Public record identity attests manifest integrity, never scientific validity,
provenance or redistribution rights. IO alone interprets declared payloads.
"""
from __future__ import annotations

import hashlib
import http.client
import math
import os
import re
import shutil
import ssl
import stat
import tempfile
from collections.abc import Iterator
from contextlib import contextmanager
from copy import deepcopy
from pathlib import Path
from typing import Any
from urllib.error import HTTPError, URLError
from urllib.parse import urlencode
from urllib.request import HTTPSHandler, OpenerDirector, ProxyHandler, Request, build_opener

from nirs4all_datasets.private_store import PrivateStoreError, _decode
from nirs4all_datasets.project_client import ProjectClientError, _base_url, _load_declared_io, _NoRedirect, _private_directory, _verify_file
from nirs4all_datasets.public_protocol import PublicDatasetError, validate_public_record

_HASH = re.compile(r"[0-9a-f]{64}")
_PUBLICATION = re.compile(r"[0-9a-f]{32}")
_CODE = re.compile(r"[a-z0-9]+(?:_[a-z0-9]+)*")


class PublicClientError(ProjectClientError):
    """Stable anonymous-client refusal without response text or credentials."""


def platform_public_service_url(server_url: str) -> str:
    """Append the anonymous owner mount to a validated platform base URL."""
    try:
        return _base_url(server_url) + "/api/public/datasets"
    except ProjectClientError as exc:
        raise PublicClientError(exc.code, exc.status) from None


def _hash(value: Any) -> str:
    if not isinstance(value, str) or _HASH.fullmatch(value) is None:
        raise PublicClientError("invalid_selection")
    return value


def _record(value: Any, *, publication_id: str | None = None, code: str | None = None, version: str | None = None, record_id: str | None = None) -> dict[str, Any]:
    try:
        record = validate_public_record(value)
        if (publication_id is not None and record["publication_id"] != publication_id
                or code is not None and record["descriptor"]["id"] != code
                or version is not None and record["descriptor"].get("versions", {}).get("content") != version
                or record_id is not None and record["record_id"] != record_id):
            raise PublicClientError("invalid_record")
        return record
    except (PublicDatasetError, KeyError, TypeError, ValueError):
        raise PublicClientError("invalid_record") from None


def _verify_cache(directory: Path, record: dict[str, Any]) -> None:
    """Refuse missing, extra or linked paths as well as changed file contents."""
    _private_directory(directory)
    expected_files = {file["path"] for file in record["files"]}
    expected_directories = {str(parent) for path in expected_files for parent in Path(path).parents if str(parent) != "."}
    actual_files: set[str] = set()
    actual_directories: set[str] = set()

    def walk(parent: Path) -> None:
        with os.scandir(parent) as entries:
            for entry in entries:
                relative = str(Path(entry.path).relative_to(directory)).replace(os.sep, "/")
                info = entry.stat(follow_symlinks=False)
                if stat.S_ISDIR(info.st_mode):
                    if relative not in expected_directories:
                        raise PublicClientError("cache_integrity_failure")
                    _private_directory(Path(entry.path))
                    actual_directories.add(relative)
                    walk(Path(entry.path))
                elif stat.S_ISREG(info.st_mode):
                    actual_files.add(relative)
                else:
                    raise PublicClientError("cache_integrity_failure")

    walk(directory)
    if actual_files != expected_files or actual_directories != expected_directories:
        raise PublicClientError("cache_integrity_failure")
    for file in record["files"]:
        _verify_file(directory / file["path"], file)


class PublicMaterializedDataset:
    """A complete verified public release with no private project identity."""

    def __init__(self, directory: Path, record: dict[str, Any]) -> None:
        self.directory = directory
        self._record = deepcopy(record)

    @property
    def name(self) -> str:
        return str(self._record["descriptor"]["id"])

    @property
    def code(self) -> str:
        return self.name

    @property
    def publication_id(self) -> str:
        return str(self._record["publication_id"])

    @property
    def record_id(self) -> str:
        return str(self._record["record_id"])

    @property
    def content_sha256(self) -> str:
        """The public manifest identity, distinct from an IO fingerprint."""
        return self.record_id

    @property
    def record(self) -> dict[str, Any]:
        return deepcopy(self._record)

    def load(self) -> Any:
        """Delegate the explicit declared profile to IO, or refuse it.

        Files already downloaded remain available after withdrawal; a new
        ``get`` or ``materialize`` always consults the active public service.
        """
        try:
            _verify_cache(self.directory, self._record)
            return _load_declared_io(self.directory, self._record)
        except ProjectClientError as exc:
            raise PublicClientError(exc.code, exc.status) from None
        except OSError:
            raise PublicClientError("cache_integrity_failure") from None


class PublicClient:
    """Credential-free client for an explicit anonymous Datasets service mount.

    No credential configuration, environment proxies, netrc, redirects or cookie
    processing are used. Every URL comes from the selected base and fixed routes.
    """

    def __init__(self, service_base_url: str, *, timeout: float = 30.0, ca_file: str | Path | None = None) -> None:
        try:
            self.service_base_url = _base_url(service_base_url)
        except ProjectClientError as exc:
            raise PublicClientError(exc.code, exc.status) from None
        if type(timeout) not in {int, float} or not math.isfinite(timeout) or timeout <= 0:
            raise PublicClientError("invalid_timeout")
        self.timeout = timeout
        try:
            context = ssl.create_default_context(cafile=ca_file)
        except (OSError, ValueError):
            raise PublicClientError("invalid_trust_store") from None
        self._opener: OpenerDirector = build_opener(ProxyHandler({}), HTTPSHandler(context=context), _NoRedirect())

    @contextmanager
    def _response(self, route: str) -> Iterator[Any]:
        request = Request(self.service_base_url + route, method="GET", headers={"Accept-Encoding": "identity", "Accept": "application/json, application/octet-stream"})
        try:
            with self._opener.open(request, timeout=self.timeout) as response:
                if response.status != 200:
                    raise PublicClientError("request_refused", response.status)
                if response.headers.get("Content-Encoding", "identity") != "identity":
                    raise PublicClientError("invalid_response")
                yield response
        except HTTPError as exc:
            status = exc.code
            exc.close()
            raise PublicClientError("request_refused", status) from None
        except (URLError, OSError, http.client.HTTPException):
            raise PublicClientError("transport_failure") from None

    def _json(self, route: str) -> dict[str, Any]:
        with self._response(route) as response:
            try:
                value = _decode(response.read())
            except (PrivateStoreError, ValueError, UnicodeError):
                raise PublicClientError("invalid_response") from None
        if not isinstance(value, dict):
            raise PublicClientError("invalid_response")
        return value

    def resolve(self, code: str, *, version: str | None = None, record_id: str | None = None) -> dict[str, Any]:
        """Resolve only matching supplied selectors; never select a guessed latest."""
        if not isinstance(code, str) or _CODE.fullmatch(code) is None or version is not None and (not isinstance(version, str) or not version.strip()):
            raise PublicClientError("invalid_selection")
        selectors = {"code": code}
        if version is not None:
            selectors["version"] = version
        if record_id is not None:
            selectors["record_id"] = _hash(record_id)
        return _record(self._json("/resolve?" + urlencode(selectors)), code=code, version=version, record_id=record_id)

    def _materialize(self, record: dict[str, Any], cache_dir: str | Path | None) -> PublicMaterializedDataset:
        base = Path(cache_dir) if cache_dir is not None else Path.home() / ".cache" / "nirs4all-datasets"
        service_key = hashlib.sha256(self.service_base_url.encode("utf-8")).hexdigest()
        parent = _private_directory(base / "hosted-public" / service_key / record["publication_id"])
        destination = parent / record["record_id"]
        if os.path.lexists(destination):
            _verify_cache(destination, record)
            return PublicMaterializedDataset(destination, record)
        staging = Path(tempfile.mkdtemp(prefix=".staging-", dir=parent))
        try:
            for file in record["files"]:
                output = staging / file["path"]
                _private_directory(output.parent)
                digest, count = hashlib.sha256(), 0
                with self._response(f"/records/{record['publication_id']}/files/{file['sha256']}") as response:
                    fd = os.open(output, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600)
                    with os.fdopen(fd, "wb") as stream:
                        while chunk := response.read(65_536):
                            count += len(chunk)
                            if count > file["size"]:
                                raise PublicClientError("file_integrity_failure")
                            digest.update(chunk)
                            stream.write(chunk)
                        stream.flush()
                        os.fsync(stream.fileno())
                if count != file["size"] or digest.hexdigest() != file["sha256"]:
                    raise PublicClientError("file_integrity_failure")
            try:
                staging.rename(destination)
            except OSError:
                if not os.path.lexists(destination):
                    raise
                _verify_cache(destination, record)
            return PublicMaterializedDataset(destination, record)
        finally:
            if staging.exists():
                shutil.rmtree(staging)

    def materialize(self, publication_id: str, *, cache_dir: str | Path | None = None, code: str | None = None, content_sha256: str | None = None) -> PublicMaterializedDataset:
        """Read an active publication by exact ID before considering cached bytes."""
        if not isinstance(publication_id, str) or _PUBLICATION.fullmatch(publication_id) is None:
            raise PublicClientError("invalid_selection")
        if content_sha256 is not None:
            _hash(content_sha256)
        record = _record(self._json("/records/" + publication_id), publication_id=publication_id, code=code, record_id=content_sha256)
        return self._cache(record, cache_dir)

    def _cache(self, record: dict[str, Any], cache_dir: str | Path | None) -> PublicMaterializedDataset:
        try:
            return self._materialize(record, cache_dir)
        except ProjectClientError as exc:
            raise PublicClientError(exc.code, exc.status) from None
        except OSError:
            raise PublicClientError("cache_write_failure") from None

    def get(self, code: str, *, version: str | None = None, record_id: str | None = None, content_sha256: str | None = None, cache_dir: str | Path | None = None) -> PublicMaterializedDataset:
        """Resolve an active public release and atomically cache all exact files."""
        if content_sha256 is not None:
            _hash(content_sha256)
        record = self.resolve(code, version=version, record_id=record_id)
        if content_sha256 is not None and content_sha256 != record["record_id"]:
            raise PublicClientError("invalid_record")
        return self._cache(record, cache_dir)
