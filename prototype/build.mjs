import { build } from "esbuild";
import { copyFileSync, mkdirSync } from "node:fs";
import { resolve } from "node:path";

mkdirSync("out", { recursive: true });
await build({
    format: "esm",
    entryPoints: ["app.jsx"],
    bundle: true,
    outfile: "out/app.js",
    alias: { react: resolve("node_modules/react"), "nirs4all-ui": resolve("../../nirs4all-ui/dist") },
    minify: true,
    jsx: "automatic",
    target: "es2022",
    define: { "process.env.NODE_ENV": '"production"' },
});
for (const f of ["index.html", "style.css"]) copyFileSync(f, "out/" + f);
for (const f of ["icon.svg", "horizontal.svg"])
    copyFileSync("../../nirs4all-ui/assets/brands/nirs4all-datasets/" + f, "out/" + f);
copyFileSync("../../nirs4all-ui/assets/viz.css", "out/viz.css");
for (const f of ["ibm-plex-sans", "inter"])
    copyFileSync(
        "node_modules/@fontsource-variable/" + f + "/files/" + f + "-latin-wght-normal.woff2",
        "out/" + f + ".woff2",
    );
copyFileSync(
    "node_modules/@fontsource-variable/ibm-plex-sans/files/ibm-plex-sans-latin-wght-italic.woff2",
    "out/plex-italic.woff2",
);
