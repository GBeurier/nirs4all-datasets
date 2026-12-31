// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
// Stage the reviewed Cargo dependency notices alongside a wasm-pack build.
"use strict";
const { execFileSync } = require("node:child_process");
const { createHash } = require("node:crypto");
const fs = require("node:fs");
const path = require("node:path");

const root = path.resolve(__dirname, "..");
const expected = "207bd11edeb5070c47d46d754b8f6285c2a9f23e50f4fab1370f0b906580361d";
const receipt = "nirs4all-datasets-wasm.licenses.json";
const digest = data => createHash("sha256").update(data).digest("hex");
const isFile = file => fs.statSync(file, { throwIfNoEntry: false })?.isFile();

function ownerDirectory(item, source) {
    if (item.name.startsWith("nirs4all-datasets-")) return root;
    if (item.source) return source;
    for (let depth = 0; depth <= 4; depth++, source = path.dirname(source)) {
        if (fs.existsSync(path.join(source, ".git"))) return source;
    }
    throw Error("Cannot locate the declared source owner's notices for " + item.name);
}

function notices(item) {
    const source = path.dirname(item.manifest_path);
    const texts = new Map();
    function include(base, name, key = name) {
        const file = path.join(base, name);
        if (isFile(file)) texts.set(key, fs.readFileSync(file));
    }
    for (const name of fs.readdirSync(source)) {
        if (/^(LICENSE|COPYING|NOTICE|UNLICENSE)/i.test(name)) include(source, name);
    }
    if (!texts.size && fs.existsSync(path.join(source, "LICENSES"))) {
        for (const file of fs.readdirSync(path.join(source, "LICENSES"))) include(source, "LICENSES/" + file);
    }
    if (item.name.startsWith("nirs4all-")) {
        const owner = ownerDirectory(item, source);
        for (const name of ["LICENSE", "LICENSING.md", "THIRD_PARTY_NOTICES.md", "COPY_PROVENANCE.md"]) {
            include(owner, name, "owner/" + name);
        }
        const licenses = path.join(owner, "LICENSES");
        if (fs.existsSync(licenses)) {
            for (const file of fs.readdirSync(licenses, { recursive: true })) {
                include(licenses, file, "owner/LICENSES/" + file.split(path.sep).join("/"));
            }
        }
    }
    if (item.license_file) {
        const file = path.resolve(source, item.license_file);
        texts.set("declared/" + path.basename(file), fs.readFileSync(file));
    }
    if (item.name === "r-efi") {
        const grants = fs.readFileSync(path.join(source, "AUTHORS"));
        if (!grants.includes("AUTHORS-MIT:")) throw Error("Missing r-efi MIT grant");
        texts.set("AUTHORS", grants);
    }
    // These crates leave the repository-level license out of their archive.
    // The pinned upstream revisions are listed in bindings/wasm/notices/README.md.
    const extra = {
        "alloc-stdlib": ["LICENSE"],
        "fitsio-pure": ["LICENSE"],
        flatbuffers: ["LICENSE"],
        "hdf5-core": ["LICENSE-APACHE", "LICENSE-MIT"],
        "netcdf-core": ["LICENSE-APACHE", "LICENSE-MIT"],
    };
    for (const name of extra[item.name] || []) {
        const file = path.join(root, "bindings/wasm/notices", (item.name === "netcdf-core" ? "hdf5-core" : item.name) + "-" + name);
        texts.set("upstream/" + name, fs.readFileSync(file));
    }
    if (!texts.size) throw Error("Missing license text for " + item.name);
    return texts;
}

if (process.argv.length !== 3) throw Error("Expected a wasm-pack package directory");
const dest = path.resolve(process.argv[2]);
const manifest = path.join(dest, "package.json");
const pkg = JSON.parse(fs.readFileSync(manifest, "utf8"));
const { packages } = JSON.parse(execFileSync("cargo", [
    "metadata", "--locked", "--offline", "--manifest-path", "bindings/wasm/Cargo.toml", "--format-version=1"
], { cwd: root, encoding: "utf8", maxBuffer: 16 * 1024 * 1024 }));
const version = packages.find(p => p.name === "nirs4all-datasets-core").version;
if (pkg.version !== version) throw Error("Generated package version differs from the Rust workspace");
const lines = packages.map(p => p.name + "@" + p.version + "|" + (p.license || "NO-LICENSE")).sort();
const closure = digest(lines.join("\n") + "\n");
if (closure !== expected) throw Error("Review all locked WASM licenses before accepting " + closure);

const payload = new Map();
const compare = (a, b) => a < b ? -1 : a > b ? 1 : 0;
const components = packages.sort((a, b) => compare(a.name, b.name) || compare(a.version, b.version)).map(item => {
    const { name, version, license } = item;
    const files = {};
    const texts = notices(item);
    for (const key of [...texts.keys()].sort()) {
        const file = "LICENSES/THIRD-PARTY/" + name + "-" + version + "/" + key;
        payload.set(file, texts.get(key));
        files[file] = digest(texts.get(key));
    }
    return { name, version, license, files };
});
payload.set("THIRD_PARTY_NOTICES.md", fs.readFileSync(path.join(root, "THIRD_PARTY_NOTICES.md")));
payload.set("LICENSE-CeCILL-2.1", fs.readFileSync(path.join(root, "LICENSES/CeCILL-2.1.txt")));
for (const [file, bytes] of payload) {
    const output = path.join(dest, file);
    fs.mkdirSync(path.dirname(output), { recursive: true });
    fs.writeFileSync(output, bytes);
}
const scope = "Locked Cargo metadata closure, including build dependencies; not a publication or runtime-reachability claim";
const write = (file, value) => fs.writeFileSync(file, JSON.stringify(value, null, 2) + "\n");
write(path.join(dest, receipt), {
    schema: "nirs4all-datasets.wasm-license-closure.v1",
    version, scope, closure_sha256: closure, components,
});
pkg.files = [...new Set([...(pkg.files || []), "LICENSE", "LICENSE-CeCILL-2.1", "THIRD_PARTY_NOTICES.md", "LICENSES", receipt])];
write(manifest, pkg);
console.log("Verified " + components.length + " components and staged " + payload.size + " license files");
