// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Static Pages assembly from the public projection and reviewed editorial assets.

use std::{error::Error, fmt::Write, fs, path::Path};

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::projection;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const SITE: &str = "https://datasets.nirs4all.org";
const GUIDE: &str = include_str!("../pages/guide.html");
const LANDING: &str = include_str!("../pages/landing.json");
const LANDING_EDITION: &str = include_str!("../pages/landing-edition.json");
const RECORD_LINK: &str = "function followStudyLink() {\n    if (location.hash === \"#study\") {\n        location.replace(document.querySelector(\"[data-record]\").dataset.record + \"/Sources\");\n    }\n}\nwindow.addEventListener(\"hashchange\", followStudyLink);\nfollowStudyLink();\n";

pub fn build(root: &Path, destination: &Path) -> Result<()> {
    fs::create_dir(destination)?;
    let data = destination.join("data");
    projection::project(root, &data)?;
    let rows: Vec<Value> = serde_json::from_slice(&fs::read(data.join("catalog.json"))?)?;
    let audit: Value = serde_json::from_slice(&fs::read(data.join("audit.json"))?)?;
    if audit["public"] != true {
        return Err("expected the public catalog projection".into());
    }
    write_landing(root, &data, &rows)?;
    let datasets = destination.join("dataset");
    let studies = destination.join("study");
    fs::create_dir(&datasets)?;
    fs::create_dir(&studies)?;
    let mut dataset_pages = Vec::new();
    let mut study_pages = Vec::new();
    for row in &rows {
        // The projection has already validated identifiers as path components.
        let slug = row["id"].as_str().ok_or("missing dataset identifier")?;
        let name = row["name"].as_str().ok_or("missing dataset name")?;
        if let Some(sid) = row["sid"].as_str() {
            let tab = if row["accessMode"] == "archive" {
                "Access"
            } else {
                "Sources"
            };
            let target = format!("../#/record/{slug}/{tab}");
            let page = format!("{sid}.html");
            redirect(&studies.join(&page), &target, name)?;
            study_pages.push(format!("study/{page}"));
        }
        if !row["tier"].is_null() {
            let record: Value =
                serde_json::from_slice(&fs::read(data.join(format!("{slug}.json")))?)?;
            let page = format!("{slug}.html");
            fs::write(datasets.join(&page), dataset_page(slug, name, &record))?;
            dataset_pages.push(format!("dataset/{page}"));
        }
    }

    fs::write(destination.join("record-link.js"), RECORD_LINK)?;
    redirect(&destination.join("catalog.html"), "./#/catalog", "Catalog")?;
    redirect(&destination.join("studies.html"), "./#/catalog", "Studies")?;
    fs::write(destination.join("guide.html"), GUIDE)?;
    copy_brand(root, destination)?;
    write_seo(destination, dataset_pages, study_pages)?;
    Ok(())
}

fn write_landing(root: &Path, data: &Path, rows: &[Value]) -> Result<()> {
    let edition: Value = serde_json::from_str(LANDING_EDITION)?;
    let mut files = vec![
        "catalog/datasets.yaml".to_owned(),
        "catalog/index.json".to_owned(),
        "catalog/studies.json".to_owned(),
    ];
    for row in rows.iter().filter(|row| !row["tier"].is_null()) {
        let slug = row["id"].as_str().ok_or("missing dataset identifier")?;
        for file in [
            format!("datasets/{slug}/card.json"),
            format!("catalog/datasets/{slug}.yaml"),
        ] {
            if root.join(&file).is_file() {
                files.push(file);
            }
        }
    }
    files.sort_unstable();
    let mut hash = Sha256::new();
    for file in files {
        hash.update(file.as_bytes());
        hash.update([0]);
        hash.update(Sha256::digest(fs::read(root.join(file))?));
    }
    let digest = format!("{:x}", hash.finalize());
    if edition["schema"] != "nirs4all.datasets.pages-landing-edition.v1"
        || edition["sha256"] != digest
    {
        return Err(
            format!("refresh the reviewed landing charts for catalog edition {digest}").into(),
        );
    }
    fs::write(data.join("landing.json"), LANDING)?;
    Ok(())
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

fn redirect(path: &Path, target: &str, title: &str) -> Result<()> {
    let url = escape(target);
    let title = escape(title);
    fs::write(path, format!(
        "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><title>{title}</title><meta name=\"referrer\" content=\"no-referrer\"><meta http-equiv=\"refresh\" content=\"0;url={url}\"><a href=\"{url}\">{title}</a></html>"
    ))?;
    Ok(())
}

fn dataset_page(slug: &str, name: &str, record: &Value) -> String {
    let record_url = format!("../#/record/{slug}");
    let description = [
        record["card"]["identity"]["description"].as_str(),
        record["descriptor"]["description"].as_str(),
    ]
    .into_iter()
    .flatten()
    .find(|value| !value.is_empty());
    let fallback = format!("Source documentation and access conditions for {name}.");
    let description = description
        .filter(|text| !text.starts_with("Auto-generated"))
        .unwrap_or(&fallback);
    let name = escape(name);
    let meta = escape(&description.chars().take(300).collect::<String>());
    let description = escape(description);
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="referrer" content="no-referrer">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self'; base-uri 'none'; form-action 'none'">
<meta name="description" content="{meta}">
<link rel="canonical" href="{SITE}/dataset/{slug}.html">
<link rel="icon" href="../icon.svg">
<link rel="stylesheet" href="../style.css">
<title>{name} · Datasets · nirs4all</title>
<script defer src="../record-link.js"></script>
</head>
<body>
<main data-record="{record_url}">
<p><a href="../#/catalog">Browse the catalog</a></p>
<h1>{name}</h1>
<p>{description}</p>
<ul>
<li><a href="{record_url}/Overview">Dataset overview</a></li>
<li id="study"><a href="{record_url}/Sources">Sources and notes</a></li>
<li><a href="{record_url}/Access">Access and licensing</a></li>
</ul>
</main>
</body>
</html>
"#
    )
}

fn copy_brand(root: &Path, destination: &Path) -> Result<()> {
    let brand = root.join("assets/brand");
    if brand.is_dir() {
        let target = destination.join("brand");
        fs::create_dir(&target)?;
        for name in ["favicon.ico", "icon.svg", "icon-180.png", "og.png"] {
            let source = brand.join(name);
            if source.is_file() {
                fs::copy(source, target.join(name))?;
            }
        }
    }
    Ok(())
}

fn write_seo(destination: &Path, datasets: Vec<String>, mut studies: Vec<String>) -> Result<()> {
    studies.sort_unstable();
    let mut sitemap = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for path in ["", "catalog.html", "guide.html"]
        .into_iter()
        .chain(datasets.iter().map(String::as_str))
        .chain(["studies.html"])
        .chain(studies.iter().map(String::as_str))
    {
        writeln!(sitemap, "  <url>\n    <loc>{SITE}/{path}</loc>\n  </url>")?;
    }
    sitemap.push_str("</urlset>\n");
    fs::write(destination.join("sitemap.xml"), sitemap)?;
    fs::write(
        destination.join("robots.txt"),
        format!("User-agent: *\nAllow: /\n\nSitemap: {SITE}/sitemap.xml\n"),
    )?;
    fs::write(destination.join("CNAME"), "datasets.nirs4all.org\n")?;
    fs::write(destination.join(".nojekyll"), [])?;
    Ok(())
}
