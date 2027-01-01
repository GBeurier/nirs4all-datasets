"""Render the three page types: index (overview), catalog (filterable), dataset detail (identity card).

Pure formatting of the tier-aware view models (:mod:`model`) via :mod:`components` + :mod:`charts`.
Tier gating is enforced here at render time: no anonymized page prints an original name/description,
no non-public page exposes a byte download or a card/croissant link, and no PNG asset is referenced
for an anonymized dataset.
"""
from __future__ import annotations

import json
import math
from typing import Any

from nirs4all_datasets.qualify import metrics as QMETRICS
from nirs4all_datasets.spectroscopy import optical_bands
from nirs4all_datasets.spectroscopy import wavelength_range_nm as _wavelength_range_nm

from . import charts
from . import components as C
from .escape import esc, inline_json, locator_link, num
from .explanations import COMPUTED_METRIC_HELP, GUIDE_SECTIONS, METRIC_HELP, PROFILE_HELP
from .model import TIER_LABELS, Catalog, DatasetView
from .previews import preview_view
from .theme import SITE_URL, page


# =============================================================================
# INDEX (overview)
# =============================================================================
def _index_kpis(summary: dict[str, Any], datasets: list[DatasetView]) -> list[tuple[str, str]]:
    n = summary.get("n_datasets") or len(datasets)
    samples = (summary.get("samples") or {}).get("total")
    source_collections = len(summary.get("by_domain") or {})
    n_public = (summary.get("by_tier") or {}).get("public", 0)
    retrieval = summary.get("by_retrieval_status") or {}
    n_retrievable = (retrieval.get("raw_reproducible") or 0) + (retrieval.get("canonical_verified") or 0)
    return [
        (num(n), "datasets"),
        (num(samples) if samples else "—", "total samples"),
        (num(summary.get("total_sources") or 0), "spectral sources"),
        (num(source_collections), "source collections"),
        (num(n_retrievable), "reproducible routes"),
        (num(n_public), "open redistribution"),
    ]


def _dataviz(summary: dict[str, Any], datasets: list[DatasetView]) -> str:
    """The whole-bank dataviz grid, built entirely from the index ``summary`` (+ axis ranges from views)."""
    # ``by_domain`` counts the descriptor ``domain`` field, which holds the identifier prefix naming the
    # source collection/publisher (bootstrap), not a scientific application domain.
    by_source = summary.get("by_domain") or {}
    by_application_domain = summary.get("by_application_domain") or {}
    by_family = summary.get("by_spectro_family") or {}
    by_tier = summary.get("by_tier") or {}
    by_retrieval = summary.get("by_retrieval_status") or {}
    license_mix = summary.get("license_mix") or {}
    origin_kinds = summary.get("origin_kinds") or {}
    samples = summary.get("samples") or {}
    features = summary.get("features") or {}

    # Whole-bank panels: wide charts get the full row (≈1040px), the rest sit two-up (≈500px). Each
    # chart's viewBox width matches that, so the type renders at a consistent ~12px everywhere.
    HALF, WIDE = 500, 1040
    cards: list[str] = []

    if by_family:
        total = sum(by_family.values())
        unknown = by_family.get("other", 0)
        classified = total - unknown
        family_counts = [(C.family_label(family), count) for family, count in by_family.items()]
        unknown_views = [view for view in datasets if view.entry.get("spectro_family") == "other"]
        details = (
            f'<p><strong>{classified} of {total} datasets have an identified spectroscopy technique; '
            f'{unknown} unknown ({unknown / total * 100:.1f}%).</strong> '
            'An uncalibrated wavelength axis does not make a known technique unknown.</p>'
            '<p>' + esc("; ".join(f"{family}: {count}" for family, count in family_counts)) + ' datasets.</p>'
            '<details><summary>View spectroscopy family data</summary><table class="data"><caption>Datasets by spectroscopy family</caption>'
            '<thead><tr><th scope="col">Family</th><th scope="col">Datasets</th></tr></thead><tbody>'
            + "".join(f'<tr><th scope="row">{esc(family)}</th><td>{count}</td></tr>' for family, count in family_counts)
            + '</tbody></table></details>'
        )
        if unknown_views:
            details += '<details><summary>Datasets with an unknown technique</summary><ul>' + "".join(
                f'<li><a href="dataset/{esc(view.id)}.html">{esc(view.name)}</a></li>' for view in unknown_views
            ) + '</ul></details>'
        cards.append(C.viz_card(
            "Spectroscopy family", "One category per dataset: VSWIR groups with NIR and TIR with MIR; mixed combines source families. Wavelength-axis calibration is reported separately below.",
            charts.donut_chart(family_counts, title="Datasets by spectroscopy family", width=HALF) + details,
        ))

    if datasets:
        coverage = _wavelength_coverage(datasets)
        total = sum(coverage.values())
        rows = "".join(
            f'<tr><th scope="row">{esc(label)}</th><td>{count}</td><td>{count / total * 100:.1f}%</td></tr>'
            for label, count in coverage.items()
        )
        summary_text = "; ".join(f"{label}: {count}" for label, count in coverage.items())
        details = (
            f'<p>{esc(summary_text)} datasets.</p>'
            '<details><summary>View wavelength coverage data</summary>'
            '<table class="data"><caption>Datasets by wavelength coverage</caption>'
            '<thead><tr><th scope="col">Coverage</th><th scope="col">Datasets</th><th scope="col">Share</th></tr></thead>'
            f'<tbody>{rows}</tbody></table></details>'
        )
        unavailable = [view for view in datasets if _coverage_category(view) == "Axis not established"]
        if unavailable:
            details += '<details><summary>Datasets with unestablished optical axes</summary><ul>' + "".join(
                f'<li><a href="dataset/{esc(view.id)}.html">{esc(view.name)}</a> — technique: {esc(C.family_label(view.entry.get("spectro_family") or "other"))}</li>'
                for view in unavailable
            ) + '</ul></details>'
        cards.append(C.viz_card(
            "Wavelength coverage",
            "NIR covers 780–2,500 nm and MIR covers >2,500–25,000 nm. Mixed covers both. "
            "A marginal overlap at 2,500 nm is ignored up to one grid interval (10 nm maximum, also used for unknown spacing). "
            "Wavenumbers are converted to nm. Raman shifts have separate categories and are never converted to optical wavelengths. "
            "Axis not established means that an absolute optical range cannot be established; it does not mean the technique is unknown. "
            "Declared descriptor axes are used when a measured card is pending.",
            charts.donut_chart(list(coverage.items()), title="Datasets by wavelength coverage", width=HALF) + details,
        ))
    scatter_points = _dataset_scatter_points(datasets)
    if len(scatter_points) >= 2:
        cards.append(C.viz_card(
            "Samples × features", "Each point compares sample count with total spectral channels. An axis uses a logarithmic scale when its values span at least tenfold.",
            charts.samples_features_scatter(scatter_points, title="Samples versus features", width=WIDE),
            wide=True,
        ))
    radar_profiles = _bank_profile_radar(datasets)
    if radar_profiles:
        labels = QMETRICS.profile_score_labels()
        headings = "".join(f'<th scope="col">{esc(label)}</th>' for label in labels.values())
        rows = "".join(
            f'<tr><th scope="row">{esc(profile["label"])}</th>'
            + "".join(f'<td>{profile["scores"][key]:.2f}</td>' if key in profile["scores"] else '<td>unavailable</td>' for key in labels)
            + '</tr>' for profile in radar_profiles
        )
        details = (
            '<p>Missing axes are left blank; partial profiles have no filled polygon. Values are rounded to two decimals.</p>'
            '<details><summary>View profile values</summary><div class="table-scroll"><table class="data">'
            f'<caption>Dataset property profile scores</caption><thead><tr><th scope="col">Dataset</th>{headings}</tr></thead>'
            f'<tbody>{rows}</tbody></table></div></details>'
        )
        cards.append(C.viz_card(
            "Property profiles", "Profiles with the highest mean available scores (0 center, 1 outer ring)",
            charts.radar_profiles(radar_profiles, title="Dataset property profiles", width=HALF) + details,
        ))
    if by_source:
        cards.append(C.viz_card(
            "Datasets by source",
            "Compare dataset counts for up to 14 of the most represented source collections: the repository, library or publisher "
            "named by each dataset identifier's prefix (for example ecosis, ecostress, dryad or mendeley). "
            "A few single-dataset identifiers begin with a material name instead. Origin kinds describe the retrieval route separately.",
            charts.bar_chart(list(by_source.items()), title="Datasets by source", top_n=14, width=WIDE),
            wide=True,
        ))
    if by_application_domain:
        domain_rows = "".join(f'<tr><th scope="row">{esc(domain)}</th><td>{count}</td></tr>' for domain, count in by_application_domain.items())
        cards.append(C.viz_card(
            "Datasets by domain",
            "Scientific application domain, one primary domain per dataset. Provisional: domains are curated from the reviewed "
            "dataset names (and declared targets where noted), not declared by the origins; secondary domains are not counted.",
            charts.bar_chart(list(by_application_domain.items()), title="Datasets by domain", width=WIDE)
            + '<details><summary>View domain data</summary><table class="data"><caption>Datasets by primary application domain</caption>'
            '<thead><tr><th scope="col">Domain</th><th scope="col">Datasets</th></tr></thead>'
            f'<tbody>{domain_rows}</tbody></table></details>',
            wide=True,
        ))
    if by_tier:
        cards.append(C.viz_card(
            "Redistribution tier", "Rights classification, independent of whether original-source downloads are open",
            charts.donut_chart([(TIER_LABELS[t], n) for t, n in by_tier.items()], title="Datasets by redistribution tier", width=HALF),
        ))
    if by_retrieval:
        cards.append(C.viz_card(
            "Retrieval status", "Open, manual and authorized routes to original files",
            charts.donut_chart(list(by_retrieval.items()), title="Datasets by retrieval status", width=HALF),
        ))

    # targets-per-dataset distribution (datasets range from 0 to many tens of targets)
    target_vals: list[int] = [int(v.entry["n_targets"]) for v in datasets if isinstance(v.entry.get("n_targets"), int)]
    if len(target_vals) >= 2 and max(target_vals, default=0) > 1:
        cards.append(C.viz_card(
            "Targets per dataset", "Count datasets by their number of declared prediction targets; 0 means no declared target.",
            charts.histogram([float(t) for t in target_vals], title="Distribution of target counts", n_bins=12, x_label="targets per dataset", width=HALF, int_x=True),
        ))

    sample_vals = [v.entry.get("n_samples") for v in datasets if isinstance(v.entry.get("n_samples"), int)]
    if len([v for v in sample_vals if v]) >= 2:
        cards.append(C.viz_card(
            "Sample-size distribution", f"Count datasets by sample size using logarithmic bins; median {num(samples.get('median'))} samples.",
            charts.histogram([float(v) for v in sample_vals if v], title="Distribution of dataset sample counts", log=True, x_label="samples per dataset", width=HALF, int_x=True),
        ))
    feature_vals = [v.entry.get("n_features_total") for v in datasets if isinstance(v.entry.get("n_features_total"), int)]
    if len([v for v in feature_vals if v]) >= 2:
        cards.append(C.viz_card(
            "Wavelength-count distribution", f"Count datasets by total spectral channels using logarithmic bins; median {num(features.get('median'))} channels.",
            charts.histogram([float(v) for v in feature_vals if v], title="Distribution of wavelength counts", log=True, x_label="wavelengths per dataset", width=HALF, int_x=True),
        ))

    if license_mix:
        cards.append(C.viz_card(
            "License mix", "SPDX license per dataset across the bank",
            charts.bar_chart(list(license_mix.items()), title="License mix", top_n=10, width=HALF),
        ))
    if origin_kinds:
        cards.append(C.viz_card(
            "Origin kinds", "Where the bytes originate (zenodo / dataverse / url / …)",
            charts.donut_chart(list(origin_kinds.items()), title="Origin kinds", width=HALF),
        ))
    if not cards:
        cards.append(C.viz_card("Bank statistics unavailable", "Dataset counts, sizes and spectral profiles will appear here when catalog summaries are available.", '<p class="dl-note">No aggregate statistics are recorded.</p>', wide=True))
    return f'<div class="viz-grid">{"".join(cards)}</div>'


def _coverage_sources(view: DatasetView) -> list[dict[str, Any]]:
    """Fresh measured card axes, or the public descriptor's declared axes when no card exists."""
    return (view.card or {}).get("sources") or view.declared_sources or []


def _coverage_category(view: DatasetView) -> str:
    """One coverage category per dataset; keep Raman and incomplete optical axes explicit."""
    sources = _coverage_sources(view)
    raman = [source for source in sources if str(source.get("modality") or "").lower() == "raman"]
    optical = [source for source in sources if source not in raman]
    if raman:
        return "Raman + optical" if optical else "Raman"
    bands: set[str] = set()
    unknown = not optical
    for source in optical:
        unknown |= _wavelength_range_nm(source) is None
        bands.update(optical_bands(source))
    if bands == {"NIR", "MIR"}:
        return "Mixed"
    if unknown:
        return "Axis not established"
    return next(iter(bands)) if bands else "Other"


def _wavelength_coverage(datasets: list[DatasetView]) -> dict[str, int]:
    """Count known optical coverage independently from declared spectroscopy technique."""
    counts = {"NIR": 0, "MIR": 0, "Mixed": 0, "Other": 0, "Raman": 0, "Raman + optical": 0, "Axis not established": 0}
    for view in datasets:
        counts[_coverage_category(view)] += 1
    return counts


def _dataset_profile_scores(view: DatasetView) -> dict[str, float]:
    """Dataset-level profile scores from the fresh card (or entry), normalized 0..1."""
    raw = None
    if view.card:
        raw = (view.card.get("alignment") or {}).get("profile_scores")
    if raw is None:
        raw = view.entry.get("profile_scores")
    if not isinstance(raw, dict):
        return {}
    return {str(k): float(v) for k, v in raw.items() if _isnum(v)}


def _profile_risk(scores: dict[str, float]) -> float | None:
    vals = [float(v) for v in scores.values() if _isnum(v)]
    return sum(vals) / len(vals) if vals else None


def _dataset_scatter_points(datasets: list[DatasetView]) -> list[dict[str, Any]]:
    points: list[dict[str, Any]] = []
    for v in datasets:
        scores = _dataset_profile_scores(v)
        risk = _profile_risk(scores)
        points.append({
            "id": v.id,
            "label": v.name,
            "samples": v.entry.get("n_samples"),
            "features": v.entry.get("n_features_total"),
            "targets": v.entry.get("n_targets") or 0,
            "family": C.family_label(v.entry.get("spectro_family") or "unknown"),
            "tier": v.tier,
            "risk": risk,
            "href": f"dataset/{v.id}.html",
        })
    return points


def _bank_profile_radar(datasets: list[DatasetView]) -> list[dict[str, Any]]:
    rows: list[tuple[float, DatasetView, dict[str, float]]] = []
    for v in datasets:
        scores = _dataset_profile_scores(v)
        risk = _profile_risk(scores)
        if risk is not None and sum(key in scores for key in QMETRICS.profile_score_labels()) >= 3:
            rows.append((risk, v, scores))
    rows.sort(key=lambda x: -x[0])
    return [{"label": v.name, "scores": scores} for _risk, v, scores in rows[:6]]


def render_index(catalog: Catalog) -> str:
    summary = catalog.summary
    datasets = catalog.datasets
    sample_id = next((v.id for v in datasets if v.tier == "public" and v.has_open_retrieval), "corn_oil")
    get_title = 'One <em>call</em>, fully reproducible'
    body = f"""
{C.nav("", "index", studies=(catalog.root / "catalog/studies.json").is_file())}
{C.HERO_MARKUP}
<section class="section">
  <div class="container" style="text-align:center">
    {C.section_head("Provenance & citation", "Built to be <em>cited</em>", "Each dataset carries its DataCite provenance, origin sources, and publication DOIs. Cite the dataset DOI and its origin publications; respect each dataset's own license.")}
    <a class="btn btn-primary" href="catalog.html">Open the full catalog &rarr;</a>
    {'<a class="btn" href="studies.html">Explore studies and provider access &rarr;</a>' if (catalog.root / "catalog/studies.json").is_file() else ""}
  </div>
</section>
<section class="section section-paper">
  <div class="container">
    {C.section_head("The bank at a glance", "Every dataset, <em>measured</em>")}
    {C.kpi_strip(_index_kpis(summary, datasets))}
  </div>
</section>
<section class="section section-aurora">
  <div class="container">
    {C.section_head("Whole-bank dataviz", "What's <em>inside</em> the bank", "Compare dataset sizes, spectral coverage, sources, application domains and available property profiles. Missing statistics are omitted; redistribution tier does not determine source availability.")}
    {_dataviz(summary, datasets)}
  </div>
</section>
<section class="section section-alt">
  <div class="container">
    {C.section_head("Use it in one line", get_title, "Datasets download on demand by their pinned DOI, are checksum-verified, and cached locally.")}
    <div style="max-width:760px;margin:0 auto">
      {C.load_snippet(sample_id, "public")}
      <p class="dl-note" style="margin-top:16px">Open origin routes can also exist for datasets with restricted redistribution. Use each card's loading example and source links. <a href="guide.html#access">Understand access and rights</a>.</p>
    </div>
  </div>
</section>
{C.footer("")}
"""
    description = "A citable, reproducible catalog of raw NIRS reference datasets with provenance, DOI links, and byte-free identity cards."
    schema = {
        "@context": "https://schema.org",
        "@type": "DataCatalog",
        "name": "nirs4all-datasets",
        "url": f"{SITE_URL}/",
        "description": description,
        "dataset": [
            {"@type": "Dataset", "name": v.name, "identifier": v.id, "url": f"{SITE_URL}/dataset/{v.id}.html"}
            for v in datasets
        ],
    }
    return page(
        title="nirs4all-datasets - a citable, reproducible bank of raw NIRS reference datasets",
        rel="",
        body=body,
        scripts=C.HERO_SCRIPT,
        active="index",
        description=description,
        schema=schema,
    )


# =============================================================================
# CATALOG (filterable / sortable / searchable)
# =============================================================================
def _filter_options(datasets: list[DatasetView], key: str) -> list[str]:
    return sorted({str(v.entry.get(key)) for v in datasets if v.entry.get(key)})


def _icon_legend() -> str:
    """The task-type + signal-type icon key shown above the catalog grid."""
    from .icons import ICON_LABELS, ICONS

    items = "".join(
        f'<span class="leg-item"><span class="leg-ic {"task" if k in ("regression", "classification") else "signal"}">{ICONS[k]}</span>{esc(lbl)}</span>'
        for k, lbl in ICON_LABELS.items()
    )
    return f'<div class="icon-legend"><span class="leg-title">Task</span>{items}</div>'


def render_catalog(catalog: Catalog, *, local: list[dict[str, Any]] | None = None) -> str:
    from nirs4all_datasets.studies import catalog_entries

    inventory = catalog.root / "catalog/studies.json"
    records = json.loads(inventory.read_text(encoding="utf-8"))["studies"] if inventory.is_file() else []
    entries = catalog_entries([v.entry for v in catalog.datasets], records)
    extra = [e for e in entries if e.get("source_only")] + [dict(c, local_cohort=True) for c in local or []]
    datasets = catalog.datasets + [
        DatasetView(e, e["tier"], None, False, False, False, False, False, "") for e in extra
    ]
    modalities = sorted({m for v in datasets for m in v.entry.get("modalities", ["spectroscopy"])})
    cards = "".join(C.dataset_card(v) for v in datasets)
    previews = inline_json({v.id: preview_view(v) for v in catalog.datasets})
    families = sorted({str(v.entry.get("spectro_family")) for v in datasets if v.entry.get("spectro_family")})
    domains = sorted({str(v.entry.get("domain")) for v in datasets if v.entry.get("domain")})
    tiers = sorted({v.tier for v in datasets})

    def opts(values: list[str]) -> str:
        return "".join(f'<option value="{esc(x)}">{esc(x)}</option>' for x in values)

    family_options = "".join(f'<option value="{esc(value)}">{esc(C.family_label(value))}</option>' for value in families)

    body = f"""
{C.nav("", "catalog", studies=(catalog.root / "catalog/studies.json").is_file())}
<section class="section-tight section-paper" style="padding-top:84px">
  <div class="container">
    {C.section_head("Browse", "The <em>catalog</em>", "Filter, sort, and search every dataset in the bank. Open a card for the full identity sheet.")}
    {'<a class="btn" href="studies.html">Explore studies and provider access &rarr;</a>' if (catalog.root / "catalog/studies.json").is_file() else ""}
  </div>
</section>
<section class="section" style="padding-top:32px">
  <div class="container">
    <div class="controls">
      <input id="q" type="search" placeholder="Search name, id, source collection, target…" aria-label="Search datasets">
      <select id="f-access" aria-label="Filter by source access"><option value="">any source access</option><option value="open">open original source</option><option value="conditional">manual, token or undocumented</option></select>
      <select id="f-tier" aria-label="Filter by redistribution tier"><option value="">all redistribution tiers</option>{''.join(f'<option value="{esc(t)}">{esc(TIER_LABELS[t].lower())}</option>' for t in tiers)}</select>
      <select id="f-modality" aria-label="Filter by modality"><option value="">all modalities</option>{opts(modalities)}</select>
      <select id="f-family" aria-label="Filter by family"><option value="">all families</option>{family_options}</select>
      <select id="f-domain" aria-label="Filter by source collection"><option value="">all source collections</option>{opts(domains)}</select>
      <select id="f-target" aria-label="Filter by target"><option value="">target or not</option><option value="yes">has target</option><option value="no">metadata-only</option></select>
      <select id="f-multi" aria-label="Filter by sources"><option value="">any sources</option><option value="yes">multi-source</option><option value="no">single-source</option></select>
      <select id="f-sort" aria-label="Sort"><option value="name">A → Z</option><option value="samples">most samples</option><option value="features">most wavelengths</option></select>
      <button class="btn-reset" id="reset">reset</button>
      <span class="count" id="count"></span>
    </div>
    <p class="panel-intro">Source access tells you whether original data can be retrieved. Redistribution tier records rights: a restricted tier does not necessarily require a token. Assembly may still need a converter. <a href="guide.html#access">Access explained</a>.</p>
    {_icon_legend()}
    <div class="cards" id="cards">{cards}</div>
    <div class="empty hidden" id="empty"><h3>No matching datasets</h3><p>Reset the filters or change the search terms to broaden the catalog results.</p></div>
  </div>
</section>
{C.footer("")}
"""
    return page(
        title="Catalog - nirs4all-datasets",
        rel="",
        body=body,
        scripts=(
            f'<script type="application/json" id="ds-preview-data">{previews}</script>'
            '<link rel="stylesheet" href="vendor/nirs4all-ui/browser.css">'
            '<script src="vendor/nirs4all-ui/nirs4all-ui-browser.iife.js"></script>'
            + _PREVIEW_JS + _CATALOG_JS
        ),
        active="catalog",
        path="catalog.html",
        description="Search and filter the nirs4all catalog of public, private, and anonymized NIRS reference datasets.",
        schema={
            "@context": "https://schema.org",
            "@type": "CollectionPage",
            "name": "nirs4all-datasets catalog",
            "url": f"{SITE_URL}/catalog.html",
            "isPartOf": {"@type": "DataCatalog", "name": "nirs4all-datasets", "url": f"{SITE_URL}/"},
        },
    )


# Enhance only complete shared-component mounts; all failure paths retain static content.
_PREVIEW_JS = """
<script>
(function(){
  var ui=window.Nirs4allUIBrowser;
  if(!ui||typeof ui.mountDatasetPreview!=='function')return;
  var views;
  try{views=JSON.parse(document.getElementById('ds-preview-data').textContent);}
  catch(error){return;}
  if(!views||typeof views!=='object'||Array.isArray(views))return;
  document.querySelectorAll('.ds-preview-host').forEach(function(host){
    var fallback=host.parentElement.querySelector('.ds-preview-fallback');
    var id=host.getAttribute('data-preview-id');
    if(!fallback||!Object.prototype.hasOwnProperty.call(views,id))return;
    var view=views[id];
    if(!view||typeof view!=='object'||!Array.isArray(view.stats)||!Array.isArray(view.badges))return;
    try{
      ui.mountDatasetPreview(host,{view:view,className:'ds-preview'});
      if(host.querySelector('.n4ui-b-card')){
        host.hidden=false;
        fallback.hidden=true;
      }else{host.replaceChildren();}
    }catch(error){host.replaceChildren();}
  });
})();
</script>
"""


# Small vanilla-JS filter/sort over the rendered cards (UI only, not a chart lib).
_CATALOG_JS = """
<script>
(function(){
  var cards=[].slice.call(document.querySelectorAll('.ds-card'));
  var q=document.getElementById('q'),count=document.getElementById('count'),empty=document.getElementById('empty'),grid=document.getElementById('cards');
  var f={modality:document.getElementById('f-modality'),access:document.getElementById('f-access'),tier:document.getElementById('f-tier'),family:document.getElementById('f-family'),domain:document.getElementById('f-domain'),target:document.getElementById('f-target'),multi:document.getElementById('f-multi')};
  var sort=document.getElementById('f-sort');
  function apply(){
    var t=(q.value||'').trim().toLowerCase();var n=0;
    cards.forEach(function(c){
      var ok=true;
      if(t&&c.getAttribute('data-name').indexOf(t)<0)ok=false;
      if(f.tier.value&&c.getAttribute('data-tier')!==f.tier.value)ok=false;
      if(f.access.value&&c.getAttribute('data-access')!==f.access.value)ok=false;
      if(f.modality.value&&!c.dataset.modality.split(' ').includes(f.modality.value))ok=false;
      if(f.family.value&&c.getAttribute('data-family')!==f.family.value)ok=false;
      if(f.domain.value&&c.getAttribute('data-domain')!==f.domain.value)ok=false;
      if(f.target.value&&c.getAttribute('data-target')!==f.target.value)ok=false;
      if(f.multi.value&&c.getAttribute('data-multi')!==f.multi.value)ok=false;
      c.classList.toggle('hidden',!ok);if(ok)n++;
    });
    count.textContent=n+' / '+cards.length+' datasets';
    empty.classList.toggle('hidden',n>0);
  }
  function resort(){
    var key=sort.value;
    var vis=cards.slice();
    vis.sort(function(a,b){
      if(key==='name')return a.querySelector('h3').textContent.localeCompare(b.querySelector('h3').textContent);
      return (+b.getAttribute('data-'+key))-(+a.getAttribute('data-'+key));
    });
    vis.forEach(function(c){grid.appendChild(c);});
  }
  q.addEventListener('input',apply);
  Object.keys(f).forEach(function(k){f[k].addEventListener('change',apply);});
  sort.addEventListener('change',function(){resort();apply();});
  document.getElementById('reset').addEventListener('click',function(){q.value='';Object.keys(f).forEach(function(k){f[k].value='';});sort.value='name';resort();apply();});
  resort();apply();
})();
</script>
"""


# =============================================================================
# DATASET DETAIL (tier-respecting identity card)
# =============================================================================
def _kv(rows: list[tuple[str, Any]]) -> str:
    from .escape import kv_rows, table
    return table("", kv_rows(rows), css_class="kv").replace("<caption></caption>", "")


def _isnum(v: Any) -> bool:
    return isinstance(v, (int, float)) and not isinstance(v, bool) and math.isfinite(v)


def _finite_float(v: Any) -> float | None:
    return float(v) if _isnum(v) else None


def _f(v: Any, *, nd: int = 4, suffix: str = "") -> str | None:
    """Format a metric value for a stat table, or None to omit the row. Bools -> yes/no."""
    if isinstance(v, bool):
        return "yes" if v else "no"
    if _isnum(v):
        return f"{num(v, nd=nd)}{suffix}"
    if isinstance(v, str) and v.strip():
        return esc(v)
    return None


def _pct(v: Any, nd: int = 0) -> str | None:
    return f"{v * 100:.{nd}f}%" if _isnum(v) else None


def _stat_table(title: str, pairs: list[tuple[str, str | None]]) -> str:
    """A titled metric panel that explains its purpose even when all values are missing."""
    rows = "".join(f'<tr><th>{C.explained_label(label)}</th><td>{value}</td></tr>' for label, value in pairs if value is not None)
    body = f'<table class="stat-table">{rows}</table>' if rows else '<p class="dl-note">No values are available for this source in the identity card.</p>'
    return f'<div class="stat-card"><h4>{esc(title)}</h4>{C.panel_intro(title)}{body}</div>'


def _chart_reading(title: str, explanation: str, svg: str, *, values: str = "") -> str:
    """Keep chart purpose, limitations and any exact data next to the visual."""
    return f'<figure class="chart-reading"><figcaption><h4>{esc(title)}</h4><p>{esc(explanation)}</p></figcaption>{svg}{values}</figure>'


def _zoom(svg: str, *, cls: str = "", max_w: int | None = None) -> str:
    """Wrap a chart so a click opens it large in the lightbox; cap its width so it never upscales
    (a small viewBox stretched to a full-width panel is what made the scree/scrolls render giant)."""
    style = f' style="max-width:{max_w}px"' if max_w else ""
    return f'<div class="chart {cls}"{style} tabindex="0" role="button" aria-label="enlarge chart">{svg}</div>'


def _pca_score_panel(source: dict[str, Any]) -> str:
    """Explain only the scope and variance supported by saved PCA coordinates."""
    projection = (source.get("spectral") or {}).get("score_plot")
    if not isinstance(projection, dict):
        return ""
    points = [p for p in projection.get("points") or [] if isinstance(p, dict) and _isnum(p.get("x")) and _isnum(p.get("y"))]
    if len(points) < 3:
        return ""
    source_name = str(source.get("name") or source.get("source_id") or "this source")
    total = _finite_float(source.get("n_observations"))
    scope = f"Source {source_name}: {num(len(points))} plotted observations."
    if total is not None and total >= len(points):
        scope = f"Source {source_name}: {num(len(points))} of {num(total)} source observations are plotted."
    native = projection.get("producer") == "nirs4all-preflight" and projection.get("metric_id") == "structure.pca_scores"
    if native:
        scope = f"Source {source_name} · {num(len(points))} of {num(projection['n_aggregated_samples'])} aggregated development samples, centered by Preflight."
    ev = projection.get("explained_variance_ratio") or []
    valid_ev = len(ev) >= 2 and all(_isnum(v) and 0 <= v <= 1 for v in ev[:2]) and sum(ev[:2]) <= 1 + 1e-9
    variance = "Explained variance is unavailable for this projection, so its coverage of spectral variation cannot be assessed."
    if valid_ev:
        covered = min(1.0, sum(ev[:2]))
        variance = (
            f"PC1 captures {ev[0] * 100:.1f}% and PC2 {ev[1] * 100:.1f}% of the reported spectral variance: "
            f"{covered * 100:.1f}% together; {(1 - covered) * 100:.1f}% remains outside this view."
        )
    svg = _zoom(charts.pca_score_scatter({"points": points, "explained_variance_ratio": ev[:2] if valid_ev else []}, title=f"{source_name} PCA score plot", width=520), cls="pca-score-chart", max_w=520)
    omitted = "Original IDs, component loadings, preprocessing details and the observation selection method"
    if native:
        scope += " Points are evenly spaced in report order."
        omitted = "Original IDs and component loadings"
    rows = [[str(i + 1), num(p["x"], nd=5), num(p["y"], nd=5)] for i, p in enumerate(points)]
    values = (
        '<details class="chart-values"><summary>View plotted PCA coordinates</summary>'
        '<p>Point numbers identify rows in this displayed coordinate list, not original observation or sample IDs. '
        f'Non-integer coordinates use up to five significant digits. {omitted} are not supplied with this plot.</p>'
        + C.data_table("Plotted observation positions (not original sample IDs)", ["Point", "PC1 score", "PC2 score"], rows)
        + '</details>'
    )
    unit = "Each dot represents an aggregated development sample. " if native else "Each dot is one observation; repeated measurements need not be distinct samples. "
    reading = (
        "Principal component analysis (PCA) summarizes spectral differences without using targets. "
        "The horizontal PC1 axis captures the largest variation; vertical PC2 captures the next largest direction of variation. "
        f"{unit}"
        "Scores are projection coordinates, not wavelengths or target values. Nearby dots have similar projections; "
        "separate groups or isolated dots are leads to inspect in the original spectra and acquisition metadata. "
        "Overlapping dots can differ in omitted dimensions. The dots have no class or batch labels, so this view cannot identify groups, "
        "confirm defective observations, explain a chemical cause or measure prediction accuracy."
    )
    return (
        '<figure class="chart-reading"><figcaption><h4>PCA score plot — explore spectral variation</h4>'
        f'<p>{esc(scope)} {esc(variance)}</p><p>{esc(reading)}</p></figcaption>{svg}{values}</figure>'
    )


def _sources_panel(view: DatasetView, rel: str) -> str:
    """Per spectral source: the spectra chart + a real scientific stat sheet (sampling / signal &
    quality / dimensionality) + the PCA scree. The numbers are the qualification metrics."""
    card = view.card or {}
    sources = card.get("sources") or []
    if not sources:
        return f'<section class="panel wide"><h2>Spectral sources</h2><div class="panel-body">{C.panel_intro("Spectral sources")}<p class="dl-note">No spectral source summaries are recorded in this identity card.</p></div></section>'
    if len(sources) > 20 and all(not any((s.get("spectral") or {}).values()) for s in sources):
        rows = [[str(s.get("source_id")), str(s.get("name") or ""), _f(s.get("n_observations")) or "—", _f(s.get("n_variables")) or "—",
                 _f(s.get("axis_min")) or "—", _f(s.get("axis_max")) or "—", s.get("axis_unit") or "—"] for s in sources]
        table = C.data_table("Block inventory", ["ID", "Source", "Rows", "Channels", "Axis start", "Axis end", "Unit"], rows, num_cols={2, 3, 4, 5})
        return f'<section class="panel wide"><h2>Spectral sources</h2><div class="panel-body" style="overflow:auto">{table}</div></section>'
    blocks: list[str] = []
    declarations = {source["source_id"]: source.get("signal_type") for source in view.declared_sources}
    for s in sources:
        spec = s.get("spectral") or {}
        unit = s.get("axis_unit") or ""
        qual = spec.get("quality") or {}
        spacing = spec.get("spacing") or {}
        dim = spec.get("dimensionality") or {}
        pca = spec.get("pca") or {}
        profile = spec.get("profile") or {}
        p_integrity = profile.get("integrity") or {}
        p_amp = profile.get("amplitude") or {}
        p_noise = profile.get("noise") or {}
        p_art = profile.get("artefacts") or {}
        p_shape = profile.get("shape") or {}
        p_out = profile.get("outliers") or {}
        p_ref = profile.get("reference") or {}
        p_rep = profile.get("repeatability") or {}

        head = (
            f'<div class="source-head"><h3>{esc(s.get("name") or s.get("source_id"))}</h3>'
            f'<span class="src-meta">{esc(s.get("source_id"))} · {esc(s.get("modality") or "—")}'
            f'{(" · " + esc(s.get("instrument_name"))) if s.get("instrument_name") else ""}</span></div>'
        )
        declared = declarations.get(s.get("source_id"))
        estimate = s.get("signal_type")
        source_context = f"Read the signal and variation summaries for this source. Axis unit · {unit or 'not recorded'}. "
        if declared and declared != "auto":
            source_context += f"Declared signal · {declared}. "
        if estimate and estimate != declared:
            source_context += f"Automatic estimate · {estimate}. "
        if not estimate and declared in {None, "auto"}:
            source_context += "Signal representation unavailable."
        head += C.panel_intro("Source summary", text=source_context, guide=False)
        curve = spec.get("curve")
        chart = ""
        if view.show_variable_plots and curve and curve.get("axis"):
            chart = _zoom(charts.spectra_quantile(curve, title=f'{s.get("name") or s.get("source_id")} spectra', unit=unit, width=860), cls="chart-spectra", max_w=860)
            chart = _chart_reading("Spectral signal summary", "The mean and median describe the typical signal at each channel; shaded bands show the 25th–75th and 5th–95th percentiles across observations. A wider band means greater variation, which can be biological or instrumental.", chart)
        else:
            chart = _chart_reading("Spectral signal summary", "Compare the typical signal and its spread across observations at each spectral channel.", '<p class="dl-note">A spectral summary plot is unavailable in this view.</p>')
        score_plot = _pca_score_panel(s) if view.show_variable_plots else ""
        if not score_plot:
            score_plot = _chart_reading("PCA score plot — explore spectral variation", "PC1 and PC2 summarize differences between observations without using targets; their coordinates are not wavelengths or target values.", '<p class="dl-note">A usable two-component observation projection is unavailable in this view.</p>')

        rng = f'{num(s.get("axis_min"))}–{num(s.get("axis_max"))} {esc(unit)}' if (_isnum(s.get("axis_min")) and _isnum(s.get("axis_max"))) else None
        sampling = _stat_table("Sampling", [
            ("Wavelengths", _f(s.get("n_variables"))),
            ("Axis range", rng),
            ("Mean spacing", _f(spacing.get("mean"), nd=3, suffix=f" {unit}") if spacing.get("mean") is not None else None),
            ("Grid", "uniform" if spacing.get("is_uniform") else ("irregular" if spacing.get("is_uniform") is False else None)),
            ("Observations", _f(s.get("n_observations"))),
        ])
        signal = _stat_table("Signal & quality", [
            ("Value range", f'{_f(spec.get("value_min"), nd=3)} – {_f(spec.get("value_max"), nd=3)}' if _isnum(spec.get("value_min")) and view.show_value_stats else None),
            ("Mean range", f'{_f(spec.get("mean_min"), nd=3)} – {_f(spec.get("mean_max"), nd=3)}' if _isnum(spec.get("mean_min")) and view.show_value_stats else None),
            ("Mean level", _f(p_amp.get("mean_reflectance"), nd=4)),
            ("Area", _f(p_amp.get("area_under_curve"), nd=4)),
            ("PTP", _f(p_amp.get("peak_to_peak"), nd=4)),
            ("Noise RMS", _f(p_noise.get("noise_rms"), nd=5)),
            ("Roughness S/N proxy", _f(p_noise.get("snr"), nd=2)),
            ("Roughness S/N proxy dB", _f(p_noise.get("snr_db") if p_noise else qual.get("noise_proxy_db"), nd=1, suffix=" dB")),
            ("Dynamic range", _f(qual.get("dynamic_range"), nd=3)),
            ("Smoothness", _f(qual.get("smoothness"), nd=4)),
            ("Saturated", _pct(qual.get("saturation_fraction"), nd=1)),
            ("X-outliers", _f(spec.get("n_outliers"))),
        ])
        integrity = _stat_table("Integrity & artefacts", [
            ("NaN ratio", _pct(p_integrity.get("nan_ratio"), nd=2)),
            ("Inf count", _f(p_integrity.get("inf_count"))),
            ("Zero ratio", _pct(p_integrity.get("zero_ratio"), nd=2)),
            ("Spike count", _f(p_art.get("spike_count"))),
            ("Spike rate", _pct(p_art.get("spike_rate"), nd=2)),
            ("Jump count", _f(p_art.get("jump_count"))),
            ("Jump rate", _pct(p_art.get("jump_rate"), nd=2)),
            ("Clip fraction", _pct(p_art.get("clip_fraction"), nd=2)),
        ])
        shape_ref = _stat_table("Shape & reference", [
            ("Baseline slope", _f(p_shape.get("baseline_slope"), nd=5)),
            ("Curvature RMS", _f(p_shape.get("curvature_rms"), nd=5)),
            ("D1 RMS", _f(p_shape.get("d1_rms"), nd=5)),
            ("RMS to mean", _f(p_ref.get("rms_to_mean_spectrum"), nd=5)),
            ("RMS p95", _f(p_ref.get("rms_to_mean_spectrum_p95"), nd=5)),
            ("SAM to mean", _f(p_ref.get("sam_to_mean_spectrum"), nd=5)),
            ("SAM p95", _f(p_ref.get("sam_to_mean_spectrum_p95"), nd=5)),
            ("Affine offset p95", _f(p_ref.get("affine_offset_p95_abs"), nd=5)),
            ("Affine gain p95 Δ", _f(p_ref.get("affine_gain_p95_abs_delta"), nd=5)),
            ("Affine residual p95", _f(p_ref.get("affine_residual_rms_p95"), nd=5)),
            ("Xcorr lag p95", _f(p_ref.get("xcorr_lag_p95_features"), nd=2)),
        ])
        outlier_table = _stat_table("Outliers & repeatability", [
            ("PCA Q p95/median", _f(p_out.get("pca_q_ratio"), nd=2)),
            ("Hotelling T2 p95/median", _f(p_out.get("hotelling_t2_ratio"), nd=2)),
            ("Mahalanobis H p95/median", _f(p_out.get("mahalanobis_h_ratio"), nd=2)),
            ("Repeat groups", _f(p_rep.get("n_repeat_groups"))),
            ("RMS intra-ID", _f(p_rep.get("rms_intra_id"), nd=5)),
            ("SAM intra-ID", _f(p_rep.get("sam_intra_id"), nd=5)),
            ("CV intra-ID", _f(p_rep.get("cv_intra_id"), nd=5)),
        ])
        dimensionality = _stat_table("Dimensionality (PCA)", [
            ("Effective rank", _f(dim.get("effective_rank"), nd=2)),
            ("PCs → 95% var", _f(dim.get("n_components_95"))),
            ("PCs → 99% var", _f(dim.get("n_components_99"))),
            ("Top-10 cum. var", _pct(dim.get("cumulative_top10"), nd=1)),
        ])
        scree = ""
        evr = pca.get("explained_variance_ratio") or []
        if view.show_variable_plots and evr:
            scree = _zoom(charts.scree([float(x) for x in evr if _isnum(x)], width=420), max_w=420)
            scree_rows = [[f"PC{i + 1}", f"{float(v) * 100:.2f}%"] for i, v in enumerate(evr[:10]) if _isnum(v)]
            values = '<details class="chart-values"><summary>View explained variance values</summary>' + C.data_table("Variance per displayed principal component", ["Component", "Spectral variance"], scree_rows) + '</details>'
            scree = _chart_reading("PCA explained variance — how many dimensions?", "Each bar reports the share of spectral variance explained by a component. Concentration in the first components indicates correlated wavelengths. This is not variance explained in the prediction target. This projection may use a different observation sample from the score plot.", scree, values=values)
        else:
            scree = _chart_reading("PCA explained variance — how many dimensions?", "Compare the percentage of spectral variance captured by successive principal components.", '<p class="dl-note">Per-component explained variance is unavailable in this view.</p>')
        xy_panel = _xy_panel(s, view)
        metric_scores = _metric_scores_panel(profile)
        secondary_charts = f'<div class="source-viz-grid">{score_plot}{scree}</div>' if (score_plot or scree) else ""

        blocks.append(
            f'<div class="source-card">{head}{chart}'
            f'<div class="stat-grid">{sampling}{signal}{integrity}{shape_ref}{outlier_table}{dimensionality}</div>{metric_scores}{secondary_charts}{xy_panel}</div>'
        )
    body = "".join(blocks) if len(blocks) == 1 else _coverage_table(card, sources) + _source_tabs(sources, blocks)
    return f'<section class="panel wide"><h2>Spectral sources</h2><div class="panel-body">{C.panel_intro("Spectral sources")}{body}</div></section>'


def _coverage_table(card: dict[str, Any], sources: list[dict[str, Any]]) -> str:
    """How the sources of one database share its samples (sources may be partially disjoint)."""
    coverage = (card.get("alignment") or {}).get("source_coverage") or {}
    per_source = coverage.get("per_source") or {}
    rows = [[str(s.get("name") or s.get("source_id")), _f(s.get("n_observations")) or "—", _f(per_source.get(s.get("source_id"))) or "—"] for s in sources]
    shared = coverage.get("in_all_sources")
    note = (
        f"{_f(shared)} sample units are measured by every source; {_f(coverage.get('in_one_source_only'))} by a single source. Sources are joined by declared sample identity, never by row position."
        if shared is not None else "Sample identity is not declared, so the overlap between sources is not established; each source is reported separately."
    )
    return f'<div class="source-coverage">{C.data_table("Source coverage", ["Source", "Observations", "Sample units"], rows, num_cols={1, 2})}<p class="dl-note">{esc(note)}</p></div>'


def _source_tabs(sources: list[dict[str, Any]], blocks: list[str]) -> str:
    """One tab per source (CSS-only radio group: works offline and without JavaScript)."""
    tabs, panels, rules = [], [], []
    for i, (source, block) in enumerate(zip(sources, blocks, strict=True)):
        label = esc(source.get("name") or source.get("source_id"))
        tabs.append(f'<input type="radio" name="source-tab" id="source-tab-{i}"{" checked" if i == 0 else ""}><label for="source-tab-{i}">{label}</label>')
        panels.append(f'<div class="source-tab-panel" data-tab="{i}">{block}</div>')
        rules.append(f'#source-tab-{i}:checked ~ .source-tab-panels [data-tab="{i}"]{{display:block}}')
    return f'<style>{"".join(rules)}</style><div class="source-tabs">{"".join(tabs)}<div class="source-tab-panels">{"".join(panels)}</div></div>'


def _xy_panel(source: dict[str, Any], view: DatasetView) -> str:
    xy = ((source.get("spectral") or {}).get("xy")) if isinstance(source, dict) else None
    if not xy:
        return ""
    rows = []
    charts_html: list[str] = []
    for item in xy[:20]:
        if not isinstance(item, dict):
            continue
        target = item.get("target") or "target"
        rows.append(
            f'<tr><th>{esc(target)}</th><td>{_f(item.get("max_abs_corr"), nd=3)}</td><td>{_f(item.get("argmax_axis"), nd=3)}</td><td>{_f(item.get("mean_abs_corr"), nd=3)}</td><td>{_pct(item.get("frac_abs_corr_gt_0_5"), nd=1)}</td></tr>'
        )
        if view.show_variable_plots and len(charts_html) < 3 and item.get("curve"):
            plot = _zoom(charts.xy_correlation_curve(item, title=f'{source.get("source_id")} · {target} spectral correlation', width=420), cls="xy-corr-chart", max_w=420)
            charts_html.append(_chart_reading(f"Spectral association with {target}", f"Read Pearson correlation (−1 to +1) along the spectral axis ({source.get('axis_unit') or 'unit not recorded'}); the solid curve shows |r| and the dashed curve shows signed r.", plot))
    if not rows:
        return ""
    table = (
        '<div class="table-scroll xy-table"><table class="data"><thead><tr><th>Target</th><th class="num">max |r|</th><th class="num">axis @ max</th><th class="num">mean |r|</th><th class="num">|r| ≥ .5</th></tr></thead>'
        f'<tbody>{"".join(rows)}</tbody></table></div>'
    )
    return f'<details class="xy-panel" open><summary>X-Y spectral correlation <span>{len(rows)}</span></summary><p class="panel-intro">Pearson r measures the linear association between each spectral channel (X) and a numeric target (Y), from −1 to +1. The table reports peak and average absolute correlation and the share of channels with |r| ≥ 0.5. These are in-dataset associations, not validation scores or proof of causation.</p><div class="xy-charts">{"".join(charts_html)}</div>{table}</details>'


_PERCENT_METRIC_KEYS = {
    "integrity.nan_ratio",
    "integrity.zero_ratio",
    "integrity.zero_column_ratio",
    "artefacts.spike_rate",
    "artefacts.jump_rate",
    "artefacts.clip_fraction",
}


def _metric_value_cell(row: dict[str, Any]) -> str:
    value = row.get("value")
    key = str(row.get("key") or "")
    if value is None:
        return "—"
    if key in _PERCENT_METRIC_KEYS and _isnum(value):
        return f"{float(value) * 100:.3g}%"
    if _isnum(value):
        return num(value, nd=5)
    return esc(value)


def _score_bucket(score: Any) -> str:
    if not _isnum(score):
        return "na"
    score_f = float(score)
    return "high" if score_f >= 0.72 else "mid" if score_f >= 0.42 else "low"


def _score_cell(score: Any) -> str:
    bucket = _score_bucket(score)
    if bucket == "na":
        return '<span class="score-pill score-na">—</span>'
    score_f = float(score)
    cls = f"score-{bucket}"
    return f'<span class="score-pill {cls}">{score_f:.2f}</span>'


def _metric_scores_panel(profile: dict[str, Any]) -> str:
    rows = QMETRICS.metric_score_rows(profile)
    if not rows:
        return ""
    html_rows = []
    numeric_scores = [score for row in rows if (score := _finite_float(row.get("score"))) is not None]
    worst = max(numeric_scores) if numeric_scores else None
    for row in rows:
        key = str(row.get("legacy_key") or row["key"])
        meaning = COMPUTED_METRIC_HELP.get(key, str(row.get("detects") or ""))
        score_note = str(row.get("score_note") or "No alert mapping is defined for this metric; an unavailable score does not mean a zero measured value.")
        help_text = f'{meaning} Scoring: {score_note.rstrip(".")}.'
        if "signal_scale" in score_note:
            help_text += " Signal scale is the larger of the absolute mean level and absolute peak-to-peak range, with a floor of 1e-12."
        help_text += " Higher alert scores indicate stronger heuristic concern, not a fault probability or an acceptance decision. A dash means unavailable."
        formula = esc(row.get("formula"))
        note = esc(row.get("score_note"))
        calc = f'<span>{formula}</span><small>{note}</small>' if note else f'<span>{formula}</span>'
        bucket = _score_bucket(row.get("score"))
        html_rows.append(
            f'<tr class="score-row-{bucket}"><td>{esc(row.get("family"))}</td>'
            f'<td>{C.explained_label(str(row.get("metric")), help_text)}<small>{esc(row.get("key"))}</small></td>'
            f'<td class="numt">{_metric_value_cell(row)}</td>'
            f'<td class="score-col">{_score_cell(row.get("score"))}</td>'
            f'<td>{esc(row.get("level"))}</td>'
            f'<td>{esc(row.get("interpretation"))}</td>'
            f'<td>{esc(row.get("causes"))}</td>'
            f'<td class="formula-cell">{calc}</td></tr>'
        )
    table = (
        '<div class="table-scroll metric-score-table"><table class="data"><thead><tr>'
        '<th>Family</th><th>Computed metric</th><th class="num">Value</th><th class="num">Alert score</th><th>Heuristic level</th><th>Descriptive interpretation</th><th>Possible causes to verify</th><th>Calculation / scoring</th>'
        f'</tr></thead><tbody>{"".join(html_rows)}</tbody></table></div>'
    )
    summary_meta = f'<em>highest alert {worst:.2f}</em>' if worst is not None else ""
    intro = '<p class="panel-intro">Value is the measured quantity; alert score is its heuristic mapping to 0–1. Levels are weak below 0.42, medium from 0.42, and strong from 0.72. These are display bands, not calibrated acceptance thresholds. A dash means unavailable, never zero. Possible causes are suggestions to investigate. Use each metric’s ? control for its meaning and scoring: hover for a hint, or expand it with a tap, Enter or Space.</p>'
    return f'<details class="metric-scores"><summary>Computed metric scores <span>{len(rows)}</span>{summary_meta}</summary>{intro}{table}</details>'


def _source_profiles(view: DatasetView) -> list[tuple[str, dict[str, Any]]]:
    out: list[tuple[str, dict[str, Any]]] = []
    for source in (view.card or {}).get("sources") or []:
        profile = ((source.get("spectral") or {}).get("profile")) if isinstance(source, dict) else None
        if isinstance(profile, dict):
            out.append((str(source.get("source_id") or source.get("name") or "source"), profile))
    return out


def _combined_diagnostics(profiles: list[tuple[str, dict[str, Any]]], *, domain_context: str | None = None) -> list[dict[str, Any]]:
    by_key: dict[str, dict[str, Any]] = {}
    for source_id, profile in profiles:
        for diag in profile.get("diagnostics") or []:
            if not isinstance(diag, dict):
                continue
            diag = QMETRICS.diagnostic_presentation(diag, domain_context=domain_context)
            if diag is None:
                continue
            key = str(diag.get("key") or diag.get("label"))
            current = by_key.get(key)
            if current is None or (_isnum(diag.get("score")) and (not _isnum(current.get("score")) or float(diag["score"]) > float(current["score"]))):
                item = dict(diag)
                item["source_id"] = source_id
                by_key[key] = item
    rows = list(by_key.values())
    rows.sort(key=lambda d: (not _isnum(d.get("score")), -float(d.get("score") or 0.0)))
    return rows[:10]


def _profile_panel(view: DatasetView) -> str:
    profiles = _source_profiles(view)
    scores = _dataset_profile_scores(view)
    if not profiles and not scores:
        return f'<section class="panel wide"><h2>Dataset property explorer</h2><div class="panel-body">{C.panel_intro("Dataset property explorer")}<p class="dl-note">Property scores and diagnostic evidence are unavailable in this identity card.</p></div></section>'
    radar = ""
    if scores:
        radar = _zoom(charts.radar_profiles([{"label": view.name, "scores": scores}], title=f"{view.name} property profile", width=520), cls="profile-radar", max_w=520)
        radar = _chart_reading("How to read the profile", "The center is 0 and the outer ring is 1. Larger values indicate stronger anomaly or heterogeneity signals on that axis. Compare individual axes using the table; this is not an overall quality grade. Missing axes are left blank, and partial profiles have no filled polygon.", radar)
    diagnostics = _combined_diagnostics(profiles, domain_context=((view.card or {}).get("qualification_provenance") or {}).get("diagnostic_domain"))
    diag_chart = _zoom(charts.diagnostic_bars(diagnostics, width=520), cls="diag-chart", max_w=520) if diagnostics else ""
    if diag_chart:
        diag_chart = '<div class="diagnostic-scroll" role="region" aria-label="Diagnostic hypotheses chart, horizontally scrollable" tabindex="0">' + diag_chart + '</div>'
        diag_chart = _chart_reading("Possible explanations to investigate", "Bars rank heuristic signatures from 0 to 1. They do not estimate the probability of a physical fault. On narrow screens, scroll the chart horizontally. Full labels, scores, evidence coverage, possible causes and required external checks are in the table below.", diag_chart)
    diag_rows = []
    for d in diagnostics[:8]:
        evidence = ", ".join(f'{esc(e.get("signal"))} {float(e.get("level") or 0):.2f}' for e in (d.get("evidence") or [])[:3] if isinstance(e, dict))
        source = f'<small>{esc(d.get("source_id"))}</small>' if d.get("source_id") else ""
        coverage = f'{num(100 * d["evidence_coverage"])} %' if _isnum(d.get("evidence_coverage")) else "not reported"
        checks = "<br>".join(esc(item) for item in d.get("recommended_verifications", []))
        diag_rows.append(
            f'<tr><th>{esc(d.get("label"))}{source}</th><td class="score-col">{_score_cell(d.get("score"))}</td>'
            f'<td>{esc(d.get("strength"))}</td><td>{coverage}</td><td>{esc(evidence)}</td><td>{esc(d.get("interpretation"))}</td><td>{checks}</td></tr>'
        )
    diag_table = (
        '<div class="table-scroll"><table class="data diag-table"><caption>Diagnostic hypotheses and supporting evidence</caption><thead><tr><th>Diagnostic</th><th class="num">Score</th><th>Heuristic strength</th><th>Evidence coverage</th><th>Signals</th><th>Possible cause</th><th>Required external checks</th></tr></thead>'
        f'<tbody>{"".join(diag_rows)}</tbody></table></div>'
        if diag_rows else '<p class="dl-note">No diagnostic hypothesis available for this card.</p>'
    )
    score_rows = "".join(
        f'<tr><th>{C.explained_label(label, PROFILE_HELP.get(k))}</th><td>{format(scores[k], ".2f") if k in scores else "unavailable"}</td></tr>'
        for k, label in QMETRICS.profile_score_labels().items()
    )
    score_table = f'<div class="stat-card"><h4>Profile axes</h4>{C.panel_intro("Profile axes", guide=False)}<table class="stat-table">{score_rows}</table></div>' if score_rows else ""
    score_vals = [(k, float(v)) for k, v in scores.items() if _isnum(v)]
    summary = ""
    if score_vals:
        mean_score = sum(v for _k, v in score_vals) / len(score_vals)
        worst_key, worst_score = max(score_vals, key=lambda kv: kv[1])
        worst_label = QMETRICS.profile_score_labels().get(worst_key, worst_key)
        summary = (
            '<div class="profile-summary">'
            f'<div><span>Mean available profile score</span><b>{mean_score:.2f}</b></div>'
            f'<div><span>Highest axis</span><b>{esc(worst_label)} · {worst_score:.2f}</b></div>'
            f'<div><span>Diagnostics</span><b>{len(diagnostics)}</b></div>'
            f'<div><span>Sources profiled</span><b>{len(profiles)}</b></div>'
            '</div>'
        )
    provenance_rows = []
    for source_id, profile in profiles:
        producer = profile.get("producer")
        if not isinstance(producer, dict):
            continue
        fields = [source_id, producer.get("name"), producer.get("engine_version"), producer.get("protocol_version"), producer.get("population_id"), producer.get("context_id"), producer.get("view_id")]
        provenance_rows.append("<tr>" + "".join(f"<td>{esc(value)}</td>" for value in fields) + "</tr>")
    provenance = (
        '<h3>Assessment context</h3>'
        + C.panel_intro("Assessment context", text="Identify the engine, protocol and observation population that produced each source assessment before comparing results.", guide=False) +
        '<div class="table-scroll"><table class="data assessment-context"><thead><tr><th>Source</th><th>Engine</th><th>Engine version</th><th>Protocol</th><th>Population</th><th>Context</th><th>View</th></tr></thead>'
        f'<tbody>{"".join(provenance_rows)}</tbody></table></div>'
        if provenance_rows else ""
    )
    body = (
        f'{summary}{provenance}'
        '<div class="explorer-grid">'
        f'<div>{radar}{score_table}</div>'
        f'<div>{diag_chart}</div>'
        '</div>'
        '<p class="dl-note">Heuristic signature scores are not calibrated probabilities of physical causes: 0.78 does not mean a 78% causal probability. Missing evidence remains unavailable. RMS/SAM describe dispersion around the dataset mean, without an independent external reference.</p>'
        f'{diag_table}'
    )
    return f'<section class="panel wide"><h2>Dataset property explorer</h2><div class="panel-body">{C.panel_intro("Dataset property explorer")}{body}</div></section>'


def _metric_reference_panel() -> str:
    rows = []
    for item in QMETRICS.metric_catalog():
        rows.append(
            f'<tr><td>{esc(item["family"])}</td><td><code>{esc(item["metric"])}</code></td><td>{esc(item["detects"])}</td>'
            f'<td>{esc(item["high"])}</td><td>{esc(item["low"])}</td><td>{esc(item["causes"])}</td>'
            f'<td class="formula-cell"><span>{esc(item.get("formula"))}</span><small>{esc(item.get("score_note"))}</small></td></tr>'
        )
    tech_rows = []
    for item in QMETRICS.technology_guidance():
        tech_rows.append(
            f'<tr><td>{esc(item["technology"])}</td><td>{esc(item["adaptations"])}</td><td>{esc(item["anomalies"])}</td><td>{esc(item["comment"])}</td></tr>'
        )
    bug_rows = []
    for item in QMETRICS.bug_method_catalog():
        bug_rows.append(
            f'<tr><td>{esc(item["family"])}</td><td>{esc(item["methods"])}</td><td>{esc(item["detects"])}</td><td>{esc(item["status"])}</td></tr>'
        )
    table = (
        '<div class="table-scroll"><table class="data metric-ref"><thead><tr><th>Family</th><th>Metric</th><th>What it measures</th><th>Higher values suggest</th><th>Lower values suggest</th><th>Possible causes</th><th>Calculation / score</th></tr></thead>'
        f'<tbody>{"".join(rows)}</tbody></table></div>'
    )
    catalog = f'<details class="reference-guidance"><summary>Metric catalog <span>{len(rows)}</span></summary>{C.panel_intro("Metric catalog", guide=False)}{table}</details>'
    tech = (
        '<details class="tech-guidance"><summary>Technology-specific extensions</summary>'
        + C.panel_intro("Technology-specific extensions", guide=False) +
        '<div class="table-scroll"><table class="data"><thead><tr><th>Technology</th><th>Adaptations / metrics</th><th>Target anomalies</th><th>Practical guidance</th></tr></thead>'
        f'<tbody>{"".join(tech_rows)}</tbody></table></div></details>'
    )
    bug = (
        '<details class="tech-guidance"><summary>Bug-hunting / supervised audits</summary>'
        + C.panel_intro("Bug-hunting / supervised audits", guide=False) +
        '<div class="table-scroll"><table class="data"><thead><tr><th>Potential issue family</th><th>Suggested methods</th><th>What it detects</th><th>Explorer availability</th></tr></thead>'
        f'<tbody>{"".join(bug_rows)}</tbody></table></div></details>'
    )
    return f'<section class="panel wide"><h2>Metric interpretation reference</h2><div class="panel-body">{C.panel_intro("Metric interpretation reference")}{catalog}{tech}{bug}</div></section>'


def render_guide(*, studies: bool = False) -> str:
    """A linked, self-contained reading guide using the same definitions as the inline help."""
    glossary = "".join(f'<tr><th scope="row">{esc(label)}</th><td>{esc(text)}</td></tr>' for label, text in METRIC_HELP.items())
    guidance = "".join(
        f'<section class="panel wide" id="{key}"><h2>{title}</h2><div class="panel-body">{content}</div></section>'
        for key, (title, content) in GUIDE_SECTIONS.items()
    )
    body = f"""
{C.nav('', 'guide', studies=studies)}
<section class="section section-paper" style="padding-top:84px"><div class="container">
  {C.section_head('Reading guide', 'Understand the <em>dataset cards</em>', 'What each section answers, how to interpret the charts, and what the scores can and cannot tell you.')}
  <nav class="guide-links" aria-label="Guide sections"><a href="#access">Access and rights</a><a href="#pca">Why PCA?</a><a href="#scores">Scores and missing evidence</a><a href="#glossary">Metric glossary</a></nav>
</div></section>
<section class="section"><div class="container"><div class="panel-grid">
  {guidance}
  <section class="panel wide" id="glossary"><h2>Metric glossary</h2><div class="panel-body">
    <p>The same explanations appear beside values through the question-mark controls. Activate a control with touch, Enter or Space to read its explanation and documentation in a window that fits your screen. p95 means the 95th percentile; SD means standard deviation; CV means coefficient of variation.</p>
    <div class="table-scroll"><table class="data"><caption>Source and variable statistics</caption><thead><tr><th>Metric</th><th>Meaning and limitations</th></tr></thead><tbody>{glossary}</tbody></table></div>
  </div></section>
  {_metric_reference_panel()}
</div></div></section>
{C.footer('')}
"""
    # Reference panel links normally resolve from dataset/, but the guide lives at the root.
    body = body.replace('href="../guide.html"', 'href="guide.html"')
    return page(title="Reading guide - nirs4all-datasets", rel="", body=body, active="guide", path="guide.html", description="Understand dataset access, PCA plots, property metrics and heuristic diagnostic scores.")


def _var_has_data(v: dict[str, Any]) -> bool:
    """Whether a variable carries any usable values (drops all-missing / no-class columns)."""
    stats = v.get("stats") or {}
    n, missing = stats.get("n") or 0, stats.get("n_missing") or 0
    all_missing = bool(n) and missing >= n
    no_class = v.get("type") != "numeric" and (stats.get("n_classes") or 0) < 1
    return not (all_missing or no_class)


def _variable_card(view: DatasetView, v: dict[str, Any]) -> str:
    """One variable: a distribution chart (only when there is spread) + its real statistics."""
    classification = v.get("task_type") == "classification" and bool(v.get("class_stats")) and view.show_value_stats
    stats = (v.get("class_stats") if classification else v.get("stats")) or {}
    shape = v.get("shape") or {}
    balance = v.get("balance") or {}
    is_num = v.get("type") == "numeric" and not classification
    name = v.get("name") or "—"
    unit = v.get("unit")
    tag = " · ".join(filter(None, [v.get("role"), "classification" if v.get("task_type") == "classification" else v.get("type"), unit]))

    chart = ""
    if view.show_variable_plots:
        if is_num and view.show_value_stats:
            hist = v.get("histogram") or {}
            if hist.get("counts") and len([c for c in hist["counts"] if c]) >= 2:
                chart = charts.histogram_bins(hist["edges"], hist["counts"], title=f"{name} distribution", unit=unit or "", width=440)
            elif _isnum(stats.get("min")) and stats.get("min") != stats.get("max"):
                chart = charts.boxplot(stats, title=f"{name} distribution", unit=unit or "", width=440)
        elif not is_num and (stats.get("n_classes") or 0) >= 2:
            tc = [c for c in (stats.get("top_classes") or []) if isinstance(c, dict)]
            cat_rows = [(str(c.get("name")), count) for c in tc if (count := _finite_float(c.get("count"))) is not None and count > 0]
            if any(count > 1 for _label, count in cat_rows):
                chart = charts.bar_chart(cat_rows, title=f"{name} classes", top_n=10, width=440)

    if is_num and view.show_value_stats:
        rows = [
            ("n / missing", f'{num(stats.get("n"))} / {num(stats.get("n_missing"))}'),
            ("Mean ± SD", f'{_f(stats.get("mean"), nd=4)} ± {_f(stats.get("std"), nd=3)}' if _isnum(stats.get("mean")) else None),
            ("Median", _f(stats.get("median"), nd=4)),
            ("Range", f'{_f(stats.get("min"), nd=4)} – {_f(stats.get("max"), nd=4)}' if _isnum(stats.get("min")) else None),
            ("CV", _f(shape.get("cv"), nd=3)),
            ("Skew / kurtosis", f'{_f(shape.get("skewness"), nd=2)} / {_f(shape.get("kurtosis"), nd=2)}' if _isnum(shape.get("skewness")) else None),
            ("Normal?", _f(shape.get("is_normal")) if shape.get("is_normal") is not None else None),
        ]
    elif is_num:
        rows = [("n / missing", f'{num(stats.get("n"))} / {num(stats.get("n_missing"))}'), ("Values", "hidden (token-gated)")]
    else:
        top = (stats.get("top_classes") or [{}])[0]
        rows = [
            ("n / missing", f'{num(stats.get("n"))} / {num(stats.get("n_missing"))}'),
            ("Classes", _f(stats.get("n_classes"))),
            ("Balance (entropy)", _f(balance.get("normalized_entropy"), nd=2)),
            ("Imbalance ratio", _f(balance.get("imbalance_ratio"), nd=1)),
            ("Top class", f'{esc(top.get("name"))} ({num(top.get("count"))})' if top.get("name") is not None else None),
        ]

    body = "".join(f'<tr><th>{C.explained_label(label)}</th><td>{value}</td></tr>' for label, value in rows if value is not None)
    chart_html = _zoom(chart, cls="var-chart", max_w=440) if chart else ""
    if is_num:
        purpose = f"Read the recorded value distribution and summary statistics in {unit}." if unit else "Read the recorded value distribution and summary statistics; no measurement unit is recorded."
        if not view.show_value_stats:
            purpose = "Review observation and missing-value counts; numeric values are unavailable in this view."
    else:
        purpose = "Compare recorded category counts and class balance."
        if chart:
            purpose += " Bar lengths show observations in each displayed category."
    if not chart:
        purpose += " No distribution plot is available; use the recorded statistics below."
    if v.get("task_type") == "unavailable":
        purpose += " Task inference is unavailable because the optional nirs4all-io detector was unavailable during qualification; numeric storage does not establish a regression task. Requalify with nirs4all-io installed to determine this target's task."
    return (
        f'<div class="var-card"><div class="var-card-head"><h4>{esc(name)}</h4>'
        f'<span class="var-tag">{esc(tag)}</span></div>{C.panel_intro("Variable distribution", text=purpose, guide=False)}{chart_html}<table class="stat-table">{body}</table></div>'
    )


def _curation_panel(view: DatasetView) -> str:
    report = (view.card or {}).get("curation") or {}
    if not report.get("views") or not view.show_value_stats:
        return ""
    rows = []
    for variable in report.get("variables", []):
        stats = variable.get("stats") or {}
        extent = f'{num(stats.get("min"))} – {num(stats.get("max"))}' if stats.get("type") == "numeric" else f'IR {num(stats.get("imbalance_ratio"))}'
        rows.append(f'<tr><td>{esc(variable.get("name"))}</td><td>{esc(variable.get("view"))}</td><td>{num(stats.get("n_unique"))}</td><td>{num(stats.get("completeness_pct"))}%</td><td>{extent}</td></tr>')
    counts = report["views"]
    summary = f'{len(counts.get("M", []))} experimental metadata fields (M) · {len(counts.get("Y", []))} informative targets (Y).'
    table = '<table><thead><tr><th>Variable</th><th>Role</th><th>Distinct values</th><th>Complete</th><th>Range / balance</th></tr></thead><tbody>' + "".join(rows) + '</tbody></table>'
    return '<section class="panel wide"><h2>Curated scientific variables</h2><div class="panel-body">' + C.panel_intro("Curated scientific variables") + '<p>' + esc(summary) + '</p>' + table + '<p class="dl-note">Identifiers and sampling groups remain available separately. Statistics count exported observations.</p></div></section>'


def _variables_panel(view: DatasetView, rel: str) -> str:
    card = view.card or {}
    variables = card.get("variables") or []
    if not variables:
        return f'<section class="panel"><h2>Variables</h2><div class="panel-body">{C.panel_intro("Variables")}<p class="dl-note">No target or metadata variable summaries are recorded in this identity card.</p></div></section>'

    usable = [v for v in variables if _var_has_data(v)]
    omitted = len(variables) - len(usable)
    targets = [v for v in usable if v.get("role") == "target"]
    meta_all = [v for v in usable if v.get("role") != "target"]
    # a single-valued metadata column (e.g. unit = "nanometer") is not a distribution — list it
    # compactly as key = value rather than a dataviz card with a pointless 1-bar chart.
    meta = [v for v in meta_all if not _is_constant(v)]
    constant = [v for v in meta_all if _is_constant(v)]
    blocks: list[str] = []
    if targets:
        blocks.append(f'<h3 class="var-group">Targets <span>{len(targets)}</span></h3>')
        blocks.append(f'<div class="var-grid">{"".join(_variable_card(view, v) for v in targets)}</div>')
    if meta:
        blocks.append(f'<h3 class="var-group">Metadata <span>{len(meta)}</span></h3>')
        blocks.append(f'<div class="var-grid">{"".join(_variable_card(view, v) for v in meta)}</div>')
    if constant:
        items = "".join(f'<li><span>{esc(v.get("name"))}</span><b>{_constant_value(view, v)}</b></li>' for v in constant)
        blocks.append(f'<details class="const-meta"><summary>Constant metadata <span>{len(constant)}</span></summary>{C.panel_intro("Constant metadata", guide=False)}<ul>{items}</ul></details>')
    if omitted:
        blocks.append(f'<p class="dl-note">{omitted} variable(s) omitted (no recorded values).</p>')
    if not targets and not meta and not constant:
        blocks.append('<p class="dl-note">No variable carries recorded values.</p>')
    return f'<section class="panel wide"><h2>Variables</h2><div class="panel-body">{C.panel_intro("Variables")}{"".join(blocks)}</div></section>'


def _is_constant(v: dict[str, Any]) -> bool:
    """A variable with a single distinct value (a constant column — no distribution to plot)."""
    stats = v.get("stats") or {}
    if v.get("type") == "numeric":
        return _isnum(stats.get("min")) and stats.get("min") == stats.get("max")
    return (stats.get("n_classes") or 0) <= 1


def _constant_value(view: DatasetView, v: dict[str, Any]) -> str:
    """The single value of a constant column (or a token-gated placeholder)."""
    if not view.show_value_stats:
        return "—"
    stats = v.get("stats") or {}
    if v.get("type") == "numeric":
        return f'<span class="numt">{num(stats.get("min"))}{(" " + esc(v.get("unit"))) if v.get("unit") else ""}</span>'
    top = (stats.get("top_classes") or [{}])[0]
    return esc(top.get("name")) if top.get("name") is not None else "—"


def _alignment_panel(view: DatasetView) -> str:
    card = view.card or {}
    al = card.get("alignment") or {}
    if not al:
        return f'<section class="panel"><h2>Alignment</h2><div class="panel-body">{C.panel_intro("Alignment")}<p class="dl-note">Observation-to-sample alignment is not recorded in this identity card.</p></div></section>'
    reps = al.get("reps_per_sample") or {}
    rows: list[tuple[str, Any]] = [
        ("Alignment level", al.get("level")),
        ("Sample id available", "yes" if al.get("sample_id_available") else "no"),
        ("Samples", num(al.get("n_samples"))),
        ("Observations (total)", num(al.get("n_observations_total"))),
    ]
    if reps:
        rows.append(("Exported observations per unit", f'min {num(reps.get("min"))} · mean {num(reps.get("mean"))} · max {num(reps.get("max"))}'))
    if al.get("identity_status"):
        rows.append(("Identity status", al["identity_status"]))
        rows.append(("Documented technical repetitions", al.get("technical_repetitions") if al.get("technical_repetitions") is not None else "ND"))
        rows.append(("Source unit", al.get("unit")))
    return f'<section class="panel"><h2>Alignment</h2><div class="panel-body">{C.panel_intro("Alignment")}{_kv(rows)}</div></section>'


def _splits_panel(view: DatasetView) -> str:
    card = view.card or {}
    splits = card.get("splits") or []
    if not splits:
        return f'<section class="panel"><h2>Splits</h2><div class="panel-body">{C.panel_intro("Splits")}<p class="dl-note">No original partition summaries are recorded. Loading does not create a train/test split.</p></div></section>'
    items: list[str] = []
    for s in splits:
        parts = s.get("partitions") or {}
        parts_str = ", ".join(f"{esc(k)}: {num(val)}" for k, val in parts.items()) or "—"
        items.append(f'<tr><th>{esc(s.get("name"))}</th><td>{parts_str} <span class="badge neutral" style="margin-left:6px">documented · not applied</span></td></tr>')
    return f'<section class="panel"><h2>Splits</h2><div class="panel-body">{C.panel_intro("Splits")}<table class="kv"><tbody>{"".join(items)}</tbody></table></div></section>'


def _provenance_panel(view: DatasetView) -> str:
    card = view.card or {}
    prov = card.get("provenance") or {}
    rows: list[str] = []
    if not view.has_card:
        doi = view.entry.get("doi") if view.tier != "anonymized" else None
        citation = f'<table class="kv"><tbody><tr><th>Dataset DOI</th><td>{locator_link(doi)}</td></tr></tbody></table>' if doi else ""
        return f'<section class="panel wide"><h2>Provenance &amp; citation</h2><div class="panel-body">{C.panel_intro("Provenance &amp; citation")}{citation}<p class="dl-note">Detailed origin and publication records are unavailable until a current identity card is built.</p></div></section>'
    if prov.get("contributor"):
        rows.append(f'<tr><th>Contributor</th><td>{esc(prov.get("contributor"))}</td></tr>')
    if prov.get("reference_method"):
        rows.append(f'<tr><th>Reference method</th><td>{esc(prov.get("reference_method"))}</td></tr>')
    if prov.get("conversion_status"):
        rows.append(f'<tr><th>Conversion status</th><td>{esc(prov.get("conversion_status"))}</td></tr>')
    for src in prov.get("origin_sources") or []:
        label = f'{src.get("kind")} [{src.get("access")}]'
        title = f' — {esc(src.get("title"))}' if src.get("title") else ""
        lic = f' <span class="badge neutral">{esc(src.get("license"))}</span>' if src.get("license") else ""
        rows.append(f'<tr><th>Origin · {esc(label)}</th><td>{locator_link(src.get("locator"))}{title}{lic}</td></tr>')
    for pub in prov.get("publications") or []:
        if pub.get("doi"):
            t = f' — {esc(pub.get("title"))}' if pub.get("title") else ""
            yr = f' ({esc(pub.get("year"))})' if pub.get("year") else ""
            rows.append(f'<tr><th>Publication</th><td>{locator_link(pub.get("doi"))}{t}{yr}</td></tr>')
    if not rows:
        return f'<section class="panel wide"><h2>Provenance &amp; citation</h2><div class="panel-body">{C.panel_intro("Provenance &amp; citation")}<p class="dl-note">Origin and citation details are not recorded in this identity card.</p></div></section>'
    return f'<section class="panel wide"><h2>Provenance &amp; citation</h2><div class="panel-body">{C.panel_intro("Provenance &amp; citation")}<table class="kv"><tbody>{"".join(rows)}</tbody></table></div></section>'


def _governance_integrity_panel(view: DatasetView) -> str:
    card = view.card or {}
    gov = card.get("governance") or {}
    integ = card.get("integrity") or {}
    versions = card.get("versions") or {}
    if not view.has_card:
        gov = {"license": view.entry.get("license")}
        versions = {"content": view.entry.get("content_version"), "schema_protocol": view.entry.get("schema_protocol")}
    rows: list[tuple[str, Any]] = [
        ("Tier", TIER_LABELS[view.tier]),
        ("License", gov.get("license")),
        ("Permitted use", gov.get("permitted_use")),
        ("Access policy", gov.get("access_policy")),
        ("Redistribution", gov.get("redistribution_rights")),
        ("Content version", versions.get("content")),
        ("Schema / protocol", versions.get("schema_protocol")),
    ]
    doi = view.entry.get("doi") if view.has_card or view.tier != "anonymized" else None
    if doi:
        rows.append(("DOI", locator_link(doi)))
    for label, key in (("Content hash", "content_hash"), ("Processing hash", "processing_hash"), ("Metadata hash", "metadata_hash")):
        val = integ.get(key)
        if val:
            rows.append((label, f'<code style="font-size:.78rem">{esc(str(val)[:16])}…</code>'))
    availability = '<p class="dl-note">Detailed policies and integrity hashes are unavailable until a current identity card is built.</p>' if not view.has_card else ""
    return f'<section class="panel wide"><h2>Governance &amp; integrity</h2><div class="panel-body">{C.panel_intro("Governance &amp; integrity")}{_kv(rows)}{availability}</div></section>'


def _tier_note(view: DatasetView) -> str:
    if view.tier in {"public_origin", "private"}:
        if view.has_open_retrieval:
            return (
                '<div class="tier-note"><div><strong>Original source available without a Dataverse token.</strong> '
                'The provider retains rights over copies. The listing grants no redistribution rights. '
                'See the loading example below for available retrieval and assembly steps.</div></div>'
            )
        provenance = (view.card or {}).get("provenance") or {}
        links = [locator_link(origin["locator"]) for origin in provenance.get("origin_sources") or [] if origin.get("locator") and origin.get("kind") != "script"]
        access = "Request access from the provider at " + ", ".join(links) + ". " if links else "Check the citation for author contact details. "
        if view.tier == "public_origin":
            return (
                '<div class="tier-note"><div><strong>Public listing under provider terms.</strong> '
                f"{access}The provider retains rights over copies. The listing grants no redistribution rights.</div></div>"
            )
        return (
            '<div class="tier-note private"><span class="ico">&#128274;</span><div>'
            "<strong>No automatic open retrieval route is recorded.</strong> Current catalog metadata is shown. "
            f"{access}If your project hosts a copy, "
            "use its server URL and project token. A Dataverse token works only for a configured Dataverse DOI.</div></div>"
        )
    if view.tier == "anonymized":
        return (
            '<div class="tier-note anonymized"><span class="ico">&#127917;</span><div>'
            "<strong>Anonymized dataset.</strong> Variable names are masked (<code>var_NNN</code>) and numeric "
            "targets are normalized; the original description, keywords, and per-variable plots are withheld. "
            "Only the structure and normalized statistics are shown.</div></div>"
        )
    return ""


def _downloads(view: DatasetView, rel: str) -> str:
    """Metadata downloads — only for public datasets (the card itself holds no bytes; bytes never served)."""
    if not view.show_metadata_downloads or not view.has_card:
        if view.has_card:
            return '<p class="dl-note">Metadata downloads are available for the open redistribution tier only. The dataset bytes are never served here — fetch them from the origin / DOI above.</p>'
        return ""
    return (
        '<div class="dl-row">'
        f'<a class="dl-btn" href="{rel}data/{esc(view.id)}.card.json">card.json</a>'
        f'<a class="dl-btn" href="{rel}data/{esc(view.id)}.croissant.json">croissant.json</a>'
        '<span class="dl-note">Identity metadata only — the dataset bytes live at the origin / DOI.</span>'
        '</div>'
    )


def render_dataset(view: DatasetView, *, review: str = "", studies: bool = False) -> str:
    rel = "../"
    e = view.entry
    domain = e.get("domain") or ""
    family = C.family_label(e.get("spectro_family") or "")

    badges = [C.tier_badge(view.tier)]
    if view.has_open_retrieval:
        badges.insert(0, C.badge("Open source access", "info"))
    rb = C.retrieval_badge(e.get("retrieval_status"))
    if rb:
        badges.append(rb)
    if (e.get("n_sources") or 0) > 1:
        badges.append(C.badge(f'{e.get("n_sources")} sources', "info"))
    if (e.get("n_targets") or 0) == 0:
        badges.append(C.badge("metadata-only", "neutral"))
    if e.get("has_split"):
        badges.append(C.badge("native split", "neutral"))
    if not view.has_card:
        badges.append(C.badge("card pending", "warn"))
    elif view.is_stale:
        badges.append(C.badge("stale card", "warn"))

    keywords = "".join(f'<span class="kw">{esc(k)}</span>' for k in view.keywords)
    desc = f'<p class="ds-sub">{esc(view.description)}</p>' if view.description else ""
    tags = f'<div class="ds-tags">{keywords}</div>' if keywords else ""

    if view.has_card:
        kpis = C.kpi_strip([
            (num(e.get("n_samples")) if e.get("n_samples") is not None else "—", "samples"),
            (num(e.get("n_features_total")) if e.get("n_features_total") is not None else "—", "wavelengths"),
            (num(e.get("n_sources") or 0), "sources"),
            (num(e.get("n_targets") or 0), "targets"),
            (num(e.get("n_metadata") or 0), "metadata"),
            (esc(family or "—"), "family"),
        ])
        panels = "".join([
            _provenance_panel(view),
            _governance_integrity_panel(view),
            _profile_panel(view),
            _sources_panel(view, rel),
            _metric_reference_panel(),
            _curation_panel(view),
            _variables_panel(view, rel),
            _alignment_panel(view),
            _splits_panel(view),
        ])
        content = f'<div class="panel-grid">{panels}</div>'
    else:
        kpis = ""
        rows = _kv([
            ("Source collection", domain),
            ("Family", family),
            ("Retrieval", e.get("retrieval_status")),
            ("Sources", num(e.get("n_sources") or 0)),
            ("Targets", num(e.get("n_targets") or 0)),
        ])
        content = (
            f'<div class="panel-grid">{_provenance_panel(view)}{_governance_integrity_panel(view)}'
            '<section class="panel wide"><h2>Identity card pending</h2>'
            f'<div class="panel-body">{C.panel_intro("Identity card pending")}<p class="dl-note">A current statistical identity card is unavailable. '
            f'The current catalog metadata is shown above and below.</p>{rows}</div></section></div>'
        )

    analysis_note = ""
    if view.card and (view.card.get("qualification_provenance") or {}).get("assessment_mode") == "source_review":
        scope = view.card["qualification_provenance"]["scope"]
        analysis_note = f'<p><strong>Analysis scope · {esc(scope)}</strong> {esc(" ".join(view.card["warnings"]))}</p>'
    meta_description = _dataset_meta_description(view, domain, family)
    dataset_schema: dict[str, Any] = {
        "@context": "https://schema.org",
        "@type": "Dataset",
        "name": view.name,
        "identifier": view.id,
        "url": f"{SITE_URL}/dataset/{view.id}.html",
        "description": meta_description,
        "isPartOf": {"@type": "DataCatalog", "name": "nirs4all-datasets", "url": f"{SITE_URL}/"},
    }
    if view.keywords:
        dataset_schema["keywords"] = view.keywords
    if e.get("license"):
        dataset_schema["license"] = e.get("license")
    if e.get("doi"):
        doi = str(e.get("doi"))
        dataset_schema["sameAs"] = doi if doi.startswith("http") else f"https://doi.org/{doi.removeprefix('doi:')}"

    body = f"""
{C.nav(rel, "catalog", studies=studies)}
<section class="ds-hero section-paper">
  <div class="container">
    <a class="back" href="{rel}catalog.html">&larr; Back to the catalog</a>
    <div class="ds-tags" style="margin-bottom:12px">{"".join(badges)}</div>
    <h1 class="ds-title">{esc(view.name)}</h1>
    <div class="ds-domain" style="margin-top:8px;color:var(--teal-d);font-size:.8rem;text-transform:uppercase;letter-spacing:.06em;font-weight:600">{esc(domain)}{(" · " + esc(family)) if family else ""}</div>
    {desc}
    {tags}
    {_tier_note(view)}
  </div>
</section>
<section class="section" style="padding-top:36px">
  <div class="container">
    {kpis}
    {analysis_note}
    {review if view.tier != "anonymized" else ""}
    <div style="margin-top:26px">{content}</div>
    <section class="panel wide" style="margin-top:20px"><h2>Load this dataset</h2><div class="panel-body">{C.panel_intro("Load this dataset")}{C.load_snippet(view.id, view.tier, doi=e.get("doi"), open_retrieval=view.has_open_retrieval, retrieval_status=e.get("retrieval_status"), raw_route_available=bool(e.get("retrieval_route_count")))}<div style="margin-top:16px">{_downloads(view, rel)}</div></div></section>
  </div>
</section>
{C.footer(rel)}
"""
    return page(
        title=f"{view.name} - nirs4all-datasets",
        rel=rel,
        body=body,
        active="catalog",
        path=f"dataset/{view.id}.html",
        description=meta_description,
        schema=dataset_schema,
    )


def _dataset_meta_description(view: DatasetView, domain: str, family: str) -> str:
    e = view.entry
    parts = [view.description.strip()] if view.description else []
    facts = []
    if e.get("n_samples") is not None:
        facts.append(f"{num(e.get('n_samples'))} samples")
    if e.get("n_features_total") is not None:
        facts.append(f"{num(e.get('n_features_total'))} spectral features")
    if domain:
        facts.append(str(domain))
    if family:
        facts.append(str(family))
    if facts:
        parts.append(", ".join(facts) + ".")
    if not parts:
        parts.append(f"Dataset identity card for {view.name} in the nirs4all NIRS reference dataset catalog.")
    return " ".join(parts)


def render_cohort(card: dict[str, Any], *, studies: bool) -> str:
    """Render the local IO inventory without values, IDs, labels or coordinate lists."""
    name = card["id"]
    sections = []
    for source in card["sources"]:
        units = source.get("axis_units") or {}
        axes = " × ".join(f"{axis} ({units[axis]})" if units.get(axis) else axis for axis in source["axes"])
        shape = " × ".join("variable" if n is None else str(n) for n in source["shape"])
        table = _kv([("Modality", source["modality"]), ("Representation", source["representation_id"]),
                     ("Axes", axes), ("Shape", shape), ("Data type", source["dtype"]), ("Present rows", source["present"])])
        sections.append(f'<section class="panel"><h2>{esc(source["source_id"])}</h2><div class="panel-body">{table}</div></section>')
    body = f"""{C.nav("../", "catalog", studies=studies)}
    <main class="section section-paper" style="padding-top:96px"><div class="container">
    <a class="back" href="../catalog.html">← Back to the catalog</a>
    <h1 class="ds-title">{esc(name)}</h1><p>Local cohort · {card["n_samples"]} rows · {card["n_targets"]} targets ·
    {esc(card["source_alignment"])} alignment</p><div class="panel-grid">{''.join(sections)}</div>
    <pre>from nirs4all_datasets import get
data = get("{esc(name)}")</pre></div></main>{C.footer("../")}"""
    return page(title=name, path=f"dataset/{name}.html", rel="../", body=body, active="catalog")
