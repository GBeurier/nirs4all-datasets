#!/usr/bin/env python3
# SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
"""Check the exact PyPI dependency train or smoke built wheels against it."""

import argparse
import json
import os
import subprocess
import tempfile
import tomllib
import venv
from pathlib import Path
from urllib.error import URLError
from urllib.request import urlopen

ROOT = Path(__file__).resolve().parents[1]
PYPI = "https://pypi.org"
PACKAGES = ("nirs4all-formats", "nirs4all-io")
SMOKE = """
import sys
from importlib.metadata import version

from nirs4all_datasets import _n4ds
from nirs4all_datasets.native import info

assert _n4ds.abi_version()
assert info("padua_butter_nir")["sources"]
for pin in sys.argv[1:]:
    package, expected = pin.split("==", 1)
    assert version(package) == expected, pin
"""


def require_versions(versions: dict[str, str]) -> None:
    for package, version in versions.items():
        try:
            with urlopen(f"{PYPI}/pypi/{package}/{version}/json", timeout=20) as response:
                release = json.load(response)
        except (URLError, OSError, ValueError) as exc:
            raise SystemExit(f"Unable to confirm PyPI release {package}=={version}: {exc}") from exc
        if release["info"]["version"] != version or not any(not file.get("yanked", True) for file in release["urls"]):
            raise SystemExit(f"PyPI release {package}=={version} has no active distributions")
        print(f"PyPI release available: {package}=={version}")


def smoke_wheel(wheel: Path, versions: dict[str, str]) -> None:
    with tempfile.TemporaryDirectory(prefix="n4ds-wheel-") as temp:
        directory = Path(temp)
        environment = directory / "venv"
        venv.EnvBuilder(with_pip=True).create(environment)
        python = environment / ("Scripts/python.exe" if os.name == "nt" else "bin/python")
        constraints = directory / "train.txt"
        pins = [f"{package}=={version}" for package, version in versions.items()]
        constraints.write_text("\n".join(pins) + "\n", encoding="utf-8")
        subprocess.run(
            [str(python), "-m", "pip", "--isolated", "--require-virtualenv", "install", "--index-url", f"{PYPI}/simple",
             "--constraint", str(constraints), f"nirs4all-datasets[io] @ {wheel.resolve().as_uri()}"],
            cwd=directory,
            check=True,
        )
        subprocess.run([str(python), "-I", "-c", SMOKE, *pins], cwd=directory, check=True)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--wheel-dir", type=Path, help="Install and smoke each wheel from this directory")
    args = parser.parse_args()
    with (ROOT / "release" / "train-v1.toml").open("rb") as stream:
        train = tomllib.load(stream)
    versions = {package: train["dependencies"][package] for package in PACKAGES}
    if args.wheel_dir is None:
        require_versions(versions)
        return
    wheels = sorted(args.wheel_dir.glob("nirs4all_datasets-*.whl"))
    if not wheels:
        raise SystemExit(f"No nirs4all-datasets wheels in {args.wheel_dir}")
    for wheel in wheels:
        smoke_wheel(wheel, versions)


if __name__ == "__main__":
    main()
