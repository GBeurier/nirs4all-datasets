"""Explicit authenticated owner acquisition; independent of Server and Cluster.

Opaque files are verified and cached, never executed. Loading a declared IO
profile delegates its complete data contract to the installed public IO API.
"""
from __future__ import annotations

import hashlib
import http.client
import ipaddress
import json
import math
import os
import re
import shutil
import ssl
import stat
import tempfile
import time
import unicodedata
from collections.abc import Iterator
from contextlib import contextmanager, suppress
from copy import deepcopy
from pathlib import Path
from typing import Any
from urllib.error import HTTPError, URLError
from urllib.parse import urlsplit, urlunsplit
from urllib.request import HTTPRedirectHandler, HTTPSHandler, OpenerDirector, ProxyHandler, Request, build_opener

from nirs4all_datasets.private_store import PrivateStoreError, _decode, _filename, record_content_sha256

IO_DATASET_PROFILE = "nirs4all.io.public-dataset-json.v1"
_HASH = re.compile(r"[0-9a-f]{64}")
_CODE = re.compile(r"[a-z0-9]+(?:_[a-z0-9]+)*")


class ProjectClientError(Exception):
    """Stable secret-free client refusal; response bodies are never reflected."""

    def __init__(self, code: str, status: int | None = None) -> None:
        self.code, self.status = code, status
        super().__init__(code)


def _base_url(value: str) -> str:
    try:
        if not isinstance(value, str) or any(ord(c) < 33 or ord(c) > 126 for c in value) or "\\" in value:
            raise ValueError
        parsed = urlsplit(value)
        if parsed.scheme not in {"http", "https"} or not parsed.hostname or parsed.username is not None or parsed.password is not None or parsed.query or parsed.fragment:
            raise ValueError
        if parsed.port is not None and not 1 <= parsed.port <= 65535:
            raise ValueError
        if parsed.scheme == "http" and not ipaddress.ip_address(parsed.hostname).is_loopback:
            raise ValueError
        path = parsed.path.rstrip("/")
        if any(part in {".", ".."} for part in path.split("/")) or "%" in path or "//" in path or "?" in value or "#" in value:
            raise ValueError
        return urlunsplit((parsed.scheme, parsed.netloc, path, "", ""))
    except (ValueError, TypeError):
        raise ProjectClientError("invalid_service_url") from None


def platform_service_url(server_url: str) -> str:
    """Construct the declared owner mount under an explicit platform root."""
    return _base_url(server_url) + "/api/datasets"


def _credential(token: str | None, token_file: str | Path | None) -> str:
    value = token
    if value is None and token_file is not None:
        try:
            fd = os.open(token_file, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
            with os.fdopen(fd, "rb") as stream:
                info = os.fstat(stream.fileno())
                if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1 or info.st_mode & 0o077 or hasattr(os, "getuid") and info.st_uid != os.getuid():
                    raise ProjectClientError("invalid_token_file")
                raw = stream.read(8193)
                if len(raw) > 8192:
                    raise ProjectClientError("invalid_token_file")
                value = raw.decode("ascii").rstrip("\r\n")
        except (OSError, UnicodeError):
            raise ProjectClientError("invalid_token_file") from None
    if value is None:
        value = os.environ.get("NIRS4ALL_PROJECT_TOKEN")
    if not isinstance(value, str) or not value or len(value) > 8192 or re.fullmatch(r"[A-Za-z0-9._~+/-]+=*", value) is None:
        raise ProjectClientError("invalid_credential")
    return value


class _NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, req: Any, fp: Any, code: int, msg: str, headers: Any, newurl: str) -> None:
        return None


def _digest(value: Any) -> str:
    if not isinstance(value, str) or _HASH.fullmatch(value) is None:
        raise ProjectClientError("invalid_record")
    return value


def _record(value: Any, project_id: str, *, record_id: str | None = None, code: str | None = None, content_sha256: str | None = None) -> dict[str, Any]:
    try:
        if not isinstance(value, dict) or value["project_id"] != project_id or not isinstance(value["descriptor"], dict) or not isinstance(value["files"], list):
            raise ValueError
        digest = _digest(value["record_id"])
        if record_content_sha256(value) != digest or record_id is not None and digest != record_id or content_sha256 is not None and digest != content_sha256:
            raise ValueError
        if not isinstance(value["descriptor"].get("id"), str) or _CODE.fullmatch(value["descriptor"]["id"]) is None or code is not None and value["descriptor"]["id"] != code:
            raise ValueError
        if not isinstance(value["descriptor"].get("versions", {}), dict):
            raise ValueError
        paths = set()
        for file in value["files"]:
            if not isinstance(file, dict) or type(file["size"]) is not int or file["size"] < 0 or file["byte_source"] not in {"user_provided", "unknown"}:
                raise ValueError
            _digest(file["sha256"])
            _filename(file["path"])
            path = unicodedata.normalize("NFC", file["path"]).casefold()
            if path in paths:
                raise ValueError
            paths.add(path)
        # A file cannot also be the directory of a different declared file.
        if any(parent in paths for path in paths for parent in (str(p) for p in Path(path).parents) if parent != "."):
            raise ValueError
        return deepcopy(value)
    except (KeyError, TypeError, ValueError, PrivateStoreError):
        raise ProjectClientError("invalid_record") from None


def _private_directory(path: Path) -> Path:
    """Create private cache components, refusing symlink components."""
    path = path.absolute()
    if ".." in path.parts:
        raise ProjectClientError("unsafe_cache")
    for item in (*reversed(path.parents), path):
        try:
            info = item.lstat()
        except FileNotFoundError:
            with suppress(FileExistsError):
                item.mkdir(mode=0o700)
            info = item.lstat()
        if not stat.S_ISDIR(info.st_mode):
            raise ProjectClientError("unsafe_cache")
    info = path.stat()
    if info.st_mode & 0o077 or hasattr(os, "getuid") and info.st_uid != os.getuid():
        raise ProjectClientError("unsafe_cache")
    return path


def _verify_file(path: Path, file: dict[str, Any]) -> None:
    try:
        # All materialization directories are private and operator-controlled.
        for parent in path.parents:
            if parent.is_symlink():
                raise ProjectClientError("unsafe_cache")
        fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
        with os.fdopen(fd, "rb") as stream:
            info = os.fstat(stream.fileno())
            if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1 or info.st_mode & 0o077 or info.st_size != file["size"]:
                raise ProjectClientError("cache_integrity_failure")
            digest = hashlib.file_digest(stream, "sha256").hexdigest()
        if digest != file["sha256"]:
            raise ProjectClientError("cache_integrity_failure")
    except OSError:
        raise ProjectClientError("cache_integrity_failure") from None


def _load_declared_io(directory: Path, record: dict[str, Any]) -> Any:
    """Load only the declared IO owner profile from verified materialized files."""
    declaration = record["descriptor"].get("reproducibility", {})
    if not isinstance(declaration, dict) or declaration.get("payload_profile") != IO_DATASET_PROFILE:
        raise ProjectClientError("unsupported_payload_profile")
    path = declaration.get("payload_path")
    if not isinstance(path, str):
        raise ProjectClientError("unsupported_payload_profile")
    selected = [file for file in record["files"] if file["path"] == path]
    if len(selected) != 1:
        raise ProjectClientError("unsupported_payload_profile")
    _verify_file(directory / path, selected[0])
    try:
        from nirs4all_io import Dataset
    except ImportError:
        raise ProjectClientError("io_owner_unavailable") from None
    try:
        document = _decode((directory / path).read_bytes())
        return Dataset.from_dict(document)
    except OSError:
        raise ProjectClientError("cache_integrity_failure") from None
    except (ValueError, TypeError, KeyError, PrivateStoreError):
        raise ProjectClientError("unsupported_dataset_payload") from None


class MaterializedDataset:
    """A named verified private record with an explicit IO loading operation."""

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
    def project_id(self) -> str:
        return str(self._record["project_id"])

    @property
    def record_id(self) -> str:
        return str(self._record["record_id"])

    @property
    def content_sha256(self) -> str:
        return record_content_sha256(self._record)

    @property
    def record(self) -> dict[str, Any]:
        return deepcopy(self._record)

    def load(self) -> Any:
        """Load the declared IO Dataset envelope, preserving its owner metadata.

        No suffix detection, source fetching, arbitrary scripts, or inferred
        targets/partitions. IO explicitly refuses unsupported schema/data.
        """
        return _load_declared_io(self.directory, self._record)


class ProjectClient:
    """Client for a full Datasets mount; credentials never cross redirects."""

    def __init__(self, service_base_url: str, *, token: str | None = None, token_file: str | Path | None = None, timeout: float = 30.0, ca_file: str | Path | None = None) -> None:
        self.service_base_url = _base_url(service_base_url)
        self._token = _credential(token, token_file)
        if type(timeout) not in {int, float} or not math.isfinite(timeout) or timeout <= 0:
            raise ProjectClientError("invalid_timeout")
        self.timeout = timeout
        try:
            context = ssl.create_default_context(cafile=ca_file)
        except (OSError, ValueError):
            raise ProjectClientError("invalid_trust_store") from None
        self._opener: OpenerDirector = build_opener(ProxyHandler({}), HTTPSHandler(context=context), _NoRedirect())

    @contextmanager
    def _response(self, method: str, route: str, value: Any = None) -> Iterator[Any]:
        data = None if value is None else json.dumps(value, allow_nan=False).encode("utf-8")
        request = Request(self.service_base_url + route, data=data, method=method, headers={
            "Authorization": "Bearer " + self._token, "Accept-Encoding": "identity", "Content-Type": "application/json",
        })
        # A busy file endpoint has not sent any payload yet. Keep completed
        # files staged and retry only this pinned GET within one send deadline.
        remaining = 15 if method == "GET" and "/files/" in route else 0
        try:
            while True:
                try:
                    response = self._opener.open(request, timeout=self.timeout)
                    break
                except HTTPError as exc:
                    exc.close()
                    wait = exc.headers.get("Retry-After", "") if exc.headers else ""
                    if exc.code != 503 or not re.fullmatch(r"[0-9]{1,2}", wait) or int(wait) > remaining or remaining == 0:
                        raise ProjectClientError("request_refused", exc.code) from None
                    remaining -= max(1, int(wait))
                    time.sleep(int(wait))
            with response:
                if response.status != 200:
                    raise ProjectClientError("request_refused", response.status)
                if response.headers.get("Content-Encoding", "identity") != "identity":
                    raise ProjectClientError("invalid_response")
                yield response
        except (URLError, OSError, http.client.HTTPException):
            raise ProjectClientError("transport_failure") from None

    def _json(self, method: str, route: str, value: Any = None) -> dict[str, Any]:
        with self._response(method, route, value) as response:
            try:
                result = _decode(response.read())
            except (PrivateStoreError, ValueError, UnicodeError):
                raise ProjectClientError("invalid_response") from None
        if not isinstance(result, dict):
            raise ProjectClientError("invalid_response")
        return result

    def principal(self) -> dict[str, str]:
        """Read verified project identity using only datasets.read authority."""
        value = self._json("GET", "/v1/principal")
        if set(value) != {"project_id", "principal_id"} or any(not isinstance(item, str) or not item.strip() for item in value.values()):
            raise ProjectClientError("invalid_response")
        return value

    def resolve(self, code: str, *, version: str | None = None, record_id: str | None = None) -> dict[str, Any]:
        """Resolve once at the owner; missing and ambiguous selections refuse."""
        if not isinstance(code, str) or _CODE.fullmatch(code) is None or version is not None and (not isinstance(version, str) or not version.strip()):
            raise ProjectClientError("invalid_selection")
        if record_id is not None:
            _digest(record_id)
        principal = self.principal()
        result = self._json("POST", "/v1/resolve", {"code": code, "version": version, "record_id": record_id})
        record = _record(result, principal["project_id"], record_id=record_id, code=code)
        if version is not None and record["descriptor"].get("versions", {}).get("content") != version:
            raise ProjectClientError("invalid_record")
        return record

    def _materialize(self, record: dict[str, Any], cache_dir: str | Path | None, max_total_bytes: int | None = None) -> MaterializedDataset:
        cache = Path(cache_dir) if cache_dir is not None else Path.home() / ".cache" / "nirs4all-datasets" / "project-private"
        service_key = hashlib.sha256(self.service_base_url.encode("utf-8")).hexdigest()
        project_key = hashlib.sha256(record["project_id"].encode("utf-8")).hexdigest()
        parent = _private_directory(cache / service_key / project_key)
        destination = parent / record["record_id"]
        if os.path.lexists(destination):
            _private_directory(destination)
            for file in record["files"]:
                _verify_file(destination / file["path"], file)
            return MaterializedDataset(destination, record)
        from nirs4all_datasets.volume import check_volume

        check_volume(sum(file["size"] for file in record["files"]), max_total_bytes)
        staging = Path(tempfile.mkdtemp(prefix=".staging-", dir=parent))
        try:
            for file in record["files"]:
                output = staging / file["path"]
                _private_directory(output.parent)
                digest, count = hashlib.sha256(), 0
                with self._response("GET", f"/v1/records/{record['record_id']}/files/{file['sha256']}") as response:
                    fd = os.open(output, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600)
                    with os.fdopen(fd, "wb") as stream:
                        while chunk := response.read(65_536):
                            count += len(chunk)
                            if count > file["size"]:
                                raise ProjectClientError("file_integrity_failure")
                            digest.update(chunk)
                            stream.write(chunk)
                        stream.flush()
                        os.fsync(stream.fileno())
                if count != file["size"] or digest.hexdigest() != file["sha256"]:
                    raise ProjectClientError("file_integrity_failure")
            # A racing identical materialization is safe only after full checks.
            try:
                staging.rename(destination)
            except OSError:
                if not destination.exists():
                    raise
                _private_directory(destination)
                for file in record["files"]:
                    _verify_file(destination / file["path"], file)
            return MaterializedDataset(destination, record)
        except OSError:
            raise ProjectClientError("cache_write_failure") from None
        finally:
            if staging.exists():
                shutil.rmtree(staging)

    def materialize(self, record_id: str, *, cache_dir: str | Path | None = None, code: str | None = None, content_sha256: str | None = None) -> MaterializedDataset:
        """Read and verify one pinned record, then atomically publish all files."""
        _digest(record_id)
        if content_sha256 is not None:
            _digest(content_sha256)
        principal = self.principal()
        result = self._json("GET", "/v1/records/" + record_id)
        try:
            return self._materialize(_record(result, principal["project_id"], record_id=record_id, code=code, content_sha256=content_sha256), cache_dir)
        except OSError:
            raise ProjectClientError("cache_write_failure") from None

    def get(self, code: str, *, version: str | None = None, record_id: str | None = None, content_sha256: str | None = None, cache_dir: str | Path | None = None, max_total_bytes: int | None = None) -> MaterializedDataset:
        """Resolve a code explicitly, pin its owner identity, download all files."""
        record = self.resolve(code, version=version, record_id=record_id)
        if content_sha256 is not None and _digest(content_sha256) != record["record_id"]:
            raise ProjectClientError("invalid_record")
        try:
            return self._materialize(record, cache_dir, max_total_bytes)
        except OSError:
            raise ProjectClientError("cache_write_failure") from None
