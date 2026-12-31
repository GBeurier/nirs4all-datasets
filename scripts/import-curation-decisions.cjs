#!/usr/bin/env node
"use strict";

// Run from the repository root with yaml 2 and csv-parse 6 installed in NODE_PATH.
// Usage: node scripts/import-curation-decisions.cjs [--write] <private-checkout> <revision>
// The default is a dry run. The report goes to stdout and contains catalog IDs and counts only.
const { execFileSync } = require("node:child_process");
const {
    existsSync,
    readdirSync,
    readFileSync,
    writeFileSync,
} = require("node:fs");
const { join } = require("node:path");
const { createHash } = require("node:crypto");
const { isDeepStrictEqual } = require("node:util");
const { parse } = require("csv-parse/sync");
const { parseDocument, isMap, isScalar, isSeq } = require("yaml");

const args = process.argv.slice(2);
const write = args[0] === "--write";
if (write) args.shift();
if (args.length !== 2 || !/^[0-9a-f]{40}$/.test(args[1])) {
    throw new Error(
        "Expected [--write] <private-checkout> <full revision SHA>",
    );
}
const [source, revision] = args;
const directory = "catalog/datasets";
const naturePath = "catalog/display/variable-nature.json";

function table(name) {
    const buffer = execFileSync(
        "git",
        ["-C", source, "show", `${revision}:integration/curation/${name}.csv`],
        { maxBuffer: 8 * 1024 * 1024, stdio: ["ignore", "pipe", "ignore"] },
    );
    return parse(buffer, {
        bom: true,
        delimiter: ";",
        columns: true,
        skip_empty_lines: true,
    });
}

function index(rows, columns) {
    const result = new Map();
    for (const row of rows) {
        const key = columns.map((column) => row[column]).join("\0");
        if (result.has(key))
            throw new Error("Duplicate key in curation register");
        result.set(key, row);
    }
    return result;
}

const semantics = new Map([
    ["identifier", "identifier"],
    ["descriptor", "provenance"],
    ["spatial_context", "experimental_context"],
    ["condition", "experimental_context"],
    ["class", "experimental_context"],
    ["computed", "derived"],
]);
const supportedTypes = new Set([
    "numeric",
    "categorical",
    "identifier",
    "text",
    "datetime",
]);
const axisUnits = new Set(["cm-1", "nm", "none", "text", "index"]);
const scientificKinds = new Set([
    "adjusted",
    "aggregate",
    "class",
    "computed",
    "condition",
    "descriptor",
    "identifier",
    "measurement",
    "nominal",
    "numeric_trait",
    "ordinal",
    "quantitative_reference",
    "spatial_context",
    "standard",
]);

function decisionsForVariable(item, row) {
    const role = item.get("role");
    if (!["target", "metadata"].includes(role)) return {};
    if (!["Y", "metadata", "withheld"].includes(row.role))
        throw new Error("Unknown reviewed role");
    if (row.role === "withheld")
        return { role: "metadata", semantic_role: "provenance" };
    // The register's Y default is historical. It is not evidence to promote catalog metadata.
    if (role === "metadata" && row.role === "Y") return {};
    const fields = {};
    if (row.role === "metadata") {
        fields.role = "metadata";
        if (semantics.has(row.kind))
            fields.semantic_role = semantics.get(row.kind);
    }
    if (supportedTypes.has(row.type) && row.type !== row.catalog_type)
        fields.type = row.type;
    const flags = new Set(row.flags.split("|"));
    const unit = row.unit.replace("par disque", "per disc");
    const currentUnit = item.get("unit") || "";
    // A reference unit is not an acquisition unit. A stale baseline or an unresolved unit
    // needs an explicit conversion decision before changing a label on existing values.
    if (
        unit &&
        row.unit !== row.catalog_unit &&
        currentUnit === row.catalog_unit &&
        !flags.has("unit_unresolved")
    ) {
        fields.unit = unit;
    }
    return fields;
}

function applyEdits(item, fields, edits, counts) {
    const additions = [];
    for (const [key, value] of Object.entries(fields)) {
        const entry = item.items.find((pair) => pair.key.value === key);
        if (entry && entry.value.value === value) continue;
        const scalar =
            /^[A-Za-z][A-Za-z0-9_-]*$/.test(value) &&
            !["null", "true", "false"].includes(value)
                ? value
                : JSON.stringify(value);
        if (entry) {
            if (!isScalar(entry.value) || !entry.value.range)
                throw new Error("Expected a scalar descriptor field");
            const [start, end] = entry.value.range;
            edits.push([start, end, scalar]);
        } else {
            additions.push(`  ${key}: ${scalar}\n`);
        }
        counts[key] = (counts[key] || 0) + 1;
    }
    if (additions.length)
        edits.push([item.range[1], item.range[1], additions.join("")]);
}

const inventory = index(table("catalog"), ["dataset_id"]);
const reviewed = index(table("variables"), ["dataset_id", "variable"]);
const axes = index(table("axes"), ["dataset_id", "source_id"]);
const localToReviewed = new Map();
for (const row of inventory.values()) {
    if (!row.upstream_id || row.primary) continue;
    if (localToReviewed.has(row.upstream_id))
        throw new Error("Multiple reviewed editions map to one catalog ID");
    localToReviewed.set(row.upstream_id, row);
}

const changes = [];
const counts = {
    matchedDescriptors: 0,
    skippedEditionOrTier: 0,
    matchedVariables: 0,
    matchedAxes: 0,
};
const writes = [];
const publicNature = {};
const existingNature = existsSync(naturePath)
    ? JSON.parse(readFileSync(naturePath, "utf8")).datasets
    : {};
for (const file of readdirSync(directory).sort()) {
    if (!file.endsWith(".yaml")) continue;
    const id = file.slice(0, -5);
    const dataset = localToReviewed.get(id);
    if (!dataset) continue;
    const filename = join(directory, file);
    const original = readFileSync(filename, "utf8");
    const descriptor = parseDocument(original);
    if (descriptor.errors.length || descriptor.get("id") !== id)
        throw new Error(`Invalid descriptor: ${id}`);
    const tier = descriptor.get("tier");
    if (
        tier === "anonymized" ||
        tier !== dataset.tier ||
        descriptor.getIn(["versions", "content"]) !== dataset.version
    ) {
        counts.skippedEditionOrTier++;
        if (tier === "public" && Object.hasOwn(existingNature, id)) {
            publicNature[id] = existingNature[id];
        }
        continue;
    }
    counts.matchedDescriptors++;
    const edits = [];
    const datasetCounts = {};
    const expected = descriptor.toJS();
    const nature = [];
    let variableIndex = 0;
    let sourceIndex = 0;
    for (const section of ["variables", "sources"]) {
        const sequence = descriptor.get(section, true);
        if (sequence == null) continue;
        if (!isSeq(sequence))
            throw new Error(`Expected descriptor sequence: ${id} ${section}`);
        for (const item of sequence.items) {
            if (!isMap(item))
                throw new Error(`Expected descriptor map: ${id} ${section}`);
            if (section === "variables") {
                const variable = expected.variables[variableIndex++];
                const row = reviewed.get(
                    `${dataset.dataset_id}\0${item.get("name")}`,
                );
                if (!row) continue;
                counts.matchedVariables++;
                const fields = decisionsForVariable(item, row);
                applyEdits(item, fields, edits, datasetCounts);
                Object.assign(variable, fields);
                if (
                    tier === "public" &&
                    row.role !== "withheld" &&
                    scientificKinds.has(row.kind)
                ) {
                    nature.push({ name: variable.name, kind: row.kind });
                }
            } else {
                const spectralSource = expected.sources[sourceIndex++];
                const row = axes.get(
                    `${dataset.dataset_id}\0${item.get("source_id")}`,
                );
                if (!row) continue;
                counts.matchedAxes++;
                if (
                    axisUnits.has(row.axis) &&
                    row.axis !== row.prior &&
                    item.get("axis_unit") === row.prior
                ) {
                    applyEdits(
                        item,
                        { axis_unit: row.axis },
                        edits,
                        datasetCounts,
                    );
                    spectralSource.axis_unit = row.axis;
                }
            }
        }
    }
    if (nature.length) publicNature[id] = nature;
    if (!edits.length) continue;
    if (datasetCounts.role) {
        const description = descriptor.get("description", true);
        const countLabel =
            /\b\d+ declared target\(s\)(?=\. Auto-generated from dataset_card\.json)/;
        const match = countLabel.exec(description.source || "");
        if (match) {
            const count = expected.variables.filter(
                (variable) => variable.role === "target",
            ).length;
            const [start, end] = description.range;
            const replacement = `${count} declared target(s)`;
            const originalScalar = original.slice(start, end);
            const rawCount =
                /\b\d+(?=\s+declared\s+target\(s\)\.\s+Auto-generated\s+from\s+dataset_card\.json)/;
            if (!rawCount.test(originalScalar))
                throw new Error(`Unrecognized target count label: ${id}`);
            edits.push([
                start,
                end,
                originalScalar.replace(rawCount, String(count)),
            ]);
            expected.description = expected.description.replace(
                countLabel,
                replacement,
            );
            datasetCounts.description = 1;
        }
    }
    let revised = original;
    for (const [start, end, replacement] of edits.sort((a, b) => b[0] - a[0])) {
        revised = revised.slice(0, start) + replacement + revised.slice(end);
    }
    const edited = parseDocument(revised);
    if (edited.errors.length || !isDeepStrictEqual(edited.toJS(), expected)) {
        throw new Error(`Unexpected result editing descriptor: ${id}`);
    }
    const digest = createHash("sha256").update(revised).digest("hex");
    changes.push({
        id,
        tier,
        changes: datasetCounts,
        descriptorSha256: digest,
    });
    writes.push([filename, revised]);
}

if (write) {
    for (const [filename, revised] of writes) writeFileSync(filename, revised);
    writeFileSync(
        naturePath,
        JSON.stringify(
            { schema_version: "1.0", datasets: publicNature },
            null,
            2,
        ) + "\n",
    );
}
console.log(JSON.stringify({ revision, ...counts, changes }, null, 2));
