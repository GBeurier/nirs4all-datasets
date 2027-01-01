"""Render public research metadata separately from the bank of loadable datasets."""

from __future__ import annotations

import json
from collections import Counter
from pathlib import Path
from typing import Any
from urllib.parse import urlsplit

from nirs4all_datasets.studies import access_command

from . import components as C
from .escape import esc
from .model import PUBLIC, PUBLIC_ORIGIN, Catalog
from .theme import page

Record = dict[str, Any]


def _path(row: Record) -> str:
    return f'dataset/{row["dataset"]}.html#study' if row["dataset"] else f'study/{row["id"]}.html'


def _review(review: Record, fields: int) -> str:
    counts = (
        f'{review["observed"]} observations · {review["documented"]} documented statements · '
        f'{review["leads"]} unconfirmed leads'
    )
    conflicts = ", ".join(x.replace("_", " ") for x in review["conflicts"])
    warning = f'<p><strong>Unresolved fields</strong> · {esc(conflicts)}</p>' if conflicts else ""
    papers = "".join(
        f'<li>{esc(p["role"])} · <a href="https://doi.org/{esc(p["doi"])}">{esc(p["doi"])}</a></li>'
        for p in review["papers"]
    )
    return f"""<details><summary style="cursor:pointer">Evidence review · {review['covered']} of {fields} fields covered</summary>
    <p>{counts}</p><p>Observations come from inspection. Statements come from source records or papers.
    Several items may describe one field. Coverage includes prior entries and excludes unresolved conflicts.
    An unfilled field may be outside the scope of the study.</p>
    {f'<ul>{papers}</ul>' if papers else ''}</details>{warning}"""


def _panel(row: Record, records: dict[str, Record], fields: int, date: str) -> str:
    def link(key: str) -> str:
        return f'<a href="../{esc(_path(records[key]))}">{esc(key)}</a>'

    identifier = row["id"]
    urls = urlsplit(row["url"])
    if urls.scheme not in ("http", "https") or not urls.hostname or urls.username or urls.password:
        raise ValueError(f"Unsafe study locator for {identifier}")
    access = esc(row["access"])
    if row["embargo"]:
        access += f' · reported until {esc(row["embargo"])}'
    route = f'<a class="btn btn-primary" href="{esc(row["url"])}">Visit {esc(urls.hostname)} ↗</a>'
    if row.get("raw_count"):
        access += f' · {row["raw_count"]:,} original files · {row["raw_bytes"]:,} bytes. Conversion is separate.'
    elif row["access"] != "Open recipe":
        access += " · Check current availability and terms with the provider. No automatic download."
    if row["duplicate_of"]:
        access += " See " + link(row["duplicate_of"]) + " for the primary record."
    blocks = f' · {row["blocks"]:,} blocks' if row["blocks"] else ""
    if row["partial"]:
        blocks += " · selected material only"
    axes = ", ".join(f"{unit} ({count})" for unit, count in row["axes"].items())
    dims = row["dimensions"]

    def bounds(name: str) -> str:
        values = dims[name]
        return "–".join(f"{n:,}" for n in dict.fromkeys(values))

    shapes = ", ".join(f"{shape} ({count})" for shape, count in dims["shapes"].items())
    if dims["shape_count"] > len(dims["shapes"]):
        shapes += f' · {dims["shape_count"]} distinct shapes in total'
    details = [
        ("Modalities", ", ".join(row.get("modalities", []))),
        ("Source license", row.get("source_license")),
        ("Canonical size (bytes)", f'{row["canonical_bytes"]:,}' if row.get("canonical_bytes") else ""),
        ("Field", row["domain"]),
        ("Technique", row["technique"]),
        ("Reviewed material", row["representation"] + blocks),
        ("Observations per block", bounds("observations")),
        ("Sample IDs per block", bounds("samples")),
        ("Channels per block", bounds("channels")),
        ("Common array shapes (blocks)", shapes),
        ("Blocks with masked values", str(dims["masked_blocks"]) if dims["masked_blocks"] is not None else ""),
        ("Axis units (blocks)", axes),
        ("Signals", ", ".join(row["signals"])),
        ("Instruments", ", ".join(row["devices"])),
        ("Reference evidence", row["reference"]),
        ("Reference types", ", ".join(row["reference_kinds"])),
        ("Reference level", ", ".join(row["reference_grains"])),
    ]
    table = "".join(f"<tr><th>{esc(k)}</th><td>{esc(v)}</td></tr>" for k, v in details if v)
    related = [link(i) for i, other in records.items() if row["group"] and row["group"] == other["group"] and i != identifier]
    caution = ""
    if related:
        caution = f'<p><strong>Potential overlap</strong> · Keep together with {", ".join(related)} when evaluating models.</p>'
    if identifier in {"S0057", "S0328", "S0525"}:
        caution += "<p>Review repeated spectra across the supplied partitions before using them for evaluation.</p>"
    if identifier == "S0011":
        caution += "<p>Reserve challenge evaluation references for the evaluator.</p>"
    return f"""<section class="panel wide" id="study" style="margin-top:24px;scroll-margin-top:84px">
    <h2>Study {esc(identifier)} · {esc(date)}</h2><div class="panel-body">
    <p>{access}</p><p>{route} <a class="btn" href="../studies.html">Explore all studies</a></p>
    <pre style="overflow:auto"><code>{esc(access_command(row))}</code></pre>
    <table class="kv"><tbody>{table}</tbody></table>
    <p>These observations describe the reviewed source. Sample IDs may recur across blocks. When a recipe exists, check its card for available targets.
    A study can report reference values that are absent from its public files.</p>{caution}
    {_review(row["review"], fields)}</div></section>"""


_FILTERS = {"modality": "Modality", "access": "Access", "domain": "Field", "technique": "Technique", "reference": "Reference", "representation": "Material"}


def _hub(rows: list[Record], date: str) -> str:
    rows = [dict(row, modality=" + ".join(row.get("modalities", []))) for row in rows]
    controls = ""
    for key, label in _FILTERS.items():
        choices = sorted({v for row in rows for v in (row[key].split(" + ") if key in ("technique", "modality") else [row[key]]) if v})
        options = "".join(f"<option>{esc(v)}</option>" for v in choices)
        controls += f'<select name="{key}" aria-label="{label}"><option value="">{label} · all</option>{options}</select>'
    items = []
    for row in rows:
        meta = " ".join(f'data-{key}="{esc(row[key])}"' for key in _FILTERS)
        extra = " ".join([row["dataset"], row["url"], *row["devices"], *row["reference_kinds"]])
        items.append(f"""<tr {meta} data-search="{esc(extra)}"><td><a href="{esc(_path(row))}">
        <strong>{esc(row["id"])}</strong> · {esc(row["title"])}</a><br><small>{esc(row["domain"])}</small></td>
        <td>{esc(row["technique"])}</td><td>{esc(row["reference"])}</td><td>{esc(row["access"])}</td></tr>""")
    charts = ""
    for key, label in (("access", "Access routes"), ("reference", "Reference evidence")):
        bars = "".join(
            f'<div data-value="{esc(value)}"><span>{esc(value)}</span><meter max="{len(rows)}" value="{count}"></meter>'
            f'<b>{count}</b></div>' for value, count in Counter(r[key] for r in rows).most_common()
        )
        charts += f'<section class="panel"><h2>{label}</h2><div class="panel-body" data-chart="{key}">{bars}</div></section>'
    body = f"""{C.nav("", "studies", studies=True)}
    <main class="section section-paper" style="padding-top:96px"><div class="container">
    {C.section_head("Source review · " + esc(date), "Spectroscopy <em>studies</em>", "Search research records, including embargoes, restricted sources and specialized formats. A study may overlap another record or already have a dataset card. Counts refer to records.")}
    <form class="controls" id="filters"><input type="search" aria-label="Search studies" placeholder="ID, title, instrument, provider…">
    {controls}<button class="btn" type="reset">Clear</button></form>
    <h2 id="count" aria-live="polite">{len(rows)} records</h2>
    <div class="study-charts">{charts}</div>
    <p>Open recipes assemble original files. Original files can be downloaded separately. Other records link to the provider.
    Canonical material means a conversion was reviewed. Access and redistribution rights vary.
    Quantitative references include measurements. Other references may include classes, conditions or simulations.</p>
    <div class="panel" style="overflow:auto;margin-top:24px"><table class="data" id="studies">
    <thead><tr><th>Study</th><th>Technique</th><th>Reference</th><th>Access</th></tr></thead>
    <tbody>{''.join(items)}</tbody></table></div></div></main>{C.footer("")}"""
    return page(title="Spectroscopy studies · nirs4all-datasets", path="studies.html", rel="", body=body, scripts=_SCRIPT, active="studies")


_SCRIPT = r"""
<style>
.study-charts{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,360px),1fr));gap:18px;margin:18px 0}
[data-chart]>div{display:grid;grid-template-columns:minmax(0,1.3fr) 1fr 3em;align-items:center;font-size:.88rem;gap:8px}
[data-chart] meter{width:100%;accent-color:var(--teal-d)}
[data-chart] b{text-align:right;font-variant-numeric:tabular-nums}
#studies td:first-child{width:52%;overflow-wrap:anywhere}
#studies tr[hidden]{display:none}
#studies a:hover{text-decoration:underline}
</style>
<script>
(() => {
  const form = document.getElementById('filters');
  const choices = [...form.querySelectorAll('select')];
  const rows = [...document.querySelectorAll('#studies tbody tr')].map(tr =>
    [tr, (tr.textContent + ' ' + tr.dataset.search).toLowerCase()]);
  function update() {
    const terms = form.querySelector('input').value.toLowerCase().trim().split(/\s+/);
    const visible = [];
    for (const [tr, text] of rows) {
      tr.hidden = !terms.every(term => text.includes(term)) ||
        choices.some(s => s.value && !tr.dataset[s.name].split(' + ').includes(s.value));
      if (!tr.hidden) visible.push(tr.dataset);
    }
    const n = visible.length;
    document.getElementById('count').textContent = n + ' of ' + rows.length + ' records';
    for (const chart of document.querySelectorAll('[data-chart]')) {
      for (const bar of chart.children) {
        const count = visible.filter(row => row[chart.dataset.chart] === bar.dataset.value).length;
        const meter = bar.querySelector('meter');
        meter.max = n || 1;
        meter.value = count;
        bar.querySelector('b').textContent = count;
      }
    }
  }
  form.addEventListener('submit', event => event.preventDefault());
  form.addEventListener('input', update);
  form.addEventListener('reset', () => requestAnimationFrame(update));
  update();
})();
</script>"""


def render_studies(catalog: Catalog, out: Path) -> dict[str, str]:
    """Write the review pages and return panels for existing bank entries."""
    path = catalog.root / "catalog/studies.json"
    if not path.is_file():
        return {}
    from nirs4all_datasets.catalog import withheld_ids

    data = json.loads(path.read_text(encoding="utf-8"))
    held = withheld_ids(catalog.root)
    rows = [row for row in data["studies"] if row["dataset"] not in held]
    records = {row["id"]: row for row in rows}
    visible = {v.id for v in catalog.datasets if v.tier != "anonymized"}
    public = {v.id for v in catalog.datasets if v.tier in (PUBLIC, PUBLIC_ORIGIN) and v.has_open_retrieval}
    (out / "study").mkdir()
    (out / "studies.html").write_text(_hub(rows, data["as_of"]), encoding="utf-8")
    panels = {}
    for key, row in records.items():
        panel = _panel(row, records, data["fields"], data["as_of"])
        if row["dataset"]:
            if row["dataset"] not in visible:
                raise ValueError(f"Study {key} needs a visible dataset")
            if row["access"] == "Open recipe" and row["dataset"] not in public:
                raise ValueError(f"Study {key} needs a public recipe")
            panels[row["dataset"]] = panel
            continue
        body = f"""{C.nav("../", "studies", studies=True)}
        <main class="section section-paper" style="padding-top:96px"><div class="container">
        <h1 class="ds-title">{esc(row["title"])}</h1>{panel}</div></main>{C.footer("../")}"""
        html = page(title=f'{key} · {row["title"]}', path=_path(row), rel="../", body=body, active="studies", description=row["title"])
        (out / _path(row)).write_text(html, encoding="utf-8")
    for slug, review in data["historical"].items():
        panels[slug] = f"""<section class="panel wide" style="margin-top:24px"><h2>Source review · {esc(data["as_of"])}</h2>
        <div class="panel-body">{_review(review, data["fields"])}<a href="../studies.html">Explore studies</a></div></section>"""
    return panels
