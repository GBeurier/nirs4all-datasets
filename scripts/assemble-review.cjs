// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
// Historical reproduction of the December 2026 review at 6b66bdc3 only.
// It patched the 0.6.1 indexes in place and cannot produce later editions.
const fs = require("node:fs"),
    path = require("node:path"),
    crypto = require("node:crypto"),
    assert = require("node:assert/strict");
if (fs.existsSync(path.join(__dirname, "../catalog/reviewed-editions.json"))) {
    throw new Error(
        "Historical assembly only. Use python -m nirs4all_datasets.cli catalog --root . for the current catalog.",
    );
}
const { execFileSync } = require("node:child_process"),
    yaml = require("yaml");
const prior = (p) =>
    execFileSync(
        "git",
        ["show", "304f17f99d54f5bcb3e4f0beebca83108b29d244:" + p],
        { encoding: "utf8", maxBuffer: 40e6 },
    );
const base = process.argv[2];
assert(base, "Pass the private review output directory");
const slug = "zenodo_ftir_plastics",
    potato = "potato_manitoba_v3";
const index = JSON.parse(prior("catalog/index.json"));
const digest = (b) => crypto.createHash("sha256").update(b).digest("hex");
const read = (p) => fs.readFileSync(p, "utf8");
const ordered = (k, v) =>
    v && typeof v === "object" && !Array.isArray(v)
        ? Object.fromEntries(
              Object.keys(v)
                  .sort()
                  .map((key) => [key, v[key]]),
          )
        : v;
const encode = (o) => JSON.stringify(o, ordered, 2) + "\n";
const write = (p, v) => fs.writeFileSync(p, encode(v));
let [head, ...sections] = prior("catalog/datasets.yaml").split(/^\- id: /m);
const bank = new Map(sections.map((s) => [s.split("\n")[0], s]));
const summary = yaml.parse(head).summary;
const roles = (d) => d.variables.filter((v) => v.role === "target");
const task = (d) =>
    [
        ...new Set(
            roles(d).map((v) =>
                v.type === "numeric" ? "regression" : "classification",
            ),
        ),
    ]
        .sort()
        .join("+") || null;
const readYaml = (p) => yaml.parse(read(p), { uniqueKeys: true });
const domains = readYaml("catalog/application_domains.yaml").datasets;
const changed = new Set(
    execFileSync(
        "git",
        ["diff", "--name-only", "304f17f9", "--", "catalog/datasets"],
        { encoding: "utf8" },
    )
        .trim()
        .split("\n")
        .map((p) => path.basename(p, ".yaml")),
);
for (const id of changed) {
    if (!index.datasets[id]) continue;
    const d = readYaml("catalog/datasets/" + id + ".yaml"),
        e = index.datasets[id].descriptor;
    assert.equal(d.id, id);
    const oldTargets = roles(e).length;
    const vars = new Map(d.variables.map((v) => [v.name, v]));
    for (const v of e.variables) {
        const src = vars.get(v.name);
        assert(src, id + " " + v.name);
        for (const k of ["role", "type", "unit", "semantic_role"])
            if (k in src) v[k] = src[k];
    }
    for (const k of ["description", "citation"]) if (d[k]) e[k] = d[k];
    for (const [i, o] of d.origin_sources.entries())
        for (const k of ["license", "notes"])
            if (o[k]) e.origin_sources[i][k] = o[k];
    if (d.governance.attribution)
        e.governance.attribution = d.governance.attribution;
    const targets = roles(e).map((v) => v.name);
    const entries = bank.get(id);
    const labels = yaml
        .stringify({ targets }, { indentSeq: false, lineWidth: 0 })
        .trimEnd()
        .replaceAll("\n", "\n  ");
    const updated = entries
        .replace(
            /  n_targets: [^\n]*\n  targets:[\s\S]*?\n  task: [^\n]*/,
            "  n_targets: " +
                targets.length +
                "\n  " +
                labels +
                "\n  task: " +
                (task(e) || "null"),
        )
        .replace(
            /  n_metadata: (\d+)/,
            (_, n) => "  n_metadata: " + (+n + oldTargets - targets.length),
        );
    bank.set(id, updated);
}
for (const id of [slug, potato]) {
    const p = "catalog/datasets/" + id + ".yaml";
    if (!fs.existsSync(p)) continue;
    const d = readYaml(p),
        dir = "datasets/" + id;
    const film = id === slug;
    const names = [...d.sources.map((s) => s.source_id), "M", "Y"];
    const files = names.map((n) => {
        const file = n + ".csv",
            data = fs.readFileSync(path.join(base, id, file));
        return {
            path: "raw/" + file,
            role: "raw",
            size: data.length,
            sha256: digest(data),
        };
    });
    const processing_hash = digest(JSON.stringify([d, files], ordered));
    const manifest = {
        schema_version: "2.0",
        dataset_id: id,
        processing_hash,
        converter_name: "nirs4all-datasets-native",
        converter_version: "0.7.0",
        converter_config: { recipe_id: id },
        files,
        canonical_hashes: {},
        conversion_status: d.provenance.conversion_status,
        conversion_warnings: d.provenance.warnings,
        row_counts: Object.fromEntries(
            d.sources.map((s) => [s.source_id, s.n_observations]),
        ),
    };
    fs.mkdirSync(dir, { recursive: true });
    write(dir + "/manifest.json", manifest);
    const targets = roles(d).map((v) => v.name);
    const retrieval = d.retrieval;
    index.datasets[id] = {
        descriptor: d,
        tier: d.tier,
        retrieval,
        files: [],
        dataverse: {
            dataset_version: null,
            doi: null,
            instance: "https://entrepot.recherche.data.gouv.fr",
        },
        origins: d.origin_sources.map(({ kind, mode, locator, access }) => ({
            kind,
            mode,
            locator,
            access,
        })),
    };
    const identity = {
        method: film ? "observation" : "column",
        source_columns: film ? [] : ["sample_id"],
        sample_id_available: !film,
        status: film ? "unavailable" : "available",
    };
    const obs =
        read(path.join(base, id, "Y.csv"))
            .trimEnd()
            .split("\n").length - 1;
    const card = {
        variable_join_key: "observation_id",
        identity: {
            id,
            name: d.name,
            tier: d.tier,
            description: d.description,
            domain: d.domain,
            keywords: d.keywords,
        },
        versions: d.versions,
        protocol_version: "native-1",
        schema_version: "2.0",
        governance: d.governance,
        provenance: d.provenance,
        integrity: { processing_hash },
        sources: d.sources.map((s) => ({
            ...s,
            spectral: {},
            assets: [],
            warnings: [],
        })),
        alignment: {
            n_observation_groups: obs,
            n_observations_total: d.sources.reduce(
                (a, s) => a + s.n_observations,
                0,
            ),
            n_samples: film ? null : 60,
            sample_id_available: !film,
            identity,
        },
        curation: { identity },
        assets: [],
        variables: d.variables,
        warnings: [],
        splits: d.splits || [],
    };

    card.warnings = d.provenance.warnings;
    write(dir + "/card.json", card);
    // Croissant describes the local standard CSV projection of the selected
    // profile. The provider URL identifies the archive, never a CSV download.
    const vocabulary = JSON.parse(
        prior("datasets/padua_butter_nir/croissant.json"),
    );
    const record = (key, table, columns) => ({
        "@id": key,
        "@type": "cr:RecordSet",
        name: key,
        key: { "@id": key + "/observation_id" },
        field: columns.map((v) => ({
            "@id": key + "/" + v.name,
            "@type": "cr:Field",
            name: v.name,
            dataType: v.type === "numeric" ? "sc:Float" : "sc:Text",
            description: v.role + (v.unit ? " (" + v.unit + ")" : ""),
            source: {
                extract: { column: v.name },
                fileObject: { "@id": "file/" + table + ".csv" },
            },
        })),
    });
    const join = { name: "observation_id", role: "Observation identity" };
    const vars = roles(d);
    const metadata = d.variables.filter((v) => v.role === "metadata");
    if (!film) metadata.unshift({ name: "sample_id", role: "Plot identity" });
    write(dir + "/croissant.json", {
        "@context": vocabulary["@context"],
        "@type": "sc:Dataset",
        conformsTo: vocabulary.conformsTo,
        version: d.versions.content,
        name: d.name,
        description:
            d.description +
            " Standard CSV profile generated locally by n4ds. The source archive has a separate checksum.",
        url: d.retrieval.routes[0].landing_url,
        citeAs: d.citation,
        license: d.retrieval.routes[0].terms_url,
        keywords: d.keywords,
        distribution: files.map((f) => ({
            "@type": "cr:FileObject",
            "@id": "file/" + path.basename(f.path),
            name: path.basename(f.path),
            encodingFormat: "text/csv",
            sha256: f.sha256,
        })),
        recordSet: [
            record("variables", "Y", [join, ...vars]),
            record("metadata", "M", [join, ...metadata]),
        ],
    });
    const entry = {
        id,
        name: d.name,
        domain: d.domain,
        tier: d.tier,
        license: d.governance.license,
        content_version: d.versions.content,
        schema_protocol: d.versions.schema_protocol,
        spectro_family: film ? "MIR" : "NIR",
        modalities: [...new Set(d.sources.map((s) => s.modality))],
        n_sources: d.sources.length,
        source_ids: d.sources.map((s) => s.source_id),
        n_features_total: d.sources.reduce((a, s) => a + s.n_variables, 0),
        alignment_level: d.alignment_level,
        n_targets: targets.length,
        targets,
        task: task(d),
        signal_types: [...new Set(d.sources.map((s) => s.signal_type))],
        profile_scores: {},
        n_metadata: d.variables.length - targets.length,
        has_split: false,
        splits: [],
        n_samples: film ? null : 60,
        doi: null,
        retrieval_status: retrieval.status,
        retrieval_public_retrievable: true,
        retrieval_public_redistributable: retrieval.public_redistributable,
        retrieval_canonical_hosted: false,
        retrieval_route_count: 1,
        origin_kinds: d.origin_sources.map((o) => o.kind),
        origin_access: ["open"],
        n_publications: d.publications?.length || 0,
        card_protocol: "native-1",
        content_hash: null,
        processing_hash,
        has_card: true,
        has_manifest: true,
        is_stale: false,
        publishable: true,
        analysis_scope: "Reviewed source summaries",
        application_domain: domains[id].primary,
    };
    bank.set(
        id,
        yaml.stringify([entry], { lineWidth: 0, indentSeq: false }).slice(6),
    );
}
const body = [...bank.keys()]
    .sort()
    .map((id) => "- id: " + bank.get(id))
    .join("");
const rows = yaml.parse(body);
const sum = (f) => rows.reduce((n, x) => n + (Number(f(x)) || 0), 0);
const groups = (f) =>
    Object.fromEntries(
        Object.entries(Object.groupBy(rows, f))
            .map(([key, v]) => [key, v.length])
            .sort((a, b) => b[1] - a[1]),
    );
Object.assign(summary, {
    n_datasets: rows.length,
    n_with_card: sum((r) => r.has_card),
    n_multi_source: sum((r) => r.n_sources > 1),
    n_publishable: sum((r) => r.publishable),
    n_with_targets: sum((r) => r.n_targets > 0),
    n_metadata_only: sum((r) => !r.n_targets),
    by_tier: groups((r) => r.tier),
    by_spectro_family: groups((r) => r.spectro_family),
    by_domain: groups((r) => r.domain),
    by_application_domain: groups((r) => r.application_domain),
    license_mix: groups((r) => r.license),
    total_sources: sum((r) => r.n_sources),
    total_targets: sum((r) => r.n_targets),
    total_publications: sum((r) => r.n_publications),
});
for (const k of Object.keys(summary))
    if (k.includes("retrieval")) summary[k] = groups((r) => r.retrieval_status);
summary.origin_kinds = Object.fromEntries(
    Object.entries(
        Object.groupBy(
            rows.flatMap((r) => r.origin_kinds || []),
            (k) => k,
        ),
    )
        .map(([k, a]) => [k, a.length])
        .sort((a, b) => b[1] - a[1]),
);
for (const [k, f] of [
    ["samples", "n_samples"],
    ["features", "n_features_total"],
]) {
    const values = rows
        .map((r) => r[f])
        .filter((n) => n != null)
        .sort((a, b) => a - b);
    summary[k] = {
        min: values[0],
        median:
            (values[Math.floor((values.length - 1) / 2)] +
                values[Math.floor(values.length / 2)]) /
            2,
        max: values.at(-1),
        total: sum((r) => r[f]),
    };
}
summary.n_unknown_sample_identity = sum((r) => r.n_samples == null);
for (const row of rows)
    assert.deepEqual(
        row.targets,
        roles(index.datasets[row.id].descriptor).map((t) => t.name),
        row.id,
    );
index.n_datasets = rows.length;
write("catalog/index.json", index);
fs.writeFileSync(
    "catalog/datasets.yaml",
    yaml.stringify(
        { schema_version: "2.0", n_datasets: rows.length, summary },
        { lineWidth: 0, defaultStringType: "PLAIN", singleQuote: true },
    ) +
        "datasets:\n" +
        body,
);
console.log(
    "Catalog",
    rows.length,
    "entries",
    summary.total_targets,
    "targets",
);
