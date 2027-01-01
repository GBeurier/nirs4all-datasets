// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
"use strict";

const assert = require("node:assert/strict");
const { readFile } = require("node:fs/promises");
const { chromium } = require("playwright");

const desktop = { width: 1440, height: 960 };
const mobile = { width: 390, height: 900 };

function baseUrl(value) {
    if (!value) {
        throw new Error("Usage: node prototype/check-browser.cjs URL");
    }
    const root = new URL(value);
    assert.ok(["http:", "https:"].includes(root.protocol), "Expected an HTTP(S) preview URL");
    assert.ok(!root.username && !root.password && !root.search && !root.hash, "Expected a plain preview base URL");
    root.pathname = root.pathname.replace(/\/*$/, "/");
    return root.href;
}

function example(rows, predicate, name) {
    const row = rows.find(predicate);
    assert.ok(row, `Missing smoke-test record for ${name}`);
    return row;
}

async function readJson(page, root, name) {
    const response = await page.request.get(root + "data/" + name + ".json", { maxRedirects: 0 });
    assert.equal(response.status(), 200, `Could not load ${name}.json from the preview`);
    return response.json();
}

async function downloadJson(page, name) {
    const [download] = await Promise.all([
        page.waitForEvent("download"),
        page.getByRole("link", { name, exact: true }).click(),
    ]);
    const path = await download.path();
    return JSON.parse(await readFile(path, "utf8"));
}

async function smoke(root, browser) {
    const context = await browser.newContext({ viewport: desktop, acceptDownloads: true });
    const page = await context.newPage();
    page.setDefaultTimeout(12000);
    const errors = [];
    await context.route("**/*", (route) => {
        const url = route.request().url();
        if (url.includes(".claims.gz") || ![root, "data:", "blob:"].some((prefix) => url.startsWith(prefix))) {
            errors.push(`Unexpected request ${url}`);
            return route.abort();
        }
        return route.continue();
    });
    page.on("pageerror", (error) => errors.push(error.message));
    page.on("response", (response) => {
        if (response.status() >= 400) {
            errors.push(`${response.status()} ${response.url()}`);
        }
    });
    page.on("requestfailed", (request) => {
        const failure = request.failure()?.errorText;
        if (failure !== "net::ERR_ABORTED") {
            errors.push(`${failure} ${request.url()}`);
        }
    });

    async function fits() {
        const view = await page.evaluate(async () => {
            await document.fonts.ready;
            await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
            return { width: document.documentElement.scrollWidth, viewport: innerWidth };
        });
        assert.deepEqual(errors, [], `Page errors at ${page.url()}`);
        assert.ok(view.width <= view.viewport, `Horizontal overflow at ${page.url()} (${view.width}px in ${view.viewport}px)`);
        const links = await page.locator('a[target="_blank"]').evaluateAll((anchors) => anchors.every((anchor) => {
            if (!anchor.hasAttribute("href")) return false;
            const url = new URL(anchor.href);
            return ["http:", "https:"].includes(url.protocol)
                && !url.username && !url.password && anchor.relList.contains("noreferrer");
        }));
        assert.ok(links, `Unexpected external link at ${page.url()}`);
    }

    async function record(slug, tab = "Overview") {
        await page.goto(`${root}#/record/${slug}/${tab}`);
        await page.waitForFunction(([expectedSlug, expectedTab]) =>
            document.querySelector(".endline small")?.textContent.endsWith("· " + expectedSlug)
            && document.querySelector(".tabs a[aria-current]")?.getAttribute("href").endsWith("/" + expectedTab),
        [slug, tab]);
    }

    async function count(selector, expected) {
        await page.waitForFunction(([css, size]) => document.querySelectorAll(css).length === size, [selector, expected]);
    }

    const [rows, audit] = await Promise.all([readJson(page, root, "catalog"), readJson(page, root, "audit")]);
    assert.ok(Array.isArray(rows) && rows.length > 0 && audit.public === true, "Expected the public preview");
    const active = rows.filter((row) => row.accessMode !== "archive");
    const number = new Intl.NumberFormat("en-US");
    await page.goto(root);
    await count(".viz-card", 13);
    assert.equal(await page.locator(".kpis b").first().innerText(), number.format(rows.filter((row) => row.tier).length));
    assert.equal(
        await page.locator(".kpis div", { hasText: "direct imports" }).locator("b").innerText(),
        number.format(rows.filter((row) => row.accessMode === "direct").length),
    );
    assert.equal(
        await page.locator(".kpis div", { hasText: "open redistribution" }).locator("b").innerText(),
        number.format(rows.filter((row) => row.tier === "public").length),
    );
    await page.getByRole("link", { name: "Use the Rust CLI" }).waitFor();
    assert.ok(await page.locator('.bankCharts a[href^="#/record/"] .pt').count());
    await page.setViewportSize(mobile);
    await fits();
    await page.setViewportSize(desktop);
    await page.getByRole("link", { name: "Browse the catalog" }).click();

    const cardSelector = ".bankCard .rowname";
    const cards = page.locator(cardSelector);
    await count(cardSelector, active.length);
    assert.deepEqual(
        new Set(await cards.evaluateAll((links) => links.map((link) => link.id.slice(6)))),
        new Set(active.map((row) => row.id)),
    );
    assert.equal(await page.locator(".catalog .pager").count(), 0);
    await fits();

    const rights = page.getByLabel("Dataset rights", { exact: true });
    assert.equal(await rights.locator('option[value="private"]').count(), 0);
    for (const tier of ["public", "public_origin"]) {
        await rights.selectOption(tier);
        await count(cardSelector, active.filter(row => row.tier === tier).length);
    }
    await rights.selectOption("");
    const gated = active.filter(row => row.accessMode === "gated");
    await page.locator("aside .radio", { hasText: "Gated access" }).click();
    await count(cardSelector, gated.length);
    assert.deepEqual(new Set(await cards.evaluateAll(links => links.map(link => link.id.slice(6)))), new Set(gated.map(row => row.id)));
    await page.locator("aside .radio", { hasText: "All records" }).click();
    await count(cardSelector, active.length);

    assert.equal(rows.filter(row => row.inputs?.length).length, 774);
    const inputFilter = page.getByLabel("Accepted input", {exact: true});
    for (const kind of ["canonical", "standard_tables", "originals"]) {
        await inputFilter.selectOption(kind);
        await count(cardSelector, active.filter(row => row.inputs?.includes(kind)).length);
    }
    await inputFilter.selectOption("");
    const switcher = page.locator(".results .switch button");
    await switcher.last().click();
    await count(".catalogGrid tbody tr", active.length);
    assert.match(await page.locator(".catalogGrid thead").innerText(), /Channels/);
    assert.equal(await page.locator(".catalog .pager").count(), 0);
    await page.setViewportSize(mobile);
    await fits();
    await page.setViewportSize(desktop);
    await switcher.first().click();
    await cards.first().waitFor();

    const picks = page.locator('button[aria-label^="Compare "]');
    for (let index = 0; index < 4; index += 1) {
        await picks.nth(index).click();
    }
    assert.ok(await picks.nth(4).isDisabled());
    await page.locator(".dock a").click();
    await count(".compareGrid thead th", 5);
    await page.locator(".compareGrid .spark").first().waitFor();
    const rowsBefore = await page.locator(".compareGrid tr").count();
    await page.getByLabel("Differences only").check();
    await page.waitForFunction((before) => document.querySelectorAll(".compareGrid tr").length < before, rowsBefore);
    await page.setViewportSize(mobile);
    await fits();
    await page.setViewportSize(desktop);
    await page.goto(root + "#/catalog");
    await page.getByLabel("Clear comparison").click();
    await page.locator(".search input").fill("padua_butter_nir");
    await count(cardSelector, 1);
    await cards.first().click();
    await page.locator(".plot").waitFor();

    const butter = "padua_butter_nir";
    const image = example(rows, (row) => row.image, "spatial image");
    const embargo = example(rows, (row) => row.sid === "S0345", "embargo");
    for (const viewport of [desktop, mobile]) {
        await page.setViewportSize(viewport);
        await record("dryad_tree_tissue_nsc_nir_manual", "Literature");
        const picker = page.locator('select[id$="-target"]').first();
        await picker.selectOption({ index: 1 });
        await page.locator('select[id$="-metric"]').first().selectOption({ index: 1 });
        await page.locator(".literature-panel tbody tr").first().waitFor();
        await fits();
        await record("S0262", "Literature");
        await page.getByText(/Documented study S0262/).waitFor();
        await fits();
        await record(butter);
        const source = page.getByLabel("Source", { exact: true });
        const target = page.getByLabel("Target", { exact: true });
        const corrX = page.getByLabel("Correlation source", { exact: true });
        const corrY = page.getByLabel("Correlation target", { exact: true });
        const pcaX = page.getByLabel("PCA source", { exact: true });
        const line = page.locator(".plot .n4viz-line").first();
        assert.equal(await source.locator("option").count(), 4);
        assert.equal(await corrX.locator("option").count(), 4);
        assert.equal(await target.locator("option").count(), 31);
        assert.equal(await corrY.locator("option").count(), 31);
        const traces = new Set();
        for (const [index, picker] of [source, source, pcaX, corrX].entries()) {
            const value = String(index);
            const previous = await line.getAttribute("d");
            const changed = await picker.inputValue() !== value;
            await picker.selectOption(value);
            if (changed) {
                await page.waitForFunction((before) => {
                    const path = document.querySelector(".plot .n4viz-line")?.getAttribute("d");
                    return path && path !== before;
                }, previous);
            }
            assert.deepEqual(await Promise.all([source.inputValue(), pcaX.inputValue(), corrX.inputValue()]),
                [value, value, value]);
            traces.add(await line.getAttribute("d"));
        }
        assert.equal(traces.size, 4);
        await corrX.selectOption("1");
        await target.selectOption("2");
        assert.equal(await corrY.inputValue(), "2");
        await page.locator(".chartPair + .reading", { hasText: "0.345" }).waitFor();
        await page.waitForFunction(() => document.querySelector(".dist .n4viz-binned")?.textContent.includes("c4_0"));
        await corrY.selectOption("30");
        assert.equal(await target.inputValue(), "30");
        await page.waitForFunction(() => document.querySelector(".dist .n4viz-binned")?.textContent.includes("n6"));
        await page.locator('.tabs a[href$="/Signals"]').click();
        await page.locator('.tabs a[aria-current][href$="/Signals"]').waitFor();
        assert.equal(await source.inputValue(), "1");
        assert.equal(await target.inputValue(), "30");
        await fits();

        await page.locator('.tabs a[href$="/Sources"]').click();
        await page.getByLabel("Field status").selectOption("all");
        await page.locator(".ph strong", { hasText: new RegExp(`^${Object.keys(audit.fields).length} fields$`) }).waitFor();
        await page.locator(".disclosure summary").first().click();
        await page.locator(".disclosure[open]").first().waitFor();
        assert.equal(await page.locator(".disclosure .fact").count(), 0);
        await fits();

        await page.locator('.tabs a[href$="/Access"]').click();
        await page.getByRole("heading", { name: "Acquisition", exact: true }).waitFor();
        assert.equal((await downloadJson(page, "Card JSON")).identity.id, butter);
        assert.ok((await downloadJson(page, "Croissant JSON")).recordSet?.length);
        await fits();

        await record(image.id);
        const preview = page.locator(".sampleZoom img");
        await preview.waitFor();
        assert.equal(await preview.getAttribute("src"), image.image);
        assert.ok(await page.locator(".imageCredit a").count());
        await page.locator(".bandStrip button").nth(2).click();
        await page.waitForFunction((original) => {
            const img = document.querySelector(".sampleZoom img");
            return img && img.getAttribute("src") !== original && img.complete && img.naturalWidth > 0;
        }, image.image);
        await page.getByRole("button", { name: "Expand spatial image" }).click();
        const scene = page.locator("dialog .sceneLarge");
        await scene.waitFor();
        await page.keyboard.press("Escape");
        await scene.waitFor({ state: "hidden" });
        await fits();

        await page.goto(root + "#/catalog");
        await page.locator('.catalogtop a[href="#/archive"]').click();
        await count('.coverage a[href^="#/record/"]', rows.length - active.length);
        await page.locator(`.coverage a[href="#/record/${embargo.id}/Access"]`).click();
        await page.getByText("Reported embargo through 2027-04-10", { exact: false }).waitFor();
        assert.equal(await page.getByRole("link", { name: "Card JSON" }).count(), 0);
        await fits();
    }

    await page.goto(root + "catalog.html");
    await page.waitForURL(root + "#/catalog");
    await cards.first().waitFor();
    await fits();
    const projected = example(rows, (row) => row.tier === "public_origin" && row.pcaCount, "restricted PCA projection");
    await record(projected.id);
    await page.getByText("Cells containing one spectrum are omitted.", { exact: false }).waitFor();
    await fits();
    for (const restricted of rows.filter((row) => row.originReview === "restricted" || row.access === "Token" || (row.tier === "public_origin" && row.retrievalStatus === "documented_only"))) {
        await record(restricted.id);
        assert.match(await page.locator(".mast").innerText(), /Public · Provider terms/);
        const detail = await readJson(page, root, restricted.id);
        assert.equal(detail.card.identity.tier, "public_origin");
        assert.equal(detail.card.governance.tier, "public_origin");
        assert.equal(detail.descriptor.ids, undefined);
        assert.equal(await page.locator(".n4viz-pca").count(), 0);
        await fits();
    }

    for (const tier of ["public_origin", null]) {
        const original = example(rows, (row) => row.access === "Files" && row.tier === tier, `provider original (${tier})`);
        await record(original.id, "Access");
        await page.getByRole("link", { name: /Provider page|Open original file/ }).first().waitFor();
        assert.equal(await page.locator(".codebox pre").count(), 0);
        await fits();
    }

    await record(butter, "Access");
    await page.getByText(`n4ds originals "${butter}"`, { exact: true }).waitFor();
    assert.equal(await page.getByText("pip install", { exact: false }).count(), 0);
    await page.getByText("Prepare the provider’s originals", { exact: true }).click();
    await page.getByText(`n4ds get "${butter}" --source "X1" --out ./prepared`, { exact: true }).waitFor();
    await page.getByText("Open a local standardized copy", { exact: true }).click();
    await page.getByText(`n4ds get "${butter}" --source "X1" --path ./standard-tables --out ./prepared`, { exact: true }).waitFor();
    await page.getByText("JavaScript · WASM", { exact: true }).first().waitFor();
    await fits();

    await page.getByLabel("Provider source", { exact: true }).selectOption("X2");
    await page.getByLabel("Prepared source", { exact: true }).selectOption("X3");
    await page.getByText(`n4ds get "${butter}" --source "X2" --out ./prepared`, { exact: true }).waitFor();
    await page.getByText(`n4ds get "${butter}" --source "X3" --path ./standard-tables --out ./prepared`, { exact: true }).waitFor();
    await record("chembl_ir_raman_multiblock", "Access");
    await page.getByText("Open a local standardized copy", { exact: true }).click();
    await page.getByText("The historical table has 512 coordinates", {exact: false}).waitFor();
    for (const id of ["chembl_ir_raman_multiblock", "fairdata_bovine_knee_ligament_nir_manual", "harvard_dataverse_forage_quality_visnir_manual"]) {
        assert.equal(rows.find(row => row.id === id).accessMode, "external");
    }
    await record("auravle_binary_raman", "Access");
    await page.getByText("The CLI retrieves the provider’s files and prepares the selected source.", { exact: false }).waitFor();
    await page.getByText('n4ds originals "auravle_binary_raman"', { exact: true }).waitFor();
    assert.equal(rows.find(row => row.id === "auravle_binary_raman").accessMode, "direct");
    await page.getByText("Prepare the provider’s originals", { exact: true }).click();
    await page.getByText('n4ds get "auravle_binary_raman" --source "X1" --out ./prepared', { exact: true }).waitFor();
    await page.getByText("Open a local standardized copy", { exact: true }).click();
    await page.getByText('n4ds get "auravle_binary_raman" --source "X1" --path ./standard-tables --out ./prepared', { exact: true }).waitFor();
    await fits();

    await record("cocoa_scenes", "Access");
    await page.getByText('n4ds originals "cocoa_scenes" --max-total-bytes 7542692914', {exact: true}).waitFor();
    await page.getByText("Prepare the provider’s originals", { exact: true }).click();
    await page.getByText('n4ds get "cocoa_scenes" --source "X1" --max-total-bytes 7542692914 --out ./prepared', {exact: true}).waitFor();
    await page.getByText("This archive exceeds the WASM32 file size limit.", { exact: false }).waitFor();
    await fits();

    await record("apple_bolzano", "Access");
    await page.getByText("Prepare the provider’s originals", { exact: true }).click();
    await page.getByText('n4ds get "apple_bolzano" --source "X" --out ./prepared', { exact: true }).waitFor();
    await fits();

    for (const [id, title, source, folder] of [
        ["corn_eigenvector_nir", "Prepare the provider’s originals", "X1", "originals"],
        ["corn_eigenvector_nir", "Open a local standardized copy", "X1", "standard-tables"],
        ["new_dec26_s0525", "Prepare the provider’s originals", "X", "originals"],
        ["new_dec26_s0525", "Open a local canonical edition", "X", "standard-tables"],
        ["au_formulations_ir", "Open a local canonical edition", "X1", "standard-tables"],
        ["nir_atr_archive", "Prepare the provider’s originals", "X1", "originals"],
    ]) {
        await record(id, "Access");
        await page.getByText(title, { exact: true }).click();
        await page.getByText(`n4ds get "${id}" --source "${source}" --path ./${folder} --out ./prepared`, {exact:true}).waitFor();
        assert.equal(await page.getByText(`n4ds originals "${id}"`, { exact: true }).count(),0);
        await fits();
    }

    for (const action of ["Guestbook", "Request", "Provider", "Token", "Embargo", "Withdrawn", "Duplicate"]) {
        if (action === "Token" && !rows.some(row => row.access === action)) continue;
        const external = example(rows, (row) => row.access === action, action);
        if (["Guestbook", "Request", "Token"].includes(action)) assert.equal(external.accessMode, "gated");
        if (action === "Guestbook") assert.equal(external.localRecipe, true);
        await record(external.id, "Access");
        assert.equal(await page.locator(".codebox pre").count(), 0, external.id);
        if (action === "Token") {
            await page.getByText("Read an authorized project record", { exact: true }).click();
            const template = await page.locator(".codebox pre").innerText();
            for (const fragment of [
                "curl --disable", "--no-location", "--output project-record.json",
                '--header "@${DATASETS_AUTH_HEADER_FILE:?}"',
                '"${DATASETS_SERVICE_URL:?}/v1/records/${DATASETS_RECORD_ID:?}"',
            ]) {
                assert.ok(template.includes(fragment), `Missing project command fragment: ${fragment}`);
            }
            assert.ok(!template.includes("Authorization:"));
        }
        await fits();
    }
    await record("grapevine_leaftraits_multisensor_nir", "Access");
    await page.getByText("no download route has been verified", { exact: false }).waitFor();
    assert.equal(await page.getByText("Read an authorized project record", { exact: true }).count(), 0);
    await page.goto(`${root}dataset/${butter}.html`);
    await page.getByRole("link", { name: "Dataset overview" }).waitFor();
    await fits();
    await page.goto(`${root}dataset/${butter}.html#study`);
    await page.waitForURL(`${root}#/record/${butter}/Sources`);
    await page.getByLabel("Field status").waitFor();
    await fits();
    await page.goto(`${root}study/${embargo.sid}.html`);
    await page.waitForURL(`${root}#/record/${embargo.id}/Access`);
    await page.getByText("Reported embargo through 2027-04-10", { exact: false }).waitFor();
    await fits();
}

async function main() {
    const root = baseUrl(process.argv[2]);
    const browser = await chromium.launch({ executablePath: process.env.CHROMIUM || undefined });
    try {
        await smoke(root, browser);
        console.log("Chromium smoke passed at 1440 px and 390 px");
    } finally {
        await browser.close();
    }
}

main().catch((error) => {
    console.error(error);
    process.exitCode = 1;
});
