"""Generate the public catalog from versioned descriptors, cards and reviewed summaries."""

from __future__ import annotations

import base64
import hashlib
import re
from html import escape
from pathlib import Path

import export
from public_metadata import encode

from nirs4all_datasets.site import pages
from nirs4all_datasets.site.build import _copy_brand, _write_seo
from nirs4all_datasets.site.model import Catalog, _dataset_view
from nirs4all_datasets.site.theme import FONTS_LINK, GOATCOUNTER, SITE_URL

ROOT = export.ROOT
SITE = ROOT / "prototype/pages-dist"
DISPLAY = ROOT / "catalog/display"
IDENTIFIER = re.compile(r"[A-Za-z0-9_-]+")
PRIVATE = re.compile(r"[\w.+-]+@[\w.-]+\.[A-Za-z]{2,}|mailto:|/(?:home|Users|mnt)/|[A-Za-z]:\\\\|\.claims\.gz", re.I)


def project(record: dict) -> None:
    """Drop local provenance pointers and class labels derived from paths."""
    descriptor = record.get("descriptor") or {}
    (descriptor.get("reproducibility") or {}).pop("source_script_references", None)
    for variable in record["card"].get("variables", []):
        stats = variable.get("stats") or {}
        if PRIVATE.search(encode(stats.get("top_classes"))):
            stats.pop("top_classes", None)
    if any(record.get(k) for k in ("facts", "references", "scene", "science", "experiments", "blocks")):
        raise ValueError("Unexpected private review material")


def write(path: Path, content: str) -> None:
    """Write site text as UTF-8."""
    path.write_text(content, encoding="utf-8")


def redirect(path: Path, target: str, title: str) -> None:
    """Redirect a superseded URL and expose the destination as a regular link."""
    url = escape(target)
    write(
        path,
        f'<!doctype html><html lang="en"><meta charset="utf-8"><title>{escape(title)}</title>'
        '<meta name="referrer" content="no-referrer">'
        f'<meta http-equiv="refresh" content="0;url={url}"><a href="{url}">{escape(title)}</a></html>',
    )


def dataset_page(row: dict, record: dict) -> None:
    """Keep the original dataset URL discoverable with a static metadata summary."""
    slug = row["id"]
    name = escape(row["name"])
    record_url = f"../#/record/{slug}"
    identity = record["card"].get("identity") or {}
    description = identity.get("description") or (record.get("descriptor") or {}).get("description") or ""
    if not description or description.startswith("Auto-generated"):
        description = f"Source documentation and access conditions for {row['name']}."
    write(
        SITE / "dataset" / f"{slug}.html",
        f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="referrer" content="no-referrer">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self'; base-uri 'none'; form-action 'none'">
<meta name="description" content="{escape(description[:300])}">
<link rel="canonical" href="{SITE_URL}/dataset/{slug}.html">
<link rel="icon" href="../icon.svg">
<link rel="stylesheet" href="../style.css">
<title>{name} · Datasets · nirs4all</title>
<script defer src="../record-link.js"></script>
</head>
<body>
<main data-record="{record_url}">
<p><a href="../#/catalog">Browse the catalog</a></p>
<h1>{name}</h1>
<p>{escape(description)}</p>
<ul>
<li><a href="{record_url}/Overview">Dataset overview</a></li>
<li id="study"><a href="{record_url}/Sources">Sources and notes</a></li>
<li><a href="{record_url}/Access">Access and licensing</a></li>
</ul>
</main>
</body>
</html>
""",
    )


def native_availability(slug: str, availability: dict, record: dict) -> None:
    """Expose the reviewed native availability using only the two public fields."""
    if slug not in availability:
        return
    entry = availability[slug]
    if (
        not isinstance(entry, dict)
        or set(entry) != {"originals", "sources"}
        or type(entry["originals"]) is not bool
        or not isinstance(entry["sources"], list)
        or any(not isinstance(source, str) or not source for source in entry["sources"])
    ):
        raise ValueError(f"Invalid native availability for {slug}")
    record["native"] = entry


def image_files(row: dict, record: dict, summary: dict) -> set[str]:
    """Require each published spatial image to match the reviewed manifest and a visible reference."""
    slug = row["id"]
    references = {
        file
        for image in (record.get("images") or {}).values()
        for file in (image["composite"], *image["planes"])
    }
    if row.get("image") is not None and row["image"] not in references:
        raise ValueError(f"Missing catalog image binding for {slug}")
    expected = summary.get("image_files") or {}
    if references != {f"data/{name}" for name in expected}:
        raise ValueError(f"Image projection does not match the reviewed manifest for {slug}")
    for name, digest in expected.items():
        if not re.fullmatch(rf"{re.escape(slug)}-scene-[0-9]+-[0-9]+\.png", name):
            raise ValueError(f"Invalid image path for {slug}")
        image = export.OUT / name
        if image.is_symlink() or not image.is_file():
            raise ValueError(f"Missing public image {name}")
        content = image.read_bytes()
        if not content.startswith(b"\x89PNG\r\n\x1a\n") or hashlib.sha256(content).hexdigest() != digest:
            raise ValueError(f"Unexpected image content in {name}")
    return set(expected)


def render_guide() -> str:
    """Keep the reading guide and serve it entirely from this origin."""
    guide = pages.render_guide(studies=True).replace(FONTS_LINK, '<link rel="stylesheet" href="style.css">').replace(GOATCOUNTER, "")
    hashes = [
        "'sha256-" + base64.b64encode(hashlib.sha256(script.encode()).digest()).decode() + "'"
        for script in re.findall(r"<script>(.*?)</script>", guide, re.S)
    ]
    script_sources = " ".join(hashes) or "'none'"
    policy = (
        f"default-src 'none'; script-src {script_sources}; style-src 'self' 'unsafe-inline'; font-src 'self'; "
        "img-src 'self' data:; base-uri 'none'; form-action 'none'"
    )
    return guide.replace(
        '<meta charset="utf-8">',
        '<meta charset="utf-8">\n<meta name="referrer" content="no-referrer">\n'
        f'<meta http-equiv="Content-Security-Policy" content="{policy}">',
        1,
    )


def main() -> None:
    """Build Pages from a fresh destination and an explicit allowlist of public artifacts."""
    availability = export.read(DISPLAY / "native.json")
    summaries = export.read(DISPLAY / "summaries.json")
    SITE.mkdir()
    export.OUT = SITE / "data"
    export.export(None, None, {})
    rows = export.read(export.OUT / "catalog.json")
    if export.read(export.OUT / "audit.json")["public"] is not True:
        raise ValueError("Expected the public catalog projection")
    (SITE / "dataset").mkdir()
    (SITE / "study").mkdir()
    views = []
    data_files = {"audit.json", "catalog.json", "landing.json"}
    seen = set()
    studies = set()
    for row in rows:
        slug = row["id"]
        sid = row.get("sid")
        if not IDENTIFIER.fullmatch(slug) or slug in seen or f"{slug}.json" in data_files:
            raise ValueError(f"Invalid or duplicate record identifier: {slug}")
        seen.add(slug)
        path = export.OUT / f"{slug}.json"
        data_files.add(path.name)
        record = export.read(path)
        project(record)
        native_availability(slug, availability, record)
        data_files.update(image_files(row, record, summaries.get(slug, {})))
        write(path, encode(record))
        if sid:
            if not IDENTIFIER.fullmatch(sid) or sid in studies:
                raise ValueError(f"Invalid or duplicate study identifier: {sid}")
            studies.add(sid)
            tab = "Access" if row["accessMode"] == "archive" else "Sources"
            redirect(SITE / "study" / f"{sid}.html", f"../#/record/{slug}/{tab}", row["name"])
        if row["tier"]:
            dataset_page(row, record)
            views.append(_dataset_view(ROOT, {"id": slug, "tier": row["tier"], "name": row["name"]}))
        if row["tier"] == "public":
            if record["card"]:
                name = f"{slug}.card.json"
                write(export.OUT / name, encode(record["card"]))
                data_files.add(name)
            croissant = ROOT / "datasets" / slug / "croissant.json"
            if croissant.is_file():
                name = f"{slug}.croissant.json"
                (export.OUT / name).write_bytes(croissant.read_bytes())
                data_files.add(name)
    if availability.keys() - seen:
        raise ValueError("Native availability contains unknown public catalog identifiers")
    if {path.name for path in export.OUT.iterdir()} != data_files:
        raise ValueError("Unexpected artifacts in the public data projection")
    for path in export.OUT.iterdir():
        if path.is_symlink() or not path.is_file() or (path.suffix == ".json" and PRIVATE.search(path.read_text(encoding="utf-8"))):
            raise ValueError(f"Check public metadata in {path.name}")
    write(
        SITE / "record-link.js",
        'function followStudyLink() {\n'
        '    if (location.hash === "#study") {\n'
        '        location.replace(document.querySelector("[data-record]").dataset.record + "/Sources");\n'
        '    }\n'
        '}\n'
        'window.addEventListener("hashchange", followStudyLink);\n'
        'followStudyLink();\n',
    )
    redirect(SITE / "catalog.html", "./#/catalog", "Catalog")
    redirect(SITE / "studies.html", "./#/catalog", "Studies")
    write(SITE / "guide.html", render_guide())
    _copy_brand(ROOT, SITE)
    _write_seo(Catalog(ROOT, "", {}, views), SITE)


if __name__ == "__main__":
    main()
