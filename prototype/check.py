"""Check the December design snapshot and exercise the running preview in Chromium."""

from __future__ import annotations

import argparse
import csv
import gzip
import json
import math
import os
from collections import Counter
from pathlib import Path

DATA = Path(__file__).parent / "out" / "data"
BASE = "http://127.0.0.1:18470/#/"


def check_record(row: dict, detail: dict, *, public_site: Path | None = None) -> None:
    """Check joins, measurement grids and denominators without recomputing results in the UI."""
    slug = row["id"]
    card, descriptor, study = detail["card"], detail["descriptor"], detail["study"]
    restricted = row["tier"] == "private" or row["access"] == "Token" or row["originReview"] == "restricted" or (row["tier"] == "public_origin" and row["retrievalStatus"] == "documented_only")
    assert row["retrievalStatus"] == (detail.get("retrieval") or {}).get("status"), slug
    if row["accessMode"] == "direct":
        assert row["access"] == "Recipe" and row["tier"] == "public" and row["localRecipe"] and row["recipeVersion"], slug
        plan = detail["retrieval"]
        assert plan["public_retrievable"] and plan["status"] == "raw_reproducible", slug
        assert any(route["id"] == "public_origin_recipe" and route["access"] == "open" and route["automated_download_allowed"] for route in plan["routes"]), slug
    elif row["accessMode"] == "archive":
        assert row["access"] in ("Duplicate", "Embargo", "Withdrawn") and not row["localRecipe"], slug
    elif row["accessMode"] == "gated":
        assert row["access"] in ("Token", "Guestbook", "Request") or row["originReview"] == "restricted" or row["tier"] == "private", slug
        assert not row["localRecipe"] or (row["access"] == "Guestbook" and row["tier"] == "public" and not restricted), slug
    else:
        assert row["accessMode"] == "external" and row["access"] in ("Provider", "Files"), slug
    assert row["conflicts"] == len(row["conflictFields"]) == list(detail["coverage"].values()).count("conflict"), slug
    images = detail["images"]
    assert bool(images) == ("Spatial image" in row["features"]), slug
    if images:
        assert row["image"] == images[row["imageSource"]]["composite"], slug
        assert "hyperspectral" in row["modalities"], slug
        for key, image in images.items():
            source = next(s for s in (card.get("sources") or detail["visualSources"]) if s["source_id"] == key)
            assert image["shape"][2] == source["n_variables"] and len(image["planes"]) == len(image["axis"]) == 9, slug
            for file in [image["composite"], *image["planes"]]:
                assert ((public_site or DATA.parent) / file).read_bytes().startswith(b"\x89PNG\r\n\x1a\n"), slug
    if study:
        assert study["id"] == row["sid"] and study["url"].startswith(("https://", "http://", "10.")), slug
    if not descriptor:
        assert study and not card and not row["tier"], slug
        if modes := detail.get("modes"):
            assert row["material"] == "Discrete modes" and "Calculated modes" in row["features"], slug
            assert set(modes["columns"]) == {"frequency", "intensity"}, slug
            for column in modes["columns"].values():
                hist = column["histogram"]
                assert sum(hist["counts"]) == modes["count"] and len(hist["edges"]) == len(hist["counts"]) + 1, slug
        if not detail.get("visualSources"):
            assert not row["curveCount"] and not row["pcaCount"], slug
            return
        sources = detail["visualSources"]
        if public_site is None:
            shapes = [tuple(map(int, b["shape"].split("x"))) for b in detail["blocks"]]
            assert (row["cubeCount"] or 0) == sum(len(shape) == 3 for shape in shapes), slug
            assert (row["matrixRows"] or 0) == sum(shape[0] for shape in shapes if len(shape) == 2), slug
            assert {s["source_id"] for s in sources} <= {b["source"] for b in detail["blocks"]}, slug
        assert row["signalStatus"] == "Selected blocks" and row["obs"] is None, slug
        assert all(s["previewUnit"] in ("rows", "pixels", "scene means") for s in sources), slug
        targets = []
    else:
        assert (slug, row["name"], row["version"]) == (descriptor["id"], descriptor["name"], descriptor["versions"]["content"]), slug
        if not card:
            assert row["scope"] == "Descriptor only" and descriptor["reproducibility"]["qualification_status"] == "not_run", slug
            return
        assert card["identity"]["id"] == slug and card["identity"]["name"] == row["name"], slug
        assert row["tier"] == descriptor["tier"] == card["identity"]["tier"] == card["governance"]["tier"], slug
        sources = card["sources"]
        assert {s["source_id"] for s in sources} == {s["source_id"] for s in descriptor["sources"]}, slug
        assert len({s["source_id"] for s in sources}) == row["sources"] == len(sources), slug
        assert row["totalChannels"] == sum(s["n_variables"] for s in sources), slug
        assert row["obs"] == sum(s["n_observations"] for s in sources), slug
        assert row["n"] == card["alignment"].get("n_samples"), slug
        targets = [v for v in card["variables"] if v["role"] == "target"]
        assert [v["name"] for v in targets] == row["targets"], slug
        if card["variables"] and not (public_site and restricted):
            key = card.get("variable_join_key")
            assert key in ("sample_id", "observation_id"), slug
            if public_site is None:
                directory = DATA.parents[2] / "datasets" / slug
                assert f"Variable grain / join key:** {key}." in (directory / "card.md").read_text(), slug
            else:
                directory = public_site / "data"
            file = directory / (f"{slug}.croissant.json" if public_site else "croissant.json")
            if public_site is None or file.is_file():
                croissant = json.loads(file.read_text())
                variables = next(section for section in croissant["recordSet"] if section["@id"] == "variables")
                assert variables["key"]["@id"] == "variables/" + key, slug
                assert variables["field"][0]["source"]["extract"]["column"] == key, slug
    for v in targets:
        if h := v.get("histogram"):
            edges, stats = h["edges"], v["stats"]
            if "min" in stats and "max" in stats:
                assert edges[0] == stats["min"] and edges[-1] == stats["max"], slug
            assert len(edges) == len(h["counts"]) + 1 and all(a < b for a, b in zip(edges, edges[1:], strict=False)), slug
            assert sum(h["counts"]) == stats["n"] - stats["n_missing"], slug
    visible = []
    for source in sources:
        sp = source["spectral"]
        if curve := sp.get("curve"):
            axis = curve["axis"]
            assert len(axis) <= source["n_variables"] and axis in (sorted(axis), sorted(axis, reverse=True)), slug
            assert all(len(q) == len(axis) for q in curve.values() if isinstance(q, list)), slug
            if curve.get("relative"):
                assert not {"q05", "q25", "mean", "q75", "q95"}.intersection(curve), slug
                assert all(v is None or 0 <= v <= 100 for v in curve["median"]), slug
            else:
                for values in zip(*(curve[k] for k in ("q05", "q25", "median", "q75", "q95")), strict=True):
                    assert all(x is None for x in values) or list(values) == sorted(values), slug
            if any(x is not None for x in curve["median"]):
                visible.append(source["source_id"])
        if (plot := sp.get("score_plot")) and plot.get("points"):
            if plot.get("grid"):
                represented = sum(p["count"] for p in plot["points"])
                assert 0 < represented <= plot["projected"] <= min(800, source["n_observations"]), slug
                if public_site is None or row["tier"] not in ("private", "public_origin"):
                    assert represented == plot["projected"], slug
                assert all(set(p) == {"x", "y", "count"} and p["count"] > 0 for p in plot["points"]), slug
            assert len(plot["points"]) <= source["n_observations"], slug
            assert all(math.isfinite(pt["x"]) and math.isfinite(pt["y"]) for pt in plot["points"]), slug
            assert 0 < sum(plot["explained_variance_ratio"]) <= 1 + 1e-10, slug
        for xy in sp.get("xy", []):
            assert xy["target"] in row["targets"] and 3 <= xy["n"] <= source["n_observations"], slug
            assert len(xy["curve"]["axis"]) == len(xy["curve"]["corr"]), slug
            assert 0 <= xy["max_abs_corr"] <= 1 + 1e-10, slug
            assert all(v is None or abs(v) <= xy["max_abs_corr"] + 1e-10 for v in xy["curve"]["corr"]), slug
    assert row["curveCount"] == len(visible) and row["previewSource"] == next(iter(visible), None), slug
    assert bool(visible) == ("Quantile curve" in row["features"]), slug
    assert row["pcaCount"] == sum(bool((s["spectral"].get("score_plot") or {}).get("points")) for s in sources), slug
    if row["tier"] == "public" or detail.get("supplement"):
        assert len(visible) == len(sources), slug


def snapshot() -> list[dict]:
    records = json.loads((DATA / "catalog.json").read_text())
    audit = json.loads((DATA / "audit.json").read_text())
    assert len({r["id"] for r in records}) == len(records) == 1017
    assert Counter(r["accessMode"] for r in records) == Counter(direct=329, external=633, gated=37, archive=18)
    held = "zenodo_lyonia_petal_transmission_uvvisnir_wave3"
    assert all(r["id"] != held for r in records)
    assert not (DATA / f"{held}.json").exists() and not (DATA / f"{held}.claims.gz").exists()
    assert len(audit["fields"]) == 173
    counts: Counter = Counter()
    states: Counter = Counter()
    for r in records:
        detail = json.loads((DATA / (r["id"] + ".json")).read_text())
        check_record(r, detail)
        key = detail["review"]["dataset_id"]
        with gzip.open(DATA / (key + ".claims.gz")) as stream:
            doc = json.load(stream)
        claims = doc["claims"] + doc["retained_claims"]
        assert all(c["field_path"] in audit["fields"] and c["subject"]["dataset_id"] == key for c in claims)
        assert detail["coverage"].keys() == audit["fields"].keys()
        states.update(detail["coverage"].values())
        counts["assertions"] += len(claims)
        counts["blocks"] += len(detail["blocks"])
        counts["facts"] += sum(row[0] != "prior" for values in detail["facts"].values() for row in values)
        exp = detail["experiments"]

        def scenario(row):
            return tuple(row[k] for k in ("ID", "source", "target", "task", "domain", "y", "kind", "unit"))

        tasks = [scenario(t) for t in exp.get("tasks", [])]
        assert len(tasks) == len(set(tasks))
        for m in exp.get("metrics", []):
            assert scenario(m) in tasks
            counts["metrics"] += 1
        counts.update(t["kind"] for t in exp.get("tasks", []))
    assert counts == Counter(assertions=240368, blocks=19853, facts=50951, external=311, internal=191, metrics=2776), counts
    assert sum(states.values()) == 175941 and states["conflict"] == 44
    assert sum(states[k] for k in ("prior", "added", "revisited")) == audit["totals"]["documented"] == 28461
    if any(r["signalStatus"] == "Selected blocks" for r in records):
        recent = [r for r in records if r["sid"] and r["curveCount"]]
        assert len(recent) == 554 and sum(bool(r["pcaCount"]) for r in recent) == 526
        assert sum(r["curveCount"] for r in records) == 4138
        assert sum(r["pcaCount"] for r in records) == 2044
        assert sum("Calculated modes" in r["features"] for r in records) == 3
    print("Validated", counts, flush=True)
    return records


def browse(records: list[dict], every: bool) -> None:
    from playwright.sync_api import sync_playwright

    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM"))
        page = browser.new_page(viewport={"width": 1440, "height": 960})
        page.set_default_timeout(6000)
        errors = []
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.on("response", lambda r: errors.append((r.status, r.url)) if r.status >= 400 else None)
        page.on("request", lambda r: errors.append(r.url) if not r.url.startswith(BASE.split("#")[0]) else None)

        def fits():
            assert not errors, (page.url, errors)
            assert page.evaluate("document.documentElement.scrollWidth <= innerWidth"), page.url

        def record(key, tab="Overview"):
            page.goto(BASE + "record/" + key + "/" + tab)
            page.wait_for_function(
                """([id,tab])=>document.querySelector('.endline small')?.textContent.endsWith('· '+id)
                &&document.querySelector('.tabs a[aria-current]')?.getAttribute('href').endsWith('/'+tab)""",
                arg=[key, tab],
                polling=10,
            )
            fits()

        page.goto(BASE.split("#")[0])
        page.locator(".viz-card").first.wait_for()
        assert page.locator(".viz-card").count() == 13
        assert page.locator(".kpis b").first.inner_text() == "772"
        assert page.locator('.bankCharts a[href^="#/record/"] .pt').count() > 0
        assert not page.locator('.bankCharts a[href^="dataset/"]').count()
        page.set_viewport_size({"width": 390, "height": 920})
        fits()
        page.set_viewport_size({"width": 1440, "height": 960})
        active = [r for r in records if r["accessMode"] != "archive"]
        page.locator(".intro .primary").click()
        page.locator(".cardGrid").wait_for()
        assert page.locator(".bankCard").count() == len(active)
        assert not page.locator("#entry-S0345, .catalog .pager").count()
        page.locator('.catalogtop a[href="#/archive"]').click(timeout=20000)
        page.locator(".coverage .panel").first.wait_for()
        assert page.locator('.coverage a[href^="#/record/"]').count() == len(records) - len(active)
        assert page.locator('.coverage a[href="#/record/S0345/Access"]').count() == 1
        page.locator('.coverage a[href="#/catalog"]').click()
        for mode, title in (("direct", "Get & prepare"), ("external", "External access"), ("gated", "Gated access")):
            page.locator("aside .radio", has_text=title).click(timeout=20000)
            expected = {r["id"] for r in records if r["accessMode"] == mode}
            assert set(page.locator(".bankCard .rowname").evaluate_all("links => links.map(a => a.id.slice(6))")) == expected
        page.locator("aside .radio", has_text="All records").click(timeout=20000)

        assert "—" not in page.locator(".bankCard dd").all_text_contents()
        assert "489" in page.locator(".bankCard:has(#entry-cordoba_cereals_nir) dl").inner_text()
        assert "Rows" in page.locator(".bankCard:has(#entry-cordoba_cereals_nir) dl").inner_text()
        if spatial := [r for r in records if r["image"]]:
            images = page.locator(".chipline").get_by_role("button", name="Images", exact=True)
            images.click()
            assert page.locator(".bankCard .sampleThumb img").count() == len(spatial)
            images.click()

        assert page.locator(".bankCard .domain").count() == len(active)
        page.locator(".results .switch button").last.click(timeout=20000)
        page.locator(".catalogGrid tbody").wait_for(timeout=20000)
        assert page.locator(".catalogGrid tbody tr").count() == len(active)
        assert "Channels" in page.locator(".catalogGrid thead").inner_text()
        page.locator(".results .switch button").first.click(timeout=20000)
        page.locator(".cardGrid").wait_for(timeout=20000)
        page.get_by_label("Task", exact=True).select_option("classification")
        assert page.locator(".bankCard").count() == sum("classification" in (r["task"] or "") for r in active)
        page.get_by_label("Task", exact=True).select_option("")

        page.locator(".search input").fill("S0002")
        assert page.locator(".rowname").count() == 1
        with page.expect_download() as downloaded:
            page.locator(".csv").click()
        selection = downloaded.value.path().read_text()
        assert "S0002" in selection and "S0005" not in selection
        page.locator(".rowname").click()
        page.locator(".plot").wait_for()
        assert page.locator(".plot .n4viz-band").evaluate("el=>getComputedStyle(el).fill") == "rgb(76, 216, 189)"
        assert "95.9%" in page.locator(".insights").inner_text()
        assert "723.53" in page.locator(".insights").inner_text()
        for chart in ("binned", "pca", "correlation"):
            assert page.locator(".insights .n4viz-" + chart).count() == 1
        page.locator(".plot").press("ArrowRight")
        assert page.locator(".tip").is_visible()
        page.get_by_label("Envelope").select_option("off")
        assert page.locator(".plot .n4viz-band").count() == 0
        page.get_by_label("Expand signal").click()
        page.locator("dialog").wait_for()
        page.keyboard.press("Escape")
        page.get_by_role("button", name="Get dataset").click()
        assert "bank.get" in page.locator("dialog").inner_text()
        page.locator("dialog summary", has_text="Already have the files?").click()
        page.locator("dialog pre", has_text='path="/path/to/downloads"').wait_for()
        page.keyboard.press("Escape")
        page.locator("a.sourceJump[href$='variables.reference_method']").click()
        page.locator(".disclosure[open] .fact").first.wait_for()
        assert "Reported" in page.locator(".disclosure[open]").first.inner_text()
        page.goto(BASE + "catalog")
        page.get_by_label("Clear", exact=True).click()
        picks = page.locator('button[aria-label^="Compare "]')
        for index in range(4):
            picks.nth(index).click()
        assert picks.nth(4).is_disabled()
        page.locator(".dock a").click()
        page.locator("thead th").first.wait_for()
        assert page.locator("thead th").count() == 5
        page.locator(".compareGrid .spark").first.wait_for()
        source_choice = page.locator(".compareGrid select").first
        initial = page.locator(".compareGrid .spark path").first.get_attribute("d")
        source_choice.select_option(index=1)
        assert page.locator(".compareGrid .spark path").first.get_attribute("d") != initial
        size = page.locator(".compareGrid tr").count()
        page.get_by_label("Differences only").check()
        assert page.locator(".compareGrid tr").count() < size
        page.set_viewport_size({"width": 390, "height": 920})
        fits()
        page.set_viewport_size({"width": 1440, "height": 960})
        page.locator(".compareGrid thead button").first.click()
        page.locator(".addRecord input").fill("S0005")
        page.locator(".suggestions button").first.click()
        assert page.locator("thead th").count() == 5
        page.goto(BASE + "catalog")
        page.get_by_label("Clear comparison").click()
        page.get_by_label("Spectral curves", exact=True).select_option(label="No finite signal")
        assert page.locator(".rowname").count() == 4
        page.get_by_label("Spectral curves", exact=True).select_option("")
        page.get_by_label("Source rights review", exact=True).select_option("restricted")
        assert page.locator(".rowname").count() == 5
        page.get_by_label("Source rights review", exact=True).select_option("")
        page.get_by_label("Coverage", exact=True).select_option("Postharvest tasks")
        assert page.locator(".rowname").count() == 15
        h = "huelva_citrus_leaf_nitrogen"
        for width in (1440, 390):
            page.set_viewport_size({"width": width, "height": 900})
            for tab in ("Overview", "Signals", "Variables", "Design", "Quality", "Sources", "Access"):
                record(h, tab)
                if tab == "Quality":
                    page.locator(".search input").fill("spike_rate")
                    page.get_by_text("Spike rate", exact=True).click()
                    assert "Exact value" in page.locator("main").inner_text()
                if tab == "Sources":
                    page.get_by_text("Documents, subjects, computations and content bindings").wait_for()
                    page.get_by_label("Field status").select_option("all")
                    assert "173 fields" in page.locator("main").inner_text()
                    page.locator(".disclosure summary").first.click()
                fits()
            page.goto(BASE + "catalog")
            page.locator(".rowname").first.wait_for()
            fits()
            record("acetylated_pine")
            assert page.locator(".ministats b").all_text_contents()[:2] == ["8", "12"]
            record("S0345")
            assert page.locator(".documentary").count() == 1
            assert not page.locator(".plot, .n4viz-pca, .n4viz-correlation").count()
            assert "2027-04-10" in page.locator(".documentary").inner_text()
            record("S0345", "Access")
            assert "2027-04-10" in page.locator("main").inner_text()
            assert "dataverse.cirad.fr" in page.locator("a.btn").first.get_attribute("href")
            record("perten_cereals_nir", "Results")
            assert "2.207" in page.locator(".scores").first.inner_text()
            page.get_by_label("Validation").select_option("internal")
            assert "6 tasks" in page.locator("main").inner_text()
            record("S0265")
            if page.locator(".scene").count():
                page.get_by_label("Wavelength", exact=True).press("ArrowRight")
                assert "1000 nm" in page.locator(".scene h2").inner_text()
            record("S0265", "Design")
            page.locator(".search input").fill("030e92522246bfe4")
            assert "64x64x421" in page.locator("main").inner_text()
            source = page.get_by_label("Source", exact=True)
            target = page.get_by_label("Target", exact=True)
            corr_x = page.get_by_label("Correlation source", exact=True)
            corr_y = page.get_by_label("Correlation target", exact=True)
            pca_x = page.get_by_label("PCA source", exact=True)
            record("pill_atr")
            assert "Single observation" in page.locator(".legend").inner_text()
            assert not page.locator(".n4viz-band").count()
            record("ossl_afsis1_visnir_soil_all_y")
            assert not page.locator(".plot").count()
            assert "non-finite" in page.locator(".idFallback").inner_text()
            record("acetylated_pine_decay")
            assert page.locator(".plot .n4viz-line").count() == 1
            corr_y.select_option("0")
            assert target.input_value() == "0"
            assert page.locator(".n4viz-correlation").count() == 0
            assert "No channel correlation recorded" in page.locator(".insights").inner_text()
            target.select_option("2")
            assert page.locator(".n4viz-correlation").count() == 1

            record("padua_butter_nir")
            assert source.locator("option").count() == corr_x.locator("option").count() == 4
            assert target.locator("option").count() == corr_y.locator("option").count() == 31
            assert "250 displayed" in page.locator(".idTrace").inner_text()
            assert "0.491" in page.locator(".chartPair + .reading").inner_text()
            traces = set()
            for i, picker in enumerate((source, source, pca_x, corr_x)):
                picker.select_option(str(i))
                assert source.input_value() == pca_x.input_value() == corr_x.input_value() == str(i)
                traces.add(page.locator(".plot .n4viz-line").get_attribute("d"))
            assert len(traces) == 4
            corr_x.select_option("1")
            assert "0.311" in page.locator(".chartPair + .reading").inner_text()
            target.select_option("2")
            fits()
            assert corr_y.input_value() == "2"
            assert "0.345" in page.locator(".chartPair + .reading").inner_text()
            assert "c4_0" in page.locator(".dist .n4viz-binned").text_content()
            corr_y.select_option("30")
            assert target.input_value() == "30"
            assert "n6" in page.locator(".dist .n4viz-binned").text_content()
            record("padua_butter_nir", "Signals")
            assert source.input_value() == "1" and target.input_value() == "30"
            target.select_option("2")
            assert "c4_0" in page.locator(".disclosure[open] > summary").inner_text()
            fits()
            record("new_dec26_s0054", "Sources")
            page.get_by_label("Field status").select_option("conflict")
            assert page.locator(".tag.red").count() > 0
            record("new_dec26_s0413")
            if any(r["signalStatus"] == "Selected blocks" for r in records):
                record("S0382")
                assert "pixels" in page.locator(".idValues").inner_text()
                if page.locator(".sampleZoom").count():
                    assert "288" in page.locator(".idValues").inner_text() and "576" in page.locator(".idValues").inner_text()
                    preview = page.locator(".sampleZoom img")
                    initial_image = preview.get_attribute("src")
                    page.locator(".bandStrip button").nth(2).click()
                    assert preview.get_attribute("src") != initial_image and "471.26 nm" in page.locator(".sampleTools").inner_text()
                    page.locator(".sampleZoom").click()
                    page.locator("dialog .sceneLarge").wait_for()
                    page.keyboard.press("Escape")
                    source.select_option("1")
                    assert preview.get_attribute("src") != initial_image and page.locator(".bandStrip button").first.get_attribute("aria-pressed") == "true"
                    page.locator(".sampleTools .jump").click()
                    page.locator(".plot").first.wait_for()
                    record("S0382")

                source.select_option("1")
                assert pca_x.input_value() == "1" and "FX17" in source.locator("option:checked").inner_text()
                assert "occupied cells" in page.locator(".insights").inner_text()
                record("new_dec26_s0057")
                assert "Relative median" in page.locator(".idTrace").inner_text()
                assert not page.locator(".n4viz-band").count()
                record("S0700")
                assert page.locator(".n4viz-binned").count() == 2 and not page.locator(".n4viz-pca").count()
            record("S0700", "Access")
            page.get_by_text("Review the source terms").click()
            assert "identity.access_and_license" in page.url
            record("S0382", "Access")
            assert "Large download" in page.locator(".notice.flag").first.inner_text()
            assert 'bank.get("S0382", output="raw")' in page.locator(".codebox pre").first.inner_text()
            page.locator("summary", has_text="Already have the files?").click()
            page.locator("pre", has_text='io_spec=spec, output="io"').wait_for()
            assert not page.locator("pre", has_text='path="/path/to/bundle"').count()
            record("fertigation_dso", "Access")
            page.locator("summary", has_text="Other output formats").click()
            page.locator("pre", has_text='output="standard"').wait_for()
            assert page.locator("summary", has_text="Original file checksums").count() == 1
            record("harvard_dataverse_malaria_anopheles_gambiae_nir", "Access")
            assert "Gated access" in page.locator(".mast").inner_text()
            page.locator("summary", has_text="Already have the files?").click()
            page.locator("pre", has_text='path="/path/to/downloads"').wait_for()
            record("new_dec26_s0057", "Access")
            assert "Gated access" in page.locator(".mast").inner_text()
            assert not page.locator(".codebox").count()
            record("grapevine_leaftraits_multisensor_nir", "Access")
            assert "External access" in page.locator(".mast").inner_text()
            assert "Public · Provider terms" in page.locator(".mast").inner_text()
            assert not page.get_by_text("Read an authorized project record").count()
            page.goto(BASE + "coverage")
            with page.expect_download() as downloaded:
                page.get_by_role("button", name="Record audit CSV").click()
            with downloaded.value.path().open(newline="") as stream:
                audit_rows = list(csv.DictReader(stream))
            assert len(audit_rows) == len(records)
            assert sum(int(x["curveCount"]) for x in audit_rows) == sum(r["curveCount"] for r in records)
            assert sum(x["reviewUrl"].endswith("/Sources/conflict") for x in audit_rows) == 32
            page.get_by_role("button", name="Metrics · 175").click()
            assert page.locator(".disclosure").count() == 175
            fits()
        if every:
            pairs = 0
            for r in records:
                record(r["id"])
                assert bool(page.locator(".idTrace .plot, .sampleZoom").count()) == bool(r["curveCount"]), r["id"]
                if r["image"]:
                    assert page.locator(".sampleZoom img").get_attribute("src") == r["image"], r["id"]
                    page.wait_for_function('document.querySelector(".sampleZoom img")?.naturalWidth > 0')
                if {"PCA scores", "Target histogram"}.issubset(r["features"]):
                    assert page.locator(".insights .n4viz-pca").count() == 1, r["id"]
                    assert page.locator(".insights .n4viz-binned").count() == 1, r["id"]
                    pairs += 1
            assert pairs == sum(bool(r["pcaCount"] and r["histogramCount"]) for r in records)
        fits()
        print("Browser checks passed", "including all mobile overviews" if every else "")
        browser.close()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--all", action="store_true")
    browse(snapshot(), parser.parse_args().all)
