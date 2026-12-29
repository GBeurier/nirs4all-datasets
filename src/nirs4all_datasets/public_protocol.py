"""Pure manifest contract for explicitly released hosted Dataset payloads.

Integrity hashes establish neither origin, release rights nor scientific safety.
Descriptors remain publisher assertions; no file content is parsed here.
"""
from __future__ import annotations

import copy
import hashlib
import json
import re
import unicodedata
from typing import Any

from pydantic import ValidationError

from nirs4all_datasets.qualify.anonymize import public_descriptor
from nirs4all_datasets.schema import DatasetDescriptor, Tier

PUBLIC_SCHEMA = "nirs4all.datasets.hosted-public.v1"
PUBLIC_ASSURANCE = {
    "integrity": "sha256", "origin": "publisher_asserted",
    "release_rights": "publisher_asserted", "scientific_validation": "not_run",
}
_DEVICE = re.compile(r"(?:con|prn|aux|nul|com[1-9¹²³]|lpt[1-9¹²³])(?:\..*)?", re.IGNORECASE)


class PublicDatasetError(Exception):
    """A safe refusal code and HTTP status, without payload or path details."""

    def __init__(self, code: str, status: int = 400) -> None:
        self.code = code
        self.status = status
        super().__init__(code)


def _json_types(value: Any) -> None:
    if type(value) is dict:
        for key, item in value.items():
            if type(key) is not str:
                raise PublicDatasetError("invalid_public_record")
            _json_types(item)
    elif type(value) is list:
        for item in value:
            _json_types(item)
    elif value is not None and type(value) not in (str, int, float, bool):
        raise PublicDatasetError("invalid_public_record")


def _canonical(value: Any) -> bytes:
    try:
        _json_types(value)
        return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=True, allow_nan=False).encode("utf-8")
    except (ValueError, TypeError, UnicodeError, RecursionError) as exc:
        raise PublicDatasetError("invalid_public_record") from exc


def public_record_sha256(descriptor: dict[str, Any], files: list[dict[str, Any]]) -> str:
    """Hash the public descriptor/file envelope using the hosted-public profile."""
    return hashlib.sha256(_canonical({"descriptor": descriptor, "files": files})).hexdigest()


def _public_release_descriptor(value: Any) -> dict[str, Any]:
    """Validate publication assertions without injecting descriptor defaults."""
    if type(value) is not dict:
        raise PublicDatasetError("invalid_release_descriptor")
    _canonical(value)
    try:
        descriptor = DatasetDescriptor.model_validate(value)
    except (ValidationError, ValueError, TypeError) as exc:
        raise PublicDatasetError("invalid_release_descriptor") from exc
    if descriptor.tier is not Tier.PUBLIC or value.get("tier") != "public":
        raise PublicDatasetError("public_tier_required")
    versions = value.get("versions")
    if type(versions) is not dict or type(versions.get("content")) is not str or not versions["content"].strip():
        raise PublicDatasetError("content_version_required")
    if descriptor.publication_blockers():
        raise PublicDatasetError("publication_blocked")
    # All public surfaces pass the owner's tier chokepoint. PUBLIC is lossless;
    # retain the asserted raw JSON rather than a model dump with injected defaults.
    safe = public_descriptor(descriptor)
    if safe is not descriptor:
        raise PublicDatasetError("public_tier_required")
    return copy.deepcopy(value)


def _logical_path(value: Any) -> str:
    if type(value) is not str or not value or any(unicodedata.category(c).startswith("C") for c in value) or "\\" in value or ":" in value:
        raise PublicDatasetError("invalid_public_record")
    for part in value.split("/"):
        if part in ("", ".", "..") or part.endswith((".", " ")) or _DEVICE.fullmatch(part) or any(c in part for c in '<>"|?*'):
            raise PublicDatasetError("invalid_public_record")
    return unicodedata.normalize("NFC", value).casefold()


def validate_public_record(value: dict[str, Any]) -> dict[str, Any]:
    """Validate exact public identity, files and asserted release metadata."""
    try:
        if type(value) is not dict or set(value) != {"schema", "publication_id", "record_id", "descriptor", "files", "assurance"}:
            raise PublicDatasetError("invalid_public_record")
        _canonical(value)
        if value["schema"] != PUBLIC_SCHEMA or type(value["publication_id"]) is not str or re.fullmatch(r"[0-9a-f]{32}", value["publication_id"]) is None:
            raise PublicDatasetError("invalid_public_record")
        if type(value["record_id"]) is not str or re.fullmatch(r"[0-9a-f]{64}", value["record_id"]) is None or value["assurance"] != PUBLIC_ASSURANCE:
            raise PublicDatasetError("invalid_public_record")
        _public_release_descriptor(value["descriptor"])
        if type(value["files"]) is not list or not value["files"]:
            raise PublicDatasetError("invalid_public_record")
        names: set[str] = set()
        sizes: dict[str, int] = {}
        for file in value["files"]:
            if type(file) is not dict or set(file) != {"path", "sha256", "size"}:
                raise PublicDatasetError("invalid_public_record")
            name = _logical_path(file["path"])
            if name in names or type(file["sha256"]) is not str or re.fullmatch(r"[0-9a-f]{64}", file["sha256"]) is None or type(file["size"]) is not int or file["size"] < 0:
                raise PublicDatasetError("invalid_public_record")
            names.add(name)
            if file["sha256"] in sizes and sizes[file["sha256"]] != file["size"]:
                raise PublicDatasetError("invalid_public_record")
            sizes[file["sha256"]] = file["size"]
        if any("/".join(name.split("/")[:index]) in names for name in names for index in range(1, len(name.split("/")))):
            raise PublicDatasetError("invalid_public_record")
        if value["record_id"] != public_record_sha256(value["descriptor"], value["files"]):
            raise PublicDatasetError("invalid_public_record")
        return copy.deepcopy(value)
    except (KeyError, ValueError, TypeError, RecursionError) as exc:
        raise PublicDatasetError("invalid_public_record") from exc
