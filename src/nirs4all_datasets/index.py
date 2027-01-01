"""The distributable, cross-language download contract: ``catalog/index.json`` (index schema 1.0).

One JSON file, derived from the git-tracked descriptors + manifests, that carries **everything a
resolver in any language needs** to turn a dataset id into a complete, version-pinned descriptor +
download contract:

* ``tier`` and the Dataverse ``instance`` / ``doi`` / ``dataset_version`` pin;
* the per-file download list (``name``, ``relpath``, ``sha256``, ``size``, Dataverse ``file_id``,
  ``directory_label``) — the frozen integrity contract;
* the ``origins`` (where open bytes can be fetched: Dataverse / Zenodo / figshare / url / script);
* the **tier-sanitized public descriptor** (``public_descriptor``), copied into native ``resolve``
  outputs so R/WASM/Rust clients can inspect sources/variables without a Python provider dependency
  while the bundled index still never leaks an anonymized identity.

This is the single contract the Rust acquisition core (``nirs4all-datasets-core``) and every language
binding read; the Python :func:`nirs4all_datasets.get` path consumes it too, which is what lets a
plain ``pip install`` resolve datasets with no git checkout. It is small (JSON), so it is shipped
bundled into each binding's package and/or fetched from the GitHub raw URL on demand (ETag-cached),
and it is **version-pinned**: the committed file at a release tag — together with each entry's
``dataset_version`` and every file's ``sha256`` — re-fetches the exact bytes of that release.

The serialization is the canonical-JSON form shared across the bindings (UTF-8, keys sorted by code
point, two-space indent, ``\\n`` endings, exactly one trailing newline) so the Rust core and the
Python writer agree byte-for-byte.
"""
from __future__ import annotations

import csv
import json
import re
from pathlib import Path, PurePosixPath
from typing import Any
from urllib.parse import quote, unquote, urlparse

import yaml

from nirs4all_datasets.manifest import processing_hash, read_manifest
from nirs4all_datasets.schema import DatasetDescriptor, FileRole, Manifest

# The index format version (independent of the package version and of the dataset schema version).
INDEX_SCHEMA = "1.0"
_DIRECT_FORMATS = {
    ".csv.gz": "csv_gz",
    ".csv": "csv",
    ".xlsx": "xlsx",
    ".xls": "xlsx",
    ".zip": "zip",
    ".mat": "mat",
    ".rda": "rda",
    ".rdata": "rda",
    ".rds": "rds",
    ".sqlite": "sqlite",
    ".db": "sqlite",
    ".spc": "spc",
    ".parquet": "parquet",
    ".json": "json",
    ".txt": "txt",
    ".jcamp": "jcamp_dx",
    ".jcm": "jcamp_dx",
    ".jdx": "jcamp_dx",
    ".dx": "jcamp_dx",
}

# JPL ECOSTRESS spectral library (https://speclib.jpl.nasa.gov). Its public "download" page serves
# one bundle per material category through a server-side ``orderall('<category>')`` action; the
# dataset id's second token is exactly that category token. We map the family to a structured
# ``jpl_ecostress`` route so resolvers stop seeing an opaque ``missing_delegate`` and instead get the
# provider, the verified category selector, and the public landing page.
_ECOSTRESS_DOWNLOAD_URL = "https://speclib.jpl.nasa.gov/download"
_ECOSTRESS_DATA_URL = "https://speclib.jpl.nasa.gov/ecospeclibdata"
_ECOSTRESS_HOST = "speclib.jpl.nasa.gov"
_ECOSTRESS_CATEGORIES = frozenset(
    {
        "lunar",
        "manmade",
        "meteorites",
        "mineral",
        "nonphotosyntheticvegetation",
        "rock",
        "soil",
        "vegetation",
        "water",
    }
)


def _file_contract(manifest: Manifest) -> list[dict[str, Any]]:
    """The per-file download contract for a manifest's CANONICAL files (the only fetchable bytes).

    ``directory_label`` is the POSIX parent of the relative path — the Dataverse ``directoryLabel`` the
    upload used — so a resolver can match a file by directory label + name (never bare basename, which
    would collide across ``raw/`` and ``canonical/sources/``).
    """
    files: list[dict[str, Any]] = []
    for fe in manifest.files:
        if fe.role is not FileRole.CANONICAL:
            continue
        rel = PurePosixPath(fe.path.replace("\\", "/"))
        files.append(
            {
                "name": rel.name,
                "relpath": str(rel),
                "directory_label": str(rel.parent) if str(rel.parent) != "." else "",
                "sha256": fe.sha256,
                "size": fe.size,
                "file_id": fe.file_id,
            }
        )
    return sorted(files, key=lambda f: f["relpath"])


def _origins(descriptor: DatasetDescriptor) -> list[dict[str, Any]]:
    """The origin sources a resolver may try (kind/mode/locator/access), in authored order."""
    return [
        {"kind": o.kind.value, "mode": o.mode.value, "locator": o.locator, "access": o.access.value}
        for o in descriptor.origin_sources
    ]


def _recipe_retrieval(descriptor: DatasetDescriptor) -> dict[str, Any]:
    """Include the packaged delegate exactly once for both YAML and installed descriptors."""
    data = descriptor.retrieval.model_dump(mode="json")
    if descriptor.tier.value == "public_origin":
        data["public_redistributable"] = False
    if any(route.id == "public_origin_recipe" for route in descriptor.retrieval.routes):
        return data
    recipes = Path(__file__).with_name("public_pull") / "registry.json"
    if descriptor.tier.value in {"public", "public_origin"} and recipes.is_file():
        recipe = json.loads(recipes.read_text(encoding="utf-8"))["datasets"].get(descriptor.id)
        if recipe:
            conditional = recipe.get("requires_guestbook_response", False)
            delegate = f"nirs4all_datasets.public_pull.{recipe['module']}"
            route = {"id": "public_origin_recipe", "priority": 1, "access": "manual" if conditional else "open", "method": "delegate", "provider": "script",
                     "locator": delegate, "automated_download_allowed": not conditional, "redistribution_allowed": False, "resources": [],
                     "canonicalization": {"engine": "delegate", "recipe_id": descriptor.id, "recipe_version": recipe["recipe_version"], "delegate": delegate,
                                          "expected_layout": "nirs4all canonical v1", "notes": "Packaged Python orchestration downloads original public resources through the native acquisition core and invokes existing Rust readers."}}
            return {**data, "status": "manual_only" if conditional else "raw_reproducible", "canonical_hosted": False, "public_retrievable": not conditional,
                    "routes": [route, *data["routes"]], "blockers": ["Harvard requires an explicitly supplied guestbook_response; personal responses are never fabricated"] if conditional else [],
                    "notes": f"Original-source recipe is bundled with the Python package; representation={recipe['representation']}. Original canonical-file checksums do not identify freshly reassembled bytes."}
    return data


def _retrieval(root: str | Path, descriptor: DatasetDescriptor) -> dict[str, Any]:
    """The explicit user-side retrieval plan, separate from raw provenance origins."""
    data = _recipe_retrieval(descriptor)
    if data["routes"]:
        return data

    routes = _synthetic_raw_routes(root, descriptor)
    missing_converters = _missing_shared_converters(root, descriptor)
    if routes:
        incomplete = any("required manifest resources lack a direct download URL" in (route.get("notes") or "") for route in routes)
        native_assembler = any(
            (route.get("canonicalization") or {}).get("engine") == "rust_recipe"
            and (route.get("canonicalization") or {}).get("recipe_id") == "jpl_ecostress_spectrum_txt_v1"
            and all(resource.get("format") == "ecostress_spectrum_txt" for resource in route.get("resources", []) if resource.get("required", True))
            for route in routes
        )
        missing_active_converters = [] if native_assembler else missing_converters
        return {
            **data,
            "status": "missing_delegate" if missing_active_converters or incomplete else "raw_reproducible",
            "public_retrievable": True,
            "public_redistributable": False,
            "canonical_hosted": False,
            "routes": routes,
            "blockers": [f"missing shared conversion script: {name}" for name in missing_active_converters]
            + (["required manifest resources lack a direct download URL; select or supply the original files"] if incomplete else []),
            "notes": data.get("notes") or "Generated from open raw origin_sources; retrieved bytes still need canonicalization.",
        }

    has_open_raw = any(
        origin.access.value == "open" and origin.mode.value == "raw" and origin.kind.value != "script"
        for origin in descriptor.origin_sources
    )
    has_script = any(origin.kind.value == "script" for origin in descriptor.origin_sources)
    if has_open_raw:
        eco_routes = _ecostress_routes(descriptor)
        if eco_routes:
            category = eco_routes[0]["resources"][0]["selector"]["value"]
            return {
                **data,
                "status": "missing_delegate",
                "public_retrievable": True,
                "public_redistributable": False,
                "canonical_hosted": False,
                "routes": eco_routes,
                "blockers": [
                    f"JPL ECOSTRESS category bundle route identified (provider=jpl_ecostress, category={category}); blocked on "
                    "confirming the public bulk-order endpoint and adding the ECOSTRESS canonicalization recipe before automatic retrieval",
                ] + [f"missing shared conversion script: {name}" for name in missing_converters],
                "notes": data.get("notes") or "ECOSTRESS spectra are publicly reachable per material category; redistribution rights are not cleared.",
            }
        return {
            **data,
            "status": "missing_delegate" if has_script else "blocked_parser",
            "public_retrievable": True,
            "public_redistributable": False,
            "blockers": ["open raw origin exists, but it needs a curated adapter/delegate before automatic retrieval"]
            + [f"missing shared conversion script: {name}" for name in missing_converters],
        }

    manual_origins = [origin for origin in descriptor.origin_sources if origin.access.value == "manual" and origin.kind.value != "script"]
    if manual_origins:
        manual_routes = [
            {"id": f"manual_{i:03d}", "priority": 100 + i, "access": "manual", "method": "manual",
             "provider": "manual", "locator": origin.locator, "automated_download_allowed": False, "resources": []}
            for i, origin in enumerate(manual_origins, 1)
            if urlparse(origin.locator).scheme in {"http", "https"}
        ]
        return {
            **data,
            "status": "manual_only",
            "routes": manual_routes,
            "public_retrievable": False,
            "public_redistributable": False,
            "blockers": ["only manual/click-through origins are declared"]
            + [f"missing shared conversion script: {name}" for name in missing_converters],
        }

    if descriptor.tier.value in {"private", "anonymized"}:
        return {
            **data,
            "status": "token_required",
            "public_retrievable": False,
            "public_redistributable": False,
            "blockers": ["no open machine-actionable raw route; contact the provider or select an authorized project server"],
        }

    if missing_converters:
        # A conversion script is not itself a source of original files.
        script_only = descriptor.tier.value == "public_origin" and all(origin.kind.value == "script" for origin in descriptor.origin_sources)
        status = "documented_only" if script_only else "missing_delegate"
        return {**data, "status": status, "blockers": [f"missing shared conversion script: {name}" for name in missing_converters]}
    return data


def _missing_shared_converters(root: str | Path, descriptor: DatasetDescriptor) -> list[str]:
    """Report literal shared converter dependencies, without executing source scripts."""
    source_relpath = descriptor.generation.source_relpath if descriptor.generation else None
    leaf = Path(root) / "NIRS DB" / (source_relpath or f"v2.0/{descriptor.id}")
    script = leaf / "source_to_standard.py"
    if not script.is_file():
        # The authoritative source tree is intentionally excluded from Git and wheels.
        # Use its tracked audit when rebuilding the index in CI or a fresh checkout.
        audit_path = Path(root) / "catalog" / "source_audit.json"
        if audit_path.is_file():
            audit = json.loads(audit_path.read_text(encoding="utf-8"))
            for entry in audit.get("datasets", []):
                if entry.get("id") == descriptor.id:
                    return sorted(entry.get("missing_shared_converters", []))
        return []
    text = script.read_text(encoding="utf-8", errors="replace")
    names = sorted(set(re.findall(r"\bconvert_[A-Za-z0-9_]+\.py\b", text)))
    return [name for name in names if not any((base / name).is_file() for base in (leaf, leaf.parent, leaf.parent.parent))]


def _ecostress_category(descriptor: DatasetDescriptor) -> str | None:
    """Return the JPL ECOSTRESS material category for a descriptor, or ``None`` if it is not one.

    A descriptor qualifies only when it declares an open raw ``url`` origin on the JPL ECOSTRESS host
    *and* its id's second token is a known category (e.g. ``ecostress_lunar_tir_2124points`` -> ``lunar``).
    Both conditions must hold, so this never fires for non-ECOSTRESS datasets.
    """
    on_jpl_host = any(
        origin.access.value == "open"
        and origin.mode.value == "raw"
        and origin.kind.value == "url"
        and urlparse(origin.locator).netloc.endswith(_ECOSTRESS_HOST)
        for origin in descriptor.origin_sources
    )
    if not on_jpl_host:
        return None
    parts = descriptor.id.split("_")
    category = parts[1] if len(parts) > 1 else ""
    return category if category in _ECOSTRESS_CATEGORIES else None


def _ecostress_routes(descriptor: DatasetDescriptor) -> list[dict[str, Any]]:
    """Build the structured ``jpl_ecostress`` retrieval route for an ECOSTRESS descriptor.

    The route pins the provider, the verified per-material category selector, and the public download
    landing page. The bundle is one ZIP of per-sample spectrum ``.txt`` files; turning those into the
    descriptor's specific per-axis matrix is the ECOSTRESS family recipe and stays a ``delegate``.
    """
    category = _ecostress_category(descriptor)
    if category is None:
        return []
    script = next((origin.locator for origin in descriptor.origin_sources if origin.kind.value == "script"), None)
    citation = next((pub.doi for pub in descriptor.publications if pub.doi), None) or descriptor.citation
    route: dict[str, Any] = {
        "id": "jpl_ecostress",
        "priority": 40,
        "access": "open",
        "method": "raw_retrieve",
        "provider": "jpl_ecostress",
        "locator": _ECOSTRESS_DOWNLOAD_URL,
        "landing_url": _ECOSTRESS_DOWNLOAD_URL,
        "automated_download_allowed": False,
        "redistribution_allowed": False,
        "citation": citation,
        "resources": [
            {
                "id": f"{category}_bundle",
                "role": "archive",
                "required": True,
                "selector": {"kind": "api_file_name", "value": category},
                "file_name": f"ecostress_{category}.zip",
                "format": "zip",
                "unpack": {"archive": True, "members": []},
            }
        ],
        "canonicalization": {
            "engine": "delegate",
            "delegate": script or "source_to_standard.py",
            "notes": "ECOSTRESS category bundle (per-sample spectrum .txt files) -> per-axis matrix is the ECOSTRESS family recipe; not executed by raw retrieval.",
        },
        "notes": (
            f"JPL ECOSTRESS spectral library bundle for the '{category}' material category "
            f"(orderall('{category}') on {_ECOSTRESS_DOWNLOAD_URL}). The exact bulk-order endpoint "
            "must be confirmed before automatic fetch."
        ),
    }
    return [route]


def _synthetic_raw_routes(root: str | Path, descriptor: DatasetDescriptor) -> list[dict[str, Any]]:
    """Generate safe raw-retrieval routes from open origins until descriptors are curated."""
    manifest_routes = _raw_manifest_routes(root, descriptor)
    if manifest_routes:
        return manifest_routes
    script = next((origin.locator for origin in descriptor.origin_sources if origin.kind.value == "script"), None)
    routes: list[dict[str, Any]] = []
    for i, origin in enumerate(descriptor.origin_sources, start=1):
        if origin.access.value != "open" or origin.mode.value != "raw":
            continue
        provider = origin.kind.value
        if provider == "url":
            resource = _direct_url_resource(origin.locator)
            if resource is None:
                continue
            resources = [resource]
        elif provider in {"zenodo", "figshare", "dataverse"}:
            resources = []  # the Rust retriever enumerates provider files at runtime.
        else:
            continue
        route: dict[str, Any] = {
            "id": f"origin_{i:03d}",
            "priority": 100 + i,
            "access": "open",
            "method": "raw_retrieve",
            "provider": provider,
            "locator": origin.locator,
            "landing_url": origin.locator if provider == "url" and not resources else None,
            "automated_download_allowed": True,
            "redistribution_allowed": False,
            "resources": resources,
        }
        canonicalization = _canonicalization_for_resources(resources, script)
        if canonicalization is not None:
            route["canonicalization"] = canonicalization
        routes.append(route)
    # These OSSL releases explicitly list the assay, spectral and site tables
    # as a single input inventory. Independent URLs and DOIs can be alternatives.
    if descriptor.id.startswith("ossl_") and len(routes) == 3 and all(route["provider"] == "url" for route in routes):
        bucket = "https://storage.googleapis.com/soilspec4gg-public/"
        tables = (
            ("ossl_soillab_L1", "ossl_visnir_L0", "ossl_soilsite_L0"),
            ("neospectra_soillab", "neospectra_nir", "neospectra_soilsite"),
        )
        urls = {route["locator"] for route in routes}
        if any(urls == {f"{bucket}{table}_v1.2.csv.gz" for table in inventory} for inventory in tables):
            resources = [route["resources"][0] for route in routes]
            for position, resource in enumerate(resources, start=1):
                resource["id"] = _resource_id(resource["file_name"], position)
            return [{**routes[0], "resources": resources}]
    return routes


def _raw_manifest_routes(root: str | Path, descriptor: DatasetDescriptor) -> list[dict[str, Any]]:
    """Generate direct raw routes from NIRS DB raw_manifest.csv without executing scripts."""
    if not any(
        origin.access.value == "open" and origin.mode.value == "raw" and origin.kind.value != "script"
        for origin in descriptor.origin_sources
    ):
        return []
    root_path = Path(root)
    path = root_path / "datasets" / descriptor.id / "raw" / "raw_manifest.csv"
    if not path.exists():
        source_relpath = descriptor.generation.source_relpath if descriptor.generation else None
        path = root_path / "NIRS DB" / (source_relpath or f"v2.0/{descriptor.id}") / "raw_manifest.csv"
    if not path.exists():
        return []
    resources: list[dict[str, Any]] = []
    seen: set[str] = set()
    unresolved_required = False
    with path.open(newline="", encoding="utf-8", errors="replace") as handle:
        for row in csv.DictReader(handle, delimiter=";"):
            raw_url = (row.get("file_url") or row.get("source_path_or_url") or row.get("source_url") or row.get("source_file") or "").strip()
            name = (row.get("file_name") or row.get("raw_resource") or "").strip() or unquote(PurePosixPath(urlparse(raw_url).path).name) or f"resource_{len(resources) + 1:03d}"
            url = _raw_manifest_resource_url(descriptor, raw_url, name, explicit_file_url=bool((row.get("file_url") or "").strip()))
            if url is None:
                if (row.get("used_for_conversion") or row.get("required_for_rebuild") or "").lower() not in {"no", "false", "0"}:
                    unresolved_required = True
                continue
            if url in seen:
                continue
            seen.add(url)
            fmt = _raw_manifest_format(descriptor, name) or "unknown"
            resource: dict[str, Any] = {
                "id": _resource_id(name, len(resources) + 1),
                "role": "spectra" if fmt == "ecostress_spectrum_txt" else _resource_role(row),
                "required": (row.get("used_for_conversion") or row.get("required_for_rebuild") or "").lower() not in {"no", "false", "0"},
                "selector": {"kind": "direct_url", "value": url},
                "file_name": name,
                "format": fmt,
            }
            size = _int_or_none(row.get("file_size_bytes") or row.get("expected_size_bytes") or row.get("size_bytes"))
            if size is not None:
                resource["size"] = size
            sha = (row.get("sha256_or_partial_hash") or row.get("sha256") or (row.get("checksum") if (row.get("checksum_type") or "").lower() == "sha256" else "") or "").strip().lower().removeprefix("sha256:")
            if re.fullmatch(r"[0-9a-f]{64}", sha):
                resource["sha256"] = sha
            resources.append(resource)
    if not resources:
        return []
    script = next((origin.locator for origin in descriptor.origin_sources if origin.kind.value == "script"), None)
    route: dict[str, Any] = {
        "id": "nirs_db_raw_manifest",
        "priority": 50,
        "access": "open",
        "method": "raw_retrieve",
        "provider": "url",
        "locator": resources[0]["selector"]["value"],
        "automated_download_allowed": True,
        "redistribution_allowed": False,
        "resources": resources,
        "notes": "Generated from NIRS DB raw_manifest.csv; scripts are not executed."
        + (" Some required manifest resources lack a direct download URL." if unresolved_required else ""),
    }
    canonicalization = _canonicalization_for_resources(resources, script)
    if canonicalization is not None:
        route["canonicalization"] = canonicalization
    return [route]


def _raw_manifest_resource_url(descriptor: DatasetDescriptor, raw_url: str, file_name: str, *, explicit_file_url: bool = False) -> str | None:
    """Return a machine-downloadable URL for a raw_manifest row."""
    if raw_url.startswith(("http://", "https://")):
        parsed = urlparse(raw_url)
        # File endpoints without extensions (e.g. Figshare and Zenodo API content)
        # must be distinguished from repository landing pages and API listings.
        if (
            explicit_file_url
            or _format_from_name(unquote(PurePosixPath(parsed.path).name))
            or re.search(r"/(?:files/\d+|files/[^/]+/content)$", parsed.path)
            or (parsed.netloc == "webbook.nist.gov" and parsed.path == "/cgi/cbook.cgi" and "JCAMP=" in parsed.query)
        ):
            return raw_url
    if _ecostress_category(descriptor) is not None and file_name.endswith(".spectrum.txt"):
        return f"{_ECOSTRESS_DATA_URL}/{quote(file_name)}"
    return None


def _raw_manifest_format(descriptor: DatasetDescriptor, file_name: str) -> str | None:
    if _ecostress_category(descriptor) is not None and file_name.endswith(".spectrum.txt"):
        return "ecostress_spectrum_txt"
    return _format_from_name(file_name)


def _canonicalization_for_resources(resources: list[dict[str, Any]], script: str | None) -> dict[str, Any] | None:
    """Pick the Rust preparation engine declared for a synthetic raw route."""
    formats = {str(r.get("format") or "unknown") for r in resources}
    native = formats & {"jcamp_dx", "spc", "mat", "rda", "rds", "openspecy_rds"}
    tabular = formats & {"csv", "csv_gz", "txt"}
    if "ecostress_spectrum_txt" in formats:
        notes = (
            "Rust preparation parses ECOSTRESS spectrum text headers and X/Y values "
            "and assembles a dataset-level canonical payload; equivalence to the original standardized X/Y/M output has not been established."
        )
        engine = "rust_recipe"
        recipe_id = "jpl_ecostress_spectrum_txt_v1"
    elif native:
        notes = "Rust preparation decodes native spectra with nirs4all-formats."
        engine = "nirs4all_formats"
        recipe_id = None
    elif tabular:
        notes = "Rust preparation reads tabular resources with nirs4all-io."
        engine = "nirs4all_io"
        recipe_id = None
    elif script is None:
        return None
    else:
        notes = "NIRS DB compatibility script; not executed by raw retrieval."
        engine = "delegate"
        recipe_id = None
    out: dict[str, Any] = {"engine": engine, "notes": notes}
    if recipe_id is not None:
        out["recipe_id"] = recipe_id
        out["recipe_version"] = "1.0.0"
    if script is not None:
        out["delegate"] = script
        if engine == "rust_recipe" and recipe_id == "jpl_ecostress_spectrum_txt_v1":
            out["notes"] += " The NIRS DB script is retained as provenance/fallback, not as the active assembler."
        elif engine != "delegate":
            out["notes"] += (
                " Dataset-specific assembly remains delegated until a Rust recipe is curated; "
                "the NIRS DB script is retained as provenance/fallback."
            )
    return out


def _resource_id(file_name: str, n: int) -> str:
    stem = PurePosixPath(file_name).name.rsplit(".", 1)[0].lower()
    slug = re.sub(r"[^a-z0-9]+", "_", stem).strip("_")
    return slug or f"resource_{n:03d}"


def _resource_role(row: dict[str, str | None]) -> str:
    role = (row.get("file_role") or row.get("category") or "").lower()
    if "metadata" in role:
        return "metadata"
    if "license" in role:
        return "license"
    if "readme" in role:
        return "readme"
    if "split" in role:
        return "split"
    return "raw"


def _int_or_none(value: str | None) -> int | None:
    if value is None or value.strip() == "":
        return None
    try:
        return int(value)
    except ValueError:
        return None


def _direct_url_resource(locator: str) -> dict[str, Any] | None:
    parsed = urlparse(locator)
    if parsed.scheme not in {"http", "https"}:
        return None
    name = unquote(PurePosixPath(parsed.path).name)
    fmt = _format_from_name(name)
    if name == "" or fmt is None:
        return None
    return {
        "id": "resource",
        "role": "raw",
        "required": True,
        "selector": {"kind": "direct_url", "value": locator},
        "file_name": name,
        "format": fmt,
    }


def _format_from_name(name: str) -> str | None:
    lower = name.lower()
    for suffix, fmt in _DIRECT_FORMATS.items():
        if lower.endswith(suffix):
            return fmt
    return None


def index_entry(root: str | Path, descriptor: DatasetDescriptor) -> dict[str, Any]:
    """Build one index entry from a descriptor + its manifest (sanitized to the public/anonymized view).

    Every field is derived from the **public** descriptor (``public_descriptor``): for the anonymized
    tier the variable names are masked and identifying free text is removed, so the bundled index leaks
    nothing. Private-tier descriptors are shown in full (private gates the *bytes*, not the metadata) —
    exactly the policy the catalog index and the static site already apply.
    """
    from nirs4all_datasets.qualify.anonymize import public_descriptor  # lazy: keep `import index` light
    from nirs4all_datasets.schema import Tier

    pub = public_descriptor(descriptor)
    manifest_path = Path(root) / "datasets" / descriptor.id / "manifest.json"
    manifest = read_manifest(manifest_path) if manifest_path.exists() else None

    dv = pub.dataverse
    doi = dv.doi or (manifest.doi if manifest else None)
    dataset_version = dv.dataset_version or (manifest.dataset_version if manifest else None)
    # A descriptor correction invalidates the historical byte contract. The original-source
    # recipe will publish hashes for its freshly assembled representation in its cache marker.
    files = _file_contract(manifest) if manifest and manifest.processing_hash == processing_hash(descriptor) else []
    origins = _origins(pub)
    retrieval = _retrieval(root, pub)

    # The anonymized tier hides *what* a dataset is, so the PUBLIC index must not leak its
    # acquisition pointers either: a DOI / origin locator resolves to the named dataset, and a
    # Dataverse file id is tied to it. Strip them here (the file SHA-256 contract stays, for
    # display/integrity). Fetching an anonymized dataset is token-gated and uses the real,
    # locally-known descriptor (see access._resolved_contract), never this public index.
    if pub.tier is Tier.ANONYMIZED:
        doi = None
        dataset_version = None
        origins = []
        files = [{**f, "file_id": None} for f in files]
        retrieval = {
            "schema_version": "1.0",
            "status": "token_required",
            "canonical_hosted": False,
            "routes": [],
            "blockers": ["anonymized acquisition pointers are hidden in the public index"],
            "public_retrievable": False,
            "public_redistributable": False,
            "notes": None,
        }

    descriptor_dump = pub.model_dump(mode="json")
    # Keep additive optional defaults out of historical cross-language contracts.
    # Variable serialization already omits undeclared dialect defaults. Explicit ones
    # override source schemas and enter the processing and recipe hashes, so keep them.
    defaults: dict[str, object] = {"semantic_role": None, "original_name": None, "equivalent_to": None, "derived_from": []}
    for variable in descriptor_dump.get("variables", []):
        for key, value in defaults.items():
            if variable.get(key) == value:
                variable.pop(key, None)
    descriptor_dump["retrieval"] = retrieval

    return {
        "tier": pub.tier.value,
        "dataverse": {"instance": dv.instance, "doi": doi, "dataset_version": dataset_version},
        "files": files,
        "origins": origins,
        "retrieval": retrieval,
        "descriptor": descriptor_dump,
    }


def build_index(root: str | Path, *, write: bool = True) -> dict[str, Any]:
    """Assemble (and optionally write) ``catalog/index.json`` — the cross-language download contract.

    One entry per descriptor under ``<root>/catalog/datasets``, keyed by dataset id, each enriched with
    its manifest's canonical-file contract. Deterministic and import-light (no numpy/pandas/nirs4all),
    so it regenerates in the green gate alongside ``catalog/datasets.yaml``.
    """
    from nirs4all_datasets.catalog import descriptor_paths

    root = Path(root)
    datasets: dict[str, Any] = {}
    for path in descriptor_paths(root):
        descriptor = DatasetDescriptor(**(yaml.safe_load(path.read_text(encoding="utf-8")) or {}))
        datasets[descriptor.id] = index_entry(root, descriptor)

    index = {"schema": INDEX_SCHEMA, "n_datasets": len(datasets), "datasets": datasets}
    if write:
        out = root / "catalog" / "index.json"
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(json.dumps(index, indent=2, sort_keys=True, ensure_ascii=False) + "\n", encoding="utf-8")
    return index


def load_index(source: str | Path = ".") -> dict[str, Any]:
    """Read a registry index, falling back to the index shipped in the installed wheel."""
    path = Path(source)
    if path.is_dir() or (not path.exists() and path.suffix.lower() != ".json"):
        path = path / "catalog" / "index.json"
        if not path.is_file():
            from importlib.metadata import distribution

            packaged = Path(str(distribution("nirs4all-datasets").locate_file("catalog/index.json")))
            checkout = Path(__file__).resolve().parents[2] / "catalog" / "index.json"
            path = checkout if checkout.is_file() else packaged
    data: dict[str, Any] = json.loads(path.read_text(encoding="utf-8"))
    return data


def resolve(index: dict[str, Any], dataset_id: str) -> dict[str, Any]:
    """Return the download contract entry for ``dataset_id`` from a loaded index.

    Raises:
        KeyError: If the index has no entry for ``dataset_id``.
    """
    datasets = index.get("datasets", {})
    if dataset_id not in datasets:
        raise KeyError(f"dataset {dataset_id!r} is not in the index ({len(datasets)} datasets).")
    entry: dict[str, Any] = datasets[dataset_id]
    return entry
