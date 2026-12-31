"""Audit the Pages artifact offline and optionally exercise it in Chromium."""

from __future__ import annotations

import argparse
import json
import os
import re
from collections import Counter, defaultdict
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import unquote, urljoin, urlsplit
from xml.etree import ElementTree

from check import check_record

SITE = Path(__file__).parent / "pages-dist"
HELD = "zenodo_lyonia_petal_transmission_uvvisnir_wave3"
ID = re.compile(r"[A-Za-z0-9_-]+")
PRIVATE = re.compile(
    r"\.claims\.gz|/(?:home|Users|mnt)/|[A-Za-z]:\\\\"
    r"|-----BEGIN (?:[A-Z]+ )*PRIVATE KEY-----"
    r"|gh[pousr]_[A-Za-z0-9_]{20,}|github_pat_[A-Za-z0-9_]{30,}"
    r"|https?://[^/\s\"@]+:[^/\s\"@]+@"
    r"|[?&](?:api[_-]?key|access[_-]?token|password)=[^&#\"\s]+"
    r'|"(?:api[_-]?key|access[_-]?token|dataverse[_-]?token|password|secret|token)"\s*:\s*"[^"]+"',
    re.I,
)
NO_DATA = {"blocks", "experiments", "facts", "references", "scene", "science", "limitations"}
DOCUMENTED = {"prior", "added", "revisited"}
TABS = {"Overview", "Signals", "Variables", "Quality", "Design", "Sources", "Access", "Results", "Evidence"}


def read(path: Path):
    """Read published JSON, rejecting nonfinite values and private markers."""
    payload = path.read_text(encoding="utf-8")
    assert not PRIVATE.search(payload), f"{path.name} contains a private marker"
    assert HELD not in payload, f"{path.name} references the held record"

    def reject_constant(value: str) -> None:
        raise ValueError(f"{path.name} contains {value}")

    return json.loads(payload, parse_constant=reject_constant)


class Links(HTMLParser):
    """Collect hosted page references, including legacy redirects."""

    def __init__(self) -> None:
        super().__init__()
        self.urls: list[str] = []

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        attributes = dict(attrs)
        for key in ("href", "src"):
            if value := attributes.get(key):
                self.urls.append(value)
        if tag == "meta" and (attributes.get("http-equiv") or "").lower() == "refresh":
            match = re.search(r"url\s*=\s*(.+)", attributes.get("content") or "", re.I)
            assert match, "Missing refresh target"
            self.urls.append(match[1])


def check_links(site: Path, files: set[str], records: dict[str, dict], landing: dict) -> None:
    """Resolve all hosted HTML and sitemap URLs against the emitted artifact."""
    host = site.joinpath("CNAME").read_text().strip()
    origin = f"https://{host}/"

    def check(url: str, page: str) -> None:
        parts = urlsplit(urljoin(origin + page, url))
        assert parts.scheme in {"http", "https", "mailto", "data"}, (page, parts.scheme)
        if parts.netloc != host:
            return
        path = unquote(parts.path).lstrip("/")
        if not path or path.endswith("/"):
            path += "index.html"
        assert path in files, (page, path)
        if parts.fragment.startswith("/record/"):
            _, _, slug, *route = unquote(parts.fragment).split("/")
            assert slug in records and (not route or route[0] in TABS), (page, parts.fragment)

    by_study = {row["sid"]: row for row in records.values() if row["sid"]}
    for name in sorted(files):
        if not name.endswith(".html"):
            continue
        payload = site.joinpath(name).read_text(encoding="utf-8")
        assert not PRIVATE.search(payload), f"{name} contains a private marker"
        assert HELD not in payload, f"{name} references the held record"
        links = Links()
        links.feed(payload)
        for url in links.urls:
            check(url, name)
        if name.startswith("dataset/"):
            slug = Path(name).stem
            assert f"../#/record/{slug}/Overview" in links.urls, name
        if name.startswith("study/"):
            row = by_study[Path(name).stem]
            tab = "Access" if row["accessMode"] == "archive" else "Sources"
            assert f"../#/record/{row['id']}/{tab}" in links.urls, name
    links = Links()
    links.feed(landing["charts"])
    chart_targets = [url for url in links.urls if url.startswith("#/record/")]
    assert chart_targets, "Landing charts have no record links"
    for url in chart_targets:
        check(url, "index.html")
    for item in ElementTree.parse(site / "sitemap.xml").iterfind(".//{*}loc"):
        assert item.text
        check(item.text, "sitemap.xml")


def audit_site(site: Path) -> list[dict]:
    """Check all public catalog rows, artifact references and disclosure boundaries."""
    data = site / "data"
    rows = read(data / "catalog.json")
    audit = read(data / "audit.json")
    landing = read(data / "landing.json")
    records = {row["id"]: row for row in rows}
    assert len(records) == len(rows) == 1017 and HELD not in records
    modes = Counter(row["accessMode"] for row in rows)
    assert modes == Counter(direct=329, external=664, private=6, archive=18), modes
    assert sum(row["access"] == "Files" for row in rows) == 318
    assert audit["public"] is True and not audit.get("inventory") and not audit.get("policy")
    assert "claims" not in audit["totals"]
    fields = audit["fields"]
    assert len(fields) == 173

    features: Counter = Counter()
    coverage: dict[str, Counter] = defaultdict(Counter)
    expected_data = {"catalog.json", "audit.json", "landing.json"}
    expected_datasets = set()
    expected_studies = set()
    images = set()
    known_ids = set(records) | {row["sid"] for row in rows if row["sid"]}
    for slug, row in records.items():
        assert ID.fullmatch(slug), "Invalid catalog ID"
        sid = row.get("sid")
        if sid:
            assert re.fullmatch(r"S[0-9]{4}", sid) and sid not in expected_studies, slug
            expected_studies.add(sid)
        expected_data.add(f"{slug}.json")
        detail = read(data / f"{slug}.json")
        if duplicate := detail["study"].get("duplicate_of"):
            assert duplicate in known_ids and duplicate not in {slug, sid}, slug
        assert not row.get("local") and all(not detail.get(key) for key in NO_DATA), slug
        assert not detail["review"].get("dataset_id"), slug
        assert not (detail.get("descriptor") or {}).get("reproducibility", {}).get("source_script_references"), slug
        assert detail["coverage"].keys() == fields.keys(), slug
        for field, state in detail["coverage"].items():
            coverage[field][state] += 1
        assert row["covered"] == sum(value in DOCUMENTED for value in detail["coverage"].values()), slug
        assert len(row["features"]) == len(set(row["features"])), slug
        features.update(row["features"])

        card = detail["card"]
        descriptor = detail["descriptor"] or {}
        plan = detail["retrieval"] or {}
        study = detail["study"]
        routes = plan.get("routes", [])
        if row["access"] == "Files":
            if not row["tier"]:
                assert study["id"] == slug and not study["dataset"] and study["raw_count"], slug
                routes = [study["route"]]
            assert row["accessMode"] == "external" and not row["localRecipe"], slug
            assert any(
                route.get("method") == "raw_retrieve"
                and route.get("access", "open") == "open"
                and route.get("automated_download_allowed", True)
                for route in routes
            ), slug
        if row["access"] == "Recipe":
            assert row["accessMode"] == "direct" and row["tier"] == descriptor.get("tier") == "public", slug
            assert row["localRecipe"] and plan["status"] == "raw_reproducible" and plan["public_retrievable"], slug
            assert any(
                route["id"] == "public_origin_recipe"
                and route["method"] == "delegate"
                and route["access"] == "open"
                and route["automated_download_allowed"]
                for route in routes
            ), slug
        if row["access"] == "Guestbook":
            assert row["accessMode"] == "external" and plan["status"] == "manual_only", slug
            assert any(route["access"] == "manual" and not route["automated_download_allowed"] for route in routes), slug
        if row["access"] == "Token":
            assert row["accessMode"] == row["tier"] == "private" and plan["status"] == "token_required", slug
        if row["tier"]:
            expected_datasets.add(slug)
        if row["tier"] == "public":
            if card:
                path = f"{slug}.card.json"
                expected_data.add(path)
                assert read(data / path) == card, slug
            croissant = f"{slug}.croissant.json"
            if (data / croissant).is_file():
                assert read(data / croissant)["recordSet"], slug
                expected_data.add(croissant)
        sources = card.get("sources") or detail.get("visualSources") or []
        if row["tier"] == "private":
            for source in sources:
                plot = source.get("spectral", {}).get("score_plot") or {}
                if points := plot.get("points"):
                    assert row["accessMode"] != "private" and plot["grid"] == 32, slug
                    assert all(set(point) == {"x", "y", "count"} and point["count"] > 1 for point in points), slug
        if row["accessMode"] == "private":
            assert not detail["images"] and not row["localRecipe"] and not detail["recipeFiles"], slug
            assert not {"curation", "variable_join_key", "assets", "warnings"} & card.keys(), slug
            assert not {"identity", "repetition_semantics", "source_coverage"} & (card.get("alignment") or {}).keys(), slug
            assert "ids" not in descriptor, slug
            for variable in card.get("variables", []):
                assert not {"assets", "classes", "normalization", "warnings"} & variable.keys(), slug
                assert "top_classes" not in (variable.get("stats") or {}), slug
            for source in sources:
                plot = (source.get("spectral") or {}).get("score_plot") or {}
                assert not plot.get("points") and not {"assets", "warnings"} & source.keys(), slug
        if detail["images"]:
            credit = row["imageCredit"]
            assert credit["title"] and urlsplit(credit["url"]).scheme in {"https", "http"}, slug
        for source, image in detail["images"].items():
            height, width, bands = image["shape"]
            y, x, crop_height, crop_width = image["window"]
            assert 0 <= y < y + crop_height <= height and 0 <= x < x + crop_width <= width, (slug, source)
            indices = image["indices"]
            assert indices == sorted(set(indices)) and (indices[0], indices[-1]) == (0, bands - 1), slug
            assert len(indices) == len(image["axis"]) == len(image["planes"]), slug
            assert image["axis"] in (sorted(image["axis"]), sorted(image["axis"], reverse=True)), slug
            for reference in [image["composite"], *image["planes"]]:
                assert re.fullmatch(rf"data/{re.escape(slug)}-scene-[0-9]+-[0-9]+\.png", reference), slug
                name = reference.removeprefix("data/")
                assert name not in images, slug
                images.add(name)
        check_record(row, detail, public_site=site)
        assert bool(row["pcaCount"]) == ("PCA scores" in row["features"]), slug
        assert bool(row["histogramCount"]) == ("Target histogram" in row["features"]), slug
        assert bool(row["correlationCount"]) == ("Channel correlations" in row["features"]), slug
        assert row["histogramCount"] == sum(bool(v.get("histogram")) for v in card.get("variables", []) if v["role"] == "target"), slug
        assert row["correlationCount"] == sum(len(s.get("spectral", {}).get("xy") or []) for s in sources), slug
        if row["previewSource"]:
            spectral = next(s["spectral"] for s in sources if s["source_id"] == row["previewSource"])
            assert row["preview"] == [spectral["curve"]["axis"], spectral["curve"]["median"]], slug

    assert features == Counter(audit["counts"])
    assert coverage == audit["coverage"]
    states = sum(coverage.values(), Counter())
    assert sum(states.values()) == len(rows) * len(fields)
    assert sum(states[field] for field in DOCUMENTED) == audit["totals"]["documented"] == 28461
    assert states["conflict"] == audit["totals"]["conflicts"] == 44
    assert features["Spatial image"] == 13 and len(images) == 160
    assert {path.name for path in data.iterdir()} == expected_data | images, "Unexpected or missing public data files"
    assert {path.name for path in site.joinpath("dataset").iterdir()} == {f"{slug}.html" for slug in expected_datasets}
    assert {path.name for path in site.joinpath("study").iterdir()} == {f"{sid}.html" for sid in expected_studies}
    root_files = {
        ".nojekyll", "CNAME", "app.js", "catalog.html", "guide.html", "horizontal.svg", "ibm-plex-sans.woff2",
        "icon.svg", "index.html", "inter.woff2", "plex-italic.woff2", "record-link.js", "robots.txt", "sitemap.xml",
        "studies.html", "style.css", "viz.css",
    }
    brand_files = {"brand/favicon.ico", "brand/icon.svg", "brand/icon-180.png", "brand/og.png"}
    files = set()
    for path in site.rglob("*"):
        name = path.relative_to(site).as_posix()
        assert not path.is_symlink(), name
        if path.is_file():
            directory = name.split("/", 1)[0]
            license_file = directory == "licenses" and (path.name == "LICENSE" or path.suffix in {".md", ".txt"})
            assert name in root_files | brand_files or directory in {"data", "dataset", "study"} or license_file, name
            assert HELD not in name
            if path.suffix == ".json" and path.parent != data:
                read(path)
            files.add(name)
    check_links(site, files, records, landing)
    print(f"Audited {len(rows)} records, {len(fields)} fields and {len(images)} PNGs", flush=True)
    return rows


def browse(rows: list[dict], base: str) -> None:
    """Exercise the public routes and selectors at desktop and mobile widths."""
    from playwright.sync_api import sync_playwright

    root = base.rstrip("/") + "/"
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM"))
        page = browser.new_page(viewport={"width": 1440, "height": 960})
        page.set_default_timeout(12000)
        errors: list[str] = []
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.on("response", lambda r: errors.append(f"{r.status} {r.url}") if r.status >= 400 else None)
        page.on("requestfailed", lambda r: errors.append(f"{r.failure} {r.url}") if r.failure != "net::ERR_ABORTED" else None)

        def check_request(request) -> None:
            if ".claims.gz" in request.url or not request.url.startswith((root, "data:", "blob:")):
                errors.append(f"Unexpected request {request.url}")

        page.on("request", check_request)

        def fits() -> None:
            assert not errors, (page.url, errors)
            assert page.evaluate("document.documentElement.scrollWidth <= innerWidth"), page.url
            assert page.locator('a[target="_blank"]').evaluate_all(
                """links => links.every(a => {
                    if (!a.hasAttribute('href')) return false;
                    const url = new URL(a.href);
                    return ['http:', 'https:'].includes(url.protocol)
                        && !url.username && !url.password && a.relList.contains('noreferrer');
                })"""
            ), page.url

        def record(slug: str, tab: str = "Overview") -> None:
            page.goto(f"{root}#/record/{slug}/{tab}")
            page.wait_for_function(
                """([slug, tab]) => document.querySelector('.endline small')?.textContent.endsWith('· ' + slug)
                    && document.querySelector('.tabs a[aria-current]')?.getAttribute('href').endsWith('/' + tab)""",
                arg=[slug, tab],
            )

        page.goto(root)
        page.locator(".viz-card").first.wait_for()
        assert page.locator(".viz-card").count() == 13
        assert page.locator(".kpis b").first.inner_text() == "772"
        assert page.locator(".kpis div", has_text="direct recipes").locator("b").inner_text() == "329"
        assert page.locator(".kpis div", has_text="public datasets").locator("b").inner_text() == "330"
        assert page.locator('.bankCharts a[href^="#/record/"] .pt').count()
        page.set_viewport_size({"width": 390, "height": 900})
        fits()
        page.set_viewport_size({"width": 1440, "height": 960})
        page.get_by_role("link", name="Browse the catalog").click()
        active = {r["id"] for r in rows if r["accessMode"] != "archive"}
        cards = page.locator(".bankCard .rowname")
        cards.first.wait_for()
        assert set(cards.evaluate_all("links => links.map(a => a.id.slice(6))")) == active
        assert cards.count() == len(active)
        assert not page.locator(".catalog .pager").count()
        fits()

        page.locator(".results .switch button").last.click()
        entries = page.locator(".catalogGrid tbody tr")
        entries.first.wait_for()
        assert entries.count() == len(active)
        assert "Channels" in page.locator(".catalogGrid thead").inner_text()
        assert not page.locator(".catalog .pager").count()
        page.set_viewport_size({"width": 390, "height": 900})
        fits()
        page.set_viewport_size({"width": 1440, "height": 960})
        page.locator(".results .switch button").first.click()
        cards.first.wait_for()

        picks = page.locator('button[aria-label^="Compare "]')
        for index in range(4):
            picks.nth(index).click()
        assert picks.nth(4).is_disabled()
        page.locator(".dock a").click()
        page.locator(".compareGrid").wait_for()
        assert page.locator(".compareGrid thead th").count() == 5
        page.locator(".compareGrid .spark").first.wait_for()
        rows_before = page.locator(".compareGrid tr").count()
        page.get_by_label("Differences only").check()
        assert page.locator(".compareGrid tr").count() < rows_before
        page.set_viewport_size({"width": 390, "height": 900})
        fits()
        page.set_viewport_size({"width": 1440, "height": 960})
        page.goto(root + "#/catalog")
        page.get_by_label("Clear comparison").click()
        page.locator(".search input").fill("padua_butter_nir")
        assert cards.count() == 1
        cards.first.click()
        page.locator(".plot").wait_for()

        for width in (1440, 390):
            page.set_viewport_size({"width": width, "height": 900})
            record("padua_butter_nir")
            source = page.get_by_label("Source", exact=True)
            target = page.get_by_label("Target", exact=True)
            corr_x = page.get_by_label("Correlation source", exact=True)
            corr_y = page.get_by_label("Correlation target", exact=True)
            pca_x = page.get_by_label("PCA source", exact=True)
            assert source.locator("option").count() == corr_x.locator("option").count() == 4
            assert target.locator("option").count() == corr_y.locator("option").count() == 31
            traces = set()
            for index, picker in enumerate((source, source, pca_x, corr_x)):
                value = str(index)
                picker.select_option(value)
                assert source.input_value() == pca_x.input_value() == corr_x.input_value() == value
                traces.add(page.locator(".plot .n4viz-line").get_attribute("d"))
            assert len(traces) == 4
            corr_x.select_option("1")
            target.select_option("2")
            assert corr_y.input_value() == "2"
            assert "0.345" in page.locator(".chartPair + .reading").inner_text()
            assert "c4_0" in page.locator(".dist .n4viz-binned").text_content()
            corr_y.select_option("30")
            assert target.input_value() == "30"
            assert "n6" in page.locator(".dist .n4viz-binned").text_content()
            page.locator('.tabs a[href$="/Signals"]').click()
            assert source.input_value() == "1" and target.input_value() == "30"
            fits()

            page.locator('.tabs a[href$="/Sources"]').click()
            page.get_by_label("Field status").select_option("all")
            assert "173 fields" in page.locator("main").inner_text()
            page.locator(".disclosure summary").first.click()
            assert page.locator(".disclosure[open]").count()
            assert not page.locator(".disclosure .fact").count()
            fits()

            page.locator('.tabs a[href$="/Access"]').click()
            page.get_by_role("heading", name="Acquisition", exact=True).wait_for()
            with page.expect_download() as downloaded:
                page.get_by_role("link", name="Card JSON", exact=True).click()
            assert json.loads(downloaded.value.path().read_text())["identity"]["id"] == "padua_butter_nir"
            with page.expect_download() as downloaded:
                page.get_by_role("link", name="Croissant JSON", exact=True).click()
            assert json.loads(downloaded.value.path().read_text())["recordSet"]
            fits()

            image = next(row for row in rows if row["image"])
            record(image["id"])
            preview = page.locator(".sampleZoom img")
            preview.wait_for()
            assert preview.get_attribute("src") == image["image"]
            assert page.locator(".imageCredit a").count()
            page.locator(".bandStrip button").nth(2).click()
            selected = preview.get_attribute("src")
            assert selected != image["image"]
            page.wait_for_function(
                "src => { const img = document.querySelector('.sampleZoom img'); return img?.getAttribute('src') === src && img.naturalWidth > 0; }",
                arg=selected,
            )
            page.get_by_role("button", name="Expand spatial image").click()
            page.locator("dialog .sceneLarge").wait_for()
            page.keyboard.press("Escape")
            fits()

            page.goto(root + "#/catalog")
            page.locator('.catalogtop a[href="#/archive"]').click()
            archive = page.locator('.coverage a[href^="#/record/"]')
            archive.first.wait_for()
            assert archive.count() == len(rows) - len(active)
            page.locator('.coverage a[href="#/record/S0345/Access"]').click()
            page.get_by_text("Reported embargo through 2027-04-10", exact=False).wait_for()
            assert not page.get_by_role("link", name="Card JSON").count()
            fits()

        page.goto(root + "catalog.html")
        page.wait_for_url(root + "#/catalog")
        cards.first.wait_for()
        fits()
        projected = next(row for row in rows if row["tier"] == "private" and row["pcaCount"])
        record(projected["id"])
        page.get_by_text("Cells containing one spectrum are omitted.", exact=False).wait_for()
        fits()
        for restricted in (row for row in rows if row["accessMode"] == "private"):
            record(restricted["id"])
            assert not page.locator(".n4viz-pca").count()
            fits()
        for tier in ("private", None):
            original = next(row for row in rows if row["access"] == "Files" and row["tier"] == tier)
            record(original["id"], "Access")
            assert f'bank.get("{original["id"]}", output="raw")' in page.locator(".codebox pre").first.inner_text()
            fits()
        recipe = next(row for row in rows if row["access"] == "Recipe")
        record(recipe["id"], "Access")
        page.get_by_text('pip install "nirs4all-datasets[io]"', exact=True).wait_for()
        assert f'bank.get("{recipe["id"]}", concat=False)' in page.locator(".codebox pre").first.inner_text()
        fits()
        for action in ("Guestbook", "Request", "Provider", "Token", "Embargo", "Withdrawn", "Duplicate"):
            external = next(row for row in rows if row["access"] == action)
            record(external["id"], "Access")
            assert not page.locator(".codebox pre").count(), external["id"]
            if action == "Token":
                page.get_by_text("Project client template", exact=True).click()
                template = page.locator(".codebox pre").inner_text()
                assert 'os.environ["DATASETS_RECORD_CODE"]' in template
                assert 'token_file=os.environ["DATASETS_TOKEN_FILE"]' in template
            fits()
        page.goto(root + "dataset/padua_butter_nir.html")
        page.get_by_role("link", name="Dataset overview").wait_for()
        fits()
        page.goto(root + "dataset/padua_butter_nir.html#study")
        page.wait_for_url(root + "#/record/padua_butter_nir/Sources")
        page.get_by_label("Field status").wait_for()
        fits()
        page.goto(root + "study/S0345.html")
        page.wait_for_url(root + "#/record/S0345/Access")
        page.get_by_text("Reported embargo through 2027-04-10", exact=False).wait_for()
        fits()
        print("Chromium smoke passed at 1440 px and 390 px", flush=True)
        browser.close()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--site", type=Path, default=SITE, help="Built Pages directory")
    parser.add_argument("--url", help="Base URL of the running Pages preview for Chromium checks")
    args = parser.parse_args()
    records = audit_site(args.site)
    if args.url:
        browse(records, args.url)
