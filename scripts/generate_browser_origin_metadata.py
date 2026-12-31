"""Project public origin metadata for the filesystem-free acquisition surface."""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
from urllib.parse import unquote, urlsplit

from nirs4all_datasets.public_pull import _recipe, other
from nirs4all_datasets.schema import DatasetDescriptor


class OriginalManifest:
    """Collect declarations offline. No HTTP session, provider API or file access."""

    timeout = 0

    def __init__(self) -> None:
        self.files = []
        self.provider = "url"
        self.locator = ""

    def warn_volume(self, size: int) -> None:
        """The runtime enforces its own transfer budget."""

    def download(self, url, filename=None, *, sha256=None, size=None):
        if not url.startswith("https://"):
            raise ValueError(f"Expected a direct HTTPS URL for {filename}")
        self.locator = self.locator or url
        name = filename or unquote(urlsplit(url).path.rsplit("/", 1)[-1])
        self.files.append({"name": name, "url": url, "sha256": sha256, "size": size})
        return name

    def select_files(self, provider, locator, names=()):
        if self.files or provider not in {"mendeley", "figshare", "zenodo"}:
            raise ValueError(f"Unsupported provider selection for {locator}")
        self.provider, self.locator = provider, locator
        self.files = [{"name": name} for name in names]
        return names

    def manifest(self):
        names = {f["name"].lower() for f in self.files}
        if (len(names) != len(self.files) or not self.locator or (not names and self.provider != "mendeley")
                or any(name in ("", ".", "..") or "/" in name or "\\" in name for name in names)):
            raise ValueError(f"Invalid origin inventory for {self.locator}")
        return {"provider": self.provider, "locator": self.locator, "files": self.files}


def main() -> None:
    root = Path(__file__).resolve().parents[1]
    index_path = root / "catalog/index.json"
    recipes_path = root / "src/nirs4all_datasets/public_pull/ecosis_recipes.json"
    other_path = root / "src/nirs4all_datasets/public_pull/other.py"
    registry = json.loads(recipes_path.with_name("registry.json").read_bytes())["datasets"]
    public = {key: value for key, value in json.loads(index_path.read_bytes())["datasets"].items()
              if key in registry and value["tier"] == "public" and value["descriptor"]["tier"] == "public"}
    recipes = {key: value for key, value in json.loads(recipes_path.read_bytes()).items() if key in public}
    for recipe in recipes.values():
        recipe["metadata_constants"] = {"ecosis_resource_id": recipe.get("resource_id")}
        if recipe.get("child"):
            recipe["metadata_constants"]["SpectralRep"] = 1
    # The existing Other._zenodo/13122321 recipe reads one CSV, normalizes
    # its first 13 metadata names, and deliberately keeps scans observation-aligned.
    soil_id = "zenodo_neospectra_soil_nir_ccby"
    record, filename = other._ZENODO[soil_id]
    url = f"https://zenodo.org/api/records/{record}/files/{filename}/content"
    if soil_id in public:
        recipes[soil_id] = {"url": url, "filename": filename, "resource_id": filename, "sample_column": None,
                           "metadata_columns": {}, "metadata_prefix_count": 13, "generated_observation_identity": True,
                           "observation_id_width": 5, "metadata_constants": {"dataset_id": soil_id, "origin_url": url}}
    measured_path = recipes_path.with_name("measured.json")
    measured = json.loads(measured_path.read_bytes())
    manifests = {}
    sources = {other_path, recipes_path, measured_path, recipes_path.with_name("registry.json"), recipes_path.with_name("other_recipes.json")}
    for key, entry in public.items():
        route = entry["retrieval"]["routes"][0]
        if route["id"] != "public_origin_recipe" or route["access"] != "open" or not route["automated_download_allowed"]:
            continue
        if registry[key]["module"] in ("fairdata", "harvard_forage"):
            continue  # Server-issued authorizations cannot be embedded as static URLs.
        module = _recipe(key)
        sources.add(recipes_path.with_name(f"{registry[key]['module']}.py"))
        if module.__name__.rsplit(".", 1)[-1] != registry[key]["module"]:
            raise ValueError(f"Recipe registry mismatch for {key}")
        collector = OriginalManifest()
        module.originals(DatasetDescriptor.model_validate(entry["descriptor"]), collector)
        manifests[key] = collector.manifest()
    butter_id = "padua_butter_nir"
    if butter_id in manifests:
        [original] = measured[butter_id]["files"]
        labels = measured[butter_id]["labels"]
        variables = public[butter_id]["descriptor"]["variables"]
        names = {name: raw for raw, name in labels.items()}
        recipes[butter_id] = {
            **original, "resource_id": original["filename"], "sample_column": "ID",
            "reference_sheet": "Chemichal", "metadata_constants": {},
            "metadata_columns": {v["name"]: names.get(v["name"], v["name"]) for v in variables if v["role"] == "metadata"},
            "target_columns": {v["name"]: names[v["name"]] for v in variables if v["role"] == "target"},
        }
    maize_id = "european_maize_mycotoxins"
    if maize_id in manifests:
        maize = measured[maize_id]
        [original] = maize["files"]
        if maize["reader"] != "single" or maize["layout"] != "maize":
            raise ValueError(f"Original table recipe changed for {maize_id}")
        recipes[maize_id] = {
            **original, "resource_id": original["filename"],
            "sample_column": "sample", "unique_sample_observations": True,
            "metadata_columns": {"sample": "sample"}, "metadata_constants": {},
            "target_columns": {"DON": "DON", "ZON": "ZON"},
        }
    value = {
        "schema": "nirs4all.datasets.browser-origin-metadata.v1",
        "index_sha256": hashlib.sha256(index_path.read_bytes()).hexdigest(),
        "recipes_sha256": hashlib.sha256(b"\0".join(path.read_bytes() for path in sorted(sources))).hexdigest(),
        "recipe_sources": {str(path.relative_to(root)): hashlib.sha256(path.read_bytes()).hexdigest() for path in sorted(sources)},
        "datasets": {key: {"descriptor": item["descriptor"], "retrieval": item["retrieval"]} for key, item in public.items()},
        "table_recipes": recipes,
        "original_manifests": manifests,
    }
    text = json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":")) + "\n"
    output = root / "crates/nirs4all-datasets-core/src/browser_origin_metadata.json"
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    if parser.parse_args().check:
        if output.read_text(encoding="utf-8") != text:
            raise SystemExit("Browser origin metadata is stale; run this script without --check")
    else:
        output.write_text(text, encoding="utf-8")
    print(f"Browser origin metadata: {len(public)} public descriptors; {len(text.encode())} bytes; no dataset payloads")


if __name__ == "__main__":
    main()
