import { build } from "esbuild";
import { copyFileSync, cpSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

process.chdir(dirname(fileURLToPath(import.meta.url)));

const args = process.argv.slice(2);
const pages = args.length === 1 && args[0] === "--pages";
if (args.length && !pages) throw new Error("Usage: node build.mjs [--pages]");
const out = pages ? "pages-dist" : "out";
if (pages) {
    const audit = JSON.parse(readFileSync(join(out, "data", "audit.json"), "utf8"));
    if (audit.public !== true || !existsSync(join(out, ".nojekyll"))) {
        throw new Error("Generate the public Pages projection with the native catalog generator first");
    }
} else {
    mkdirSync(out, { recursive: true });
}

await build({
    format: "esm",
    entryPoints: ["app.jsx"],
    bundle: true,
    outfile: join(out, "app.js"),
    minify: true,
    jsx: "automatic",
    target: "es2022",
    define: { "process.env.NODE_ENV": '"production"' },
});

const require = createRequire(import.meta.url);
const brand = (name) => require.resolve("nirs4all-ui/assets/brands/nirs4all-datasets/" + name);
for (const name of ["icon.svg", "horizontal.svg"]) copyFileSync(brand(name), join(out, name));
copyFileSync(require.resolve("nirs4all-ui/assets/viz.css"), join(out, "viz.css"));
copyFileSync("style.css", join(out, "style.css"));

const fonts = [
    ["ibm-plex-sans", "normal", "ibm-plex-sans.woff2"],
    ["ibm-plex-sans", "italic", "plex-italic.woff2"],
    ["inter", "normal", "inter.woff2"],
];
for (const [family, style, output] of fonts) {
    const file = family + "-latin-wght-" + style + ".woff2";
    copyFileSync(join("node_modules", "@fontsource-variable", family, "files", file), join(out, output));
}

if (pages) {
    const licenses = join(out, "licenses");
    const packages = [
        ["react", "react"],
        ["react-dom", "react-dom"],
        ["scheduler", "scheduler"],
        ["lucide-react", "lucide-react"],
        ["@fontsource-variable/ibm-plex-sans", "ibm-plex-sans"],
        ["@fontsource-variable/inter", "inter"],
        ["nirs4all-ui", "nirs4all-ui"],
    ];
    for (const [name, folder] of packages) {
        const destination = join(licenses, folder);
        mkdirSync(destination, { recursive: true });
        copyFileSync(join("node_modules", name, "LICENSE"), join(destination, "LICENSE"));
    }
    const uiSource = join("node_modules", "nirs4all-ui");
    const uiDestination = join(licenses, "nirs4all-ui");
    for (const name of ["LICENSING.md", "LICENSES", "THIRD_PARTY_NOTICES.md"]) {
        cpSync(join(uiSource, name), join(uiDestination, name), { recursive: true });
    }
    for (const name of ["LICENSE", "LICENSING.md", "THIRD_PARTY_NOTICES.md", "LICENSES"]) {
        cpSync(join("..", name), join(licenses, name), { recursive: true });
    }
}

const index = readFileSync("index.html", "utf8");
const policy = pages
    ? '<link rel="canonical" href="https://datasets.nirs4all.org/" />'
    : '<meta name="robots" content="noindex,nofollow" />';
writeFileSync(join(out, "index.html"), index.replace("<!-- BUILD_METADATA -->", policy));
