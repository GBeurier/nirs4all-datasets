#!/usr/bin/env python3
"""Fail closed when Datasets manifests, locks, or upstream releases drift.

The normal check is offline and verifies that every tracked consumer surface is
consistent with the exact source train declared in ``release/train-v1.toml``:
manifests depend on the sibling owners within a minor series, with Python
patch floors declared where needed. Cargo lockfiles resolve the exact Rust train.
``--release`` additionally checks the contract schema and release tag.  ``--check-registry``
proves that each required upstream crate/version is actually on crates.io; it is
intended for publishing jobs, not ordinary development CI.
"""

from __future__ import annotations

import argparse
import os
import re
import sys
import tomllib
import urllib.error
import urllib.parse
import urllib.request
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

_REQ_RE = re.compile(r"^(?P<name>[A-Za-z0-9_.-]+)>=(?P<floor>[0-9]+\.[0-9]+(?:\.[0-9]+)?),<(?P<ceiling>[0-9]+(?:\.[0-9]+)?)$")
_PROJECT_LICENSE = "CECILL-2.1 OR AGPL-3.0-or-later"
_R_PROJECT_LICENSE = "CeCILL-2.1 | AGPL (>= 3)"
_BINDING_MANIFESTS = ("bindings/python/Cargo.toml", "bindings/wasm/Cargo.toml")
_REQUIRED_LICENSE_FILES = (
    "LICENSE",
    "LICENSES/AGPL-3.0-or-later.txt",
    "LICENSES/CeCILL-2.1.txt",
    "LICENSES/COMMERCIAL-LICENSE.md",
    "LICENSES/COMMERCIAL-LICENSE_FR.md",
)


@dataclass
class CheckResult:
    """Collected release-train diagnostics."""

    checked: list[str] = field(default_factory=list)
    errors: list[str] = field(default_factory=list)

    def expect(self, label: str, actual: object, expected: object) -> None:
        """Record one exact-value assertion without aborting the whole audit."""
        self.checked.append(f"{label} = {actual!s}")
        if actual != expected:
            self.errors.append(f"{label}: found {actual!r}, expected {expected!r}")


def _toml(path: Path) -> dict[str, Any]:
    with path.open("rb") as handle:
        return tomllib.load(handle)


def _dependency_version(value: object, *, label: str) -> str:
    if not isinstance(value, dict) or not isinstance(value.get("version"), str):
        raise ValueError(f"{label} must be a dependency table with an explicit version")
    return str(value["version"])


def _package_version(lock: dict[str, Any], name: str, *, label: str) -> str:
    versions = {entry.get("version") for entry in lock.get("package", []) if entry.get("name") == name}
    versions.discard(None)
    if len(versions) != 1:
        rendered = ", ".join(sorted(str(version) for version in versions)) or "missing"
        raise ValueError(f"{label}: expected exactly one {name!r} package, found {rendered}")
    return str(versions.pop())


def _check_formats_lock(result: CheckResult, label: str, lock: dict[str, Any], direct: str, io_registry: dict[str, str]) -> None:
    packages = lock["package"]
    for name in ("nirs4all-formats", "nirs4all-formats-core"):
        io_owner = name.replace("formats", "io")
        owners = [entry for entry in packages if entry["name"] == io_owner]
        expected = [(direct, "path")]
        if owners:
            transitive = io_registry[name]
            expected.append((transitive, "crates.io"))
            result.expect(
                f"{label} {io_owner} uses registry {name}",
                [dep for entry in owners for dep in entry["dependencies"] if dep.split()[0] == name],
                [f"{name} {transitive}"],
            )
        sources = {None: "path", "registry+https://github.com/rust-lang/crates.io-index": "crates.io"}
        actual = [
            (entry["version"], sources.get(entry.get("source"), entry.get("source")))
            for entry in packages
            if entry["name"] == name
        ]
        result.expect(f"{label} {name} versions and sources", sorted(actual), sorted(expected))


def minor_range(version: str) -> str:
    """Return a Cargo requirement restricted to one tested minor series."""
    major, minor = (int(part) for part in version.split(".")[:2])
    return f"0.{minor}" if major == 0 else f">={major}.{minor}, <{major}.{minor + 1}"


def python_minor_range(version: str, *, floor: str | None = None) -> str:
    """Return the PEP 440 range restricted to one tested minor series."""
    major, minor = (int(part) for part in version.split(".")[:2])
    minimum = floor or f"{major}.{minor}"
    ceiling = f"{major}.{minor + 1}"
    return f">={minimum},<{ceiling}"


def _python_extra_versions(pyproject: dict[str, Any], extra: str = "io") -> dict[str, str]:
    values = pyproject.get("project", {}).get("optional-dependencies", {}).get(extra, [])
    parsed: dict[str, str] = {}
    for value in values:
        if not isinstance(value, str):
            continue
        match = _REQ_RE.fullmatch(value)
        if match:
            parsed[match.group("name").lower().replace("_", "-")] = f">={match.group('floor')},<{match.group('ceiling')}"
    return parsed


def check_tree(root: Path, *, enforce_contract: bool) -> tuple[CheckResult, dict[str, Any], dict[str, str]]:
    """Check tracked manifests and lockfiles, optionally against the V1 contract."""
    result = CheckResult()
    cargo = _toml(root / "Cargo.toml")
    pyproject = _toml(root / "pyproject.toml")
    contract = _toml(root / "release" / "train-v1.toml")

    workspace_version = str(cargo["workspace"]["package"]["version"])
    dependencies = cargo["workspace"]["dependencies"]
    train = contract.get("dependencies", {})
    upstream = {name: str(train[name]) for name in ("nirs4all-formats", "nirs4all-io")}
    for name, version in upstream.items():
        result.expect(
            f"Cargo.toml {name} minor range",
            _dependency_version(dependencies[name], label=f"Cargo.toml {name}"),
            minor_range(version),
        )

    result.expect("pyproject.toml project.version", pyproject["project"]["version"], workspace_version)
    result.expect("release/train-v1.toml release_version", contract.get("release_version"), workspace_version)
    result.expect("pyproject.toml project.license", pyproject["project"].get("license"), _PROJECT_LICENSE)
    result.expect("Cargo.toml workspace.package.license", cargo["workspace"]["package"].get("license"), _PROJECT_LICENSE)
    license_patterns = pyproject["project"].get("license-files", [])
    result.expect(
        "pyproject.toml commercial license packaging",
        "LICENSES/COMMERCIAL-LICENSE*.md" in license_patterns,
        True,
    )
    for relative in _REQUIRED_LICENSE_FILES:
        result.expect(f"license file {relative}", (root / relative).is_file(), True)
    for relative in _BINDING_MANIFESTS:
        result.expect(f"{relative} package.license", _toml(root / relative)["package"].get("license"), _PROJECT_LICENSE)
    description = (root / "bindings/r/nirs4alldatasets/DESCRIPTION").read_text(encoding="utf-8")
    r_license = re.search(r"^License:\s*(.+)$", description, re.MULTILINE)
    result.expect("R DESCRIPTION License", r_license.group(1).strip() if r_license else None, _R_PROJECT_LICENSE)
    result.expect(
        "Cargo.toml nirs4all-datasets-core dependency",
        _dependency_version(dependencies["nirs4all-datasets-core"], label="Cargo.toml nirs4all-datasets-core"),
        workspace_version,
    )

    extra_versions = _python_extra_versions(pyproject)
    python_floors = contract.get("python_floors", {})
    for name, version in upstream.items():
        result.expect(f"pyproject.toml io extra {name}", extra_versions.get(name), python_minor_range(version, floor=python_floors.get(name)))

    for extra, name in (("methods", "nirs4all-methods"), ("nirs4all", "nirs4all")):
        requirement = _python_extra_versions(pyproject, extra).get(name)
        match = _REQ_RE.fullmatch(name + requirement) if requirement else None
        expected = python_minor_range(match.group("floor")) if match else None
        actual = f">={'.'.join(match.group('floor').split('.')[:2])},<{match.group('ceiling')}" if match else requirement
        result.expect(f"pyproject.toml {extra} extra {name} tested series", actual, expected or "a bounded minor series")

    lock_specs = {
        "Cargo.lock": {
            "nirs4all-datasets-core": workspace_version,
            "nirs4all-io": upstream["nirs4all-io"],
            "nirs4all-io-core": upstream["nirs4all-io"],
        },
        "bindings/python/Cargo.lock": {
            "nirs4all-datasets-core": workspace_version,
            "nirs4all-datasets-py": workspace_version,
            "nirs4all-io": upstream["nirs4all-io"],
            "nirs4all-io-core": upstream["nirs4all-io"],
        },
        "bindings/wasm/Cargo.lock": {
            "nirs4all-datasets-core": workspace_version,
            "nirs4all-datasets-wasm": workspace_version,
            "nirs4all-io-core": upstream["nirs4all-io"],
        },
    }
    for relative, packages in lock_specs.items():
        lock = _toml(root / relative)
        _check_formats_lock(result, relative, lock, upstream["nirs4all-formats"], contract["io_registry_dependencies"])
        for name, expected in packages.items():
            try:
                actual = _package_version(lock, name, label=relative)
            except ValueError as exc:
                result.errors.append(str(exc))
                continue
            result.expect(f"{relative} {name}", actual, expected)

    python_manifest = _toml(root / "bindings/python/Cargo.toml")
    result.expect(
        "Python binding nirs4all-formats minor range",
        _dependency_version(python_manifest["dependencies"]["nirs4all-formats"], label="Python binding nirs4all-formats"),
        minor_range(upstream["nirs4all-formats"]),
    )

    r_manifest = _toml(root / "bindings/r/nirs4alldatasets/src/rust/Cargo.toml")
    r_dependencies = r_manifest["workspace"]["dependencies"]
    result.expect("R vendored zip dependency/features", r_dependencies.get("zip"), dependencies.get("zip"))
    result.expect("R vendored workspace version", r_manifest["workspace"]["package"]["version"], workspace_version)
    result.expect(
        "R vendored nirs4all-datasets-core",
        _dependency_version(r_dependencies["nirs4all-datasets-core"], label="R nirs4all-datasets-core"),
        workspace_version,
    )
    for name, version in upstream.items():
        result.expect(f"R vendored {name}", _dependency_version(r_dependencies[name], label=f"R {name}"), minor_range(version))
        result.expect(f"R vendored {name}-core", _dependency_version(r_dependencies[f"{name}-core"], label=f"R {name}-core"), minor_range(version))

    if enforce_contract:
        result.expect("release/train-v1.toml schema_version", contract.get("schema_version"), 1)

        tag = os.environ.get("GITHUB_REF_NAME", "")
        if tag.startswith("v"):
            result.expect("release tag", tag[1:], workspace_version)

    return result, contract, upstream


def check_crates_io(result: CheckResult, contract: dict[str, Any]) -> None:
    """Require an exact crates.io release for each contract registry package."""
    names = contract.get("registries", {}).get("crates_io", [])
    if not isinstance(names, list):
        result.errors.append("release/train-v1.toml registries.crates_io must be a list")
        return
    versions = {**contract.get("dependencies", {}), **contract.get("prerequisites", {})}
    for name in ("nirs4all-formats", "nirs4all-io"):
        if name in versions:
            versions[f"{name}-core"] = versions[name]
    registry_targets = [(name, versions.get(name)) for name in names]
    registry_targets.extend(contract.get("io_registry_dependencies", {}).items())
    for name, version in dict.fromkeys(registry_targets):
        if not isinstance(version, str):
            result.errors.append(f"release/train-v1.toml registry package {name!r} has no target version")
            continue
        encoded_name = urllib.parse.quote(name, safe="")
        encoded_version = urllib.parse.quote(version, safe="")
        url = f"https://crates.io/api/v1/crates/{encoded_name}/{encoded_version}"
        request = urllib.request.Request(url, headers={"User-Agent": "nirs4all-datasets-release-train/1"})
        try:
            with urllib.request.urlopen(request, timeout=20) as response:
                if response.status != 200:
                    raise OSError(f"HTTP {response.status}")
        except (OSError, urllib.error.URLError) as exc:
            result.errors.append(f"crates.io {name}@{version}: unavailable ({exc})")
        else:
            result.checked.append(f"crates.io {name}@{version} = published")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[1])
    parser.add_argument("--release", action="store_true", help="enforce the exact release/train-v1.toml target")
    parser.add_argument("--check-registry", action="store_true", help="require exact upstream crates on crates.io")
    args = parser.parse_args(argv)

    try:
        result, contract, _ = check_tree(args.root.resolve(), enforce_contract=args.release)
        if args.check_registry:
            if not args.release:
                result.errors.append("--check-registry requires --release")
            else:
                check_crates_io(result, contract)
    except (KeyError, OSError, tomllib.TOMLDecodeError, TypeError, ValueError) as exc:
        print(f"FAIL: cannot inspect release train: {exc}", file=sys.stderr)
        return 2

    for line in result.checked:
        print(f"OK: {line}")
    if result.errors:
        print(f"HOLD: {len(result.errors)} release-train blocker(s):", file=sys.stderr)
        for error in result.errors:
            print(f"  - {error}", file=sys.stderr)
        return 1
    suffix = " for the declared release contract" if args.release else ""
    if args.check_registry:
        suffix += " with registry prerequisites available"
    print("GO: release train is internally consistent" + suffix)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
