// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const [source, parserProject, extra] = process.argv.slice(2);
if (!source || !parserProject || extra) {
    throw new Error(
        "Usage: node scripts/import-literature.mjs <review checkout> <project with csv-parse installed>",
    );
}
const { parse } = createRequire(resolve(parserProject, "package.json"))(
    "csv-parse/sync",
);
const revision = "c2af293b0bc3e3ce564a68d8f76fcd55e6615f0c";
const pinned = (name) =>
    execFileSync(
        "git",
        ["-C", source, "show", revision + ":integration/" + name],
        {
            encoding: "utf8",
            maxBuffer: 8 * 1024 * 1024,
        },
    );
const readCsv = (name) =>
    parse(pinned(name), {
        columns: true,
        delimiter: ";",
        skip_empty_lines: true,
    });
const csv = (name) => readCsv("curation/" + name);
const index = JSON.parse(readFileSync("catalog/index.json", "utf8")).datasets;
const edition = JSON.parse(pinned("curation/companion/edition.json"));
const companion = pinned("curation/companion/metadata.jsonl");
if (
    createHash("sha256").update(companion).digest("hex") !== edition.data_sha256
) {
    throw new Error("Companion digest mismatch");
}
const entries = companion.trimEnd().split("\n").map(JSON.parse);
if (
    entries.length !== edition.records ||
    new Set(entries.map(({ id }) => id)).size !== edition.records
) {
    throw new Error("Unexpected companion coverage");
}
const allowed = new Set([
    "uses_dataset",
    "documents_dataset",
    "declared_documentation",
    "cites_dataset",
]);
const historic = new Set([
    "previous_context",
    "previous_documentation",
    "documents_edition",
    "companion_study",
    "experimental_context",
]);
const reportScopes = new Set([
    "article_only",
    "study_only",
    "study_subset",
    "simulated_sensor",
    "additional_inputs",
]);
const publicationCoverage = JSON.parse(
    readFileSync("catalog/display/coverage.json", "utf8"),
).records;
const doiPattern = /^10\.\d{4,9}\/[a-z\d._()/+;:<>-]+$/i;
const unsafe =
    /(?:[a-z]+:\/\/|www\.|\.(?:pdf|zip|raw|parquet|npy|csv|html?|xlsx?|mat|npz|h5|hdr|tiff?)\b|\/(?:home|tmp|mnt|var|users)\/|\b[a-f\d]{64}\b|[\w.+-]+@[\w.-]+\.[a-z]+|(?:access_token|authorization|signature|api_key)=)/i;
const texts = {
    first_derivative: "First derivative",
    tissue_sample: "Tissue sample",
    stem_and_branches: "Stem and branches",
    "présence de corps étranger": "Foreign object presence",
    sucres: "Sugars",
    "matière grasse": "Fat",
    protéines: "Protein",
    lactose: "Lactose",
    "échantillon minéral": "Mineral sample",
    "fenêtre de 100 × 100 pixels": "100 × 100 pixel window",
    "moyenne spectrale par image": "Mean spectrum per image",
    "prélèvement de lait": "Milk sample",
    "Zone importante 350–2500 nm, transformation non établie":
        "Important region 350–2500 nm, transformation unspecified",
    "Zone importante 2500–15 375 nm, transformation non établie":
        "Important region 2500–15,375 nm, transformation unspecified",
    "RGB initialisé sur ImageNet, pas de 50 pixels, sans augmentation, Adam 0,0001, lots de 64, 100 époques":
        "RGB initialized on ImageNet, 50-pixel stride, no augmentation, Adam 0.0001, batch size 64, 100 epochs",
    "HSI (300 bands), pas de 50 pixels, sans augmentation, Adam 0,0001, lots de 64, 100 époques":
        "HSI (300 bands), 50-pixel stride, no augmentation, Adam 0.0001, batch size 64, 100 epochs",
    "Réflectance, segmentation SAM, moyenne des baies":
        "Reflectance, SAM segmentation, berry mean",
    "Réflectance, segmentation SAM, moyenne des baies, CV robuste tronquée à 5 %":
        "Reflectance, SAM segmentation, berry mean, robust CV trimmed at 5%",
    "Réflectance, segmentation SAM, moyenne des baies, CV robuste tronquée à 15 %":
        "Reflectance, SAM segmentation, berry mean, robust CV trimmed at 15%",
    "Réflectance, segmentation SAM, moyenne des baies, CV robuste tronquée à 20 %":
        "Reflectance, SAM segmentation, berry mean, robust CV trimmed at 20%",
    "Validation par retrait individuel": "Leave-one-out validation",
    "Cubes distincts 89/17/41, 28 747 fenêtres d’entraînement, 5 491 de validation et 13 243 de test":
        "Distinct cubes 89/17/41, 28,747 training windows, 5,491 validation windows, 13,243 test windows",
    "Test écartant les observations anormales, CV en 5 blocs sur 95, test 31":
        "Outliers excluded, 5-block CV on 95, test on 31",
    "Test écartant les observations anormales, CV en 5 blocs sur 48, test 15":
        "Outliers excluded, 5-block CV on 48, test on 15",
    "Test écartant les observations anormales, CV en 5 blocs sur 67, test 18":
        "Outliers excluded, 5-block CV on 67, test on 18",
    "CV par vache, 10 groupes sur calibration":
        "Cow-grouped CV, 10 calibration groups",
    "Validation duplex groupée par vache, environ 1/3":
        "Duplex validation grouped by cow, about one third",
    "Minéraux, Kirki, modèle retenu par les auteurs":
        "Minerals, Kirki, authors’ selected model",
    "Test, seuil de classification 0,5": "Test, classification threshold 0.5",
    "KS 117/30/100 after excluding 20140190":
        "KS 117/30/100 after one exclusion",
};
const scoreFields = [
    "target",
    "metric",
    "value",
    "unit",
    "dispersion_sd",
    "model",
    "preprocessing",
    "split",
    "population",
    "grain",
    "locator",
    "protocol_locator",
];

function publicText(text) {
    const trimmed = text
        .trim()
        .replace(/, 299 prélèvements, 71 vaches$/, ", 299 samples, 71 cows");
    if (unsafe.test(trimmed))
        throw new Error("A proposed literature field requires public review");
    return texts[trimmed] ?? trimmed;
}

function score(row) {
    if (!["reported", "reported_only"].includes(row.status))
        throw new Error("Unreviewed result");
    for (const key of ["value", "dispersion_sd"]) {
        const value = row[key];
        if (
            (key === "value" || value) &&
            !/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:e[+-]?\d+)?$/i.test(value)
        ) {
            throw new Error("A reported value requires review");
        }
    }
    const result = {};
    for (const key of scoreFields) {
        const value = publicText(row[key] ?? "");
        if (value) result[key] = value;
    }
    for (const key of [
        "n_calibration",
        "n_validation",
        "latent_variables",
        "predictors",
    ]) {
        if (!row[key]) continue;
        if (!/^\d+$/.test(row[key]))
            throw new Error("A reported count requires review");
        result[key] = Number(row[key]);
    }
    return result;
}

const registry = new Map(
    csv("catalog.csv").map((row) => [row.dataset_id, row]),
);
const inventory = JSON.parse(
    readFileSync("catalog/studies.json", "utf8"),
).studies;
const studies = new Map(
    inventory
        .filter(
            (row) =>
                !row.dataset &&
                !row.duplicate_of &&
                row.url?.startsWith("https://"),
        )
        .map((row) => [row.id, row.url]),
);
function siteRecord(key, reference) {
    const study = registry.get(key);
    if (
        study &&
        !study.upstream_id &&
        study.original_route === "study_only" &&
        studies.has(study.ID) &&
        publicationCoverage[study.ID] &&
        publicationCoverage[study.ID].originReview !== "restricted"
    )
        return study.ID;
    const id =
        study?.upstream_id ||
        inventory.find((s) => s.id === study?.ID)?.dataset;
    const record = index[id];
    if (
        !publicationCoverage[id] ||
        !["public", "public_origin"].includes(record?.descriptor.tier)
    )
        return null;
    // A public citation already present in the released descriptor is allowed
    // on a gated record. Scores still require a separately eligible record.
    if (
        reference &&
        record.descriptor.publications?.some((p) => p.doi === reference)
    )
        return id;
    if (
        publicationCoverage[id].originReview === "restricted" ||
        record.retrieval.status === "token_required"
    )
        return null;
    if (
        record.descriptor.tier === "public_origin" &&
        !record.descriptor.origin_sources.some(
            (origin) =>
                ["open", "manual"].includes(origin.access) &&
                !origin.credential_ref &&
                ["url", "doi", "dataverse", "zenodo"].includes(origin.kind) &&
                /^(?:https:\/\/|10\.)/.test(origin.locator),
        )
    )
        return null;
    return id;
}

const byId = new Map();
const references = new Map();
for (const row of csv("references.csv")) {
    const key = row.dataset_id + " " + row.reference;
    references.set(key, row);
    const id = siteRecord(row.dataset_id, row.reference);
    if (
        !id ||
        (!doiPattern.test(row.reference) &&
            row.reference !== "report:eur16095") ||
        (!(row.current_link === "1" && allowed.has(row.association)) &&
            !historic.has(row.association))
    )
        continue;
    if (!byId.has(id)) byId.set(id, new Map());
    const work = byId.get(id);
    if (work.has(row.reference)) throw new Error("Duplicate scoped reference");
    work.set(row.reference, {
        ...(row.reference.startsWith("report:")
            ? { report: row.reference }
            : { doi: row.reference }),
        title: publicText(row.title)
            .replace(/<scp>([^<]*)<\/scp>/gi, (_, text) => text.toUpperCase())
            .replace(/<sup>(\d+)<\/sup>/gi, (_, digits) =>
                digits.replace(/\d/g, (digit) => "⁰¹²³⁴⁵⁶⁷⁸⁹"[digit]),
            ),
        association: row.association,
        ...(["source_notice", "article_only"].includes(row.scope)
            ? {}
            : { scope: publicText(row.scope) }),
    });
}

// The descriptor for the plot-level edition was added after the historical
// review. Copy only the two approved citations, with no transfer of scores.
const plots = index.potato_manitoba_v3.descriptor;
const plotWorks = new Map();
for (const { doi } of plots.publications) {
    const paper = byId.get("potato_manitoba").get(doi);
    if (
        paper.reported ||
        !["companion_study", "documents_edition"].includes(paper.association)
    )
        throw Error("Unexpected Manitoba scope");
    if (
        paper.association === "documents_edition" &&
        paper.scope !== "vtw96y8k47.3"
    )
        throw Error("Unexpected edition");
    plotWorks.set(doi, {
        ...paper,
        association:
            paper.association === "documents_edition"
                ? "documents_dataset"
                : paper.association,
    });
}
byId.set(plots.id, plotWorks);
const tree = csv("pairs/tree_results.csv");
const scoreFiles = [
    "study_results",
    "legacy_results",
    "online_results",
    "xml_results",
    "contract_more_results",
    "fulltext_results",
];
const all = scoreFiles
    .flatMap((name) => readCsv("transfer_audit/" + name + ".csv"))
    .concat(tree);
if (all.length !== 3307 || tree.length !== 54)
    throw new Error("Unexpected literature source coverage");
const dispositions = {};
const count = (reason) => {
    dispositions[reason] = (dispositions[reason] ?? 0) + 1;
};
for (const row of all) {
    const id = siteRecord(row.dataset_id);
    const paper = byId.get(id)?.get(row.doi);
    if (!["reported", "reported_only"].includes(row.status)) {
        count("review pending");
    } else if (!reportScopes.has(row.scope)) {
        count("out of supported study scope");
    } else if (
        !allowed.has(
            references.get(row.dataset_id + " " + row.doi)?.association,
        )
    ) {
        count("no confirmed dataset association");
    } else if (!paper) {
        count("no eligible site record");
    } else {
        const reported = score(row);
        reported.scope = row.scope;
        if (
            row.version &&
            !["non_précisée", "study_only"].includes(row.version)
        ) {
            reported.edition = publicText(row.version);
        }
        (paper.reported ??= []).push(reported);
        count("projected");
    }
}
for (const entry of entries) {
    for (const work of entry.literature) {
        const reference = byId.get(entry.id)?.get(work.doi);
        if (
            work.scope !== "article_only" ||
            index[entry.id]?.descriptor.versions.content !== entry.content ||
            reference?.reported?.length !== work.reported.length
        ) {
            throw new Error(
                "The projected results do not account for the reviewed companion",
            );
        }
    }
}

const proposals = {};
for (const row of csv("decisions.csv")) {
    if (row.field !== "publication") continue;
    const action = row.private_decision;
    const tally = (proposals[action] ??= { reviewed: 0, projected: 0 });
    tally.reviewed++;
    if (byId.get(siteRecord(row.dataset_id, row.subject))?.has(row.subject))
        tally.projected++;
}
console.log("Result dispositions:", dispositions);
console.log("Link proposal decisions:", proposals);

const records = Object.fromEntries(
    [...byId]
        .sort(([a], [b]) => a.localeCompare(b, "en"))
        .map(([id, papers]) => [
            id,
            {
                ...(index[id]
                    ? { content: index[id].descriptor.versions.content }
                    : { study: id, origin: studies.get(id) }),
                papers: [...papers.values()],
            },
        ]),
);
writeFileSync(
    "catalog/display/literature.json",
    "{\n" +
        Object.entries(records)
            .map(
                ([id, record]) =>
                    "  " + JSON.stringify(id) + ": " + JSON.stringify(record),
            )
            .join(",\n") +
        "\n}\n",
);
console.log(
    "Public literature records:",
    byId.size,
    "papers:",
    [...byId.values()].reduce((total, papers) => total + papers.size, 0),
    "reported results:",
    Object.values(records)
        .flatMap(({ papers }) => papers)
        .reduce((total, paper) => total + (paper.reported?.length ?? 0), 0),
);
