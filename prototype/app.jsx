import React, { useEffect, useRef, useState, useMemo } from "react";
import { createRoot } from "react-dom/client";
import {
    Activity,
    ArrowDownToLine,
    ArrowRight,
    ArrowUpRight,
    BookOpen,
    Boxes,
    ChartNoAxesColumn,
    Check,
    ChevronDown,
    ChevronRight,
    CircleAlert,
    CircleHelp,
    Clipboard,
    Database,
    Download,
    ExternalLink,
    Fingerprint,
    FlaskConical,
    FolderOpen,
    GitCompareArrows,
    Grid2X2,
    Layers,
    ListFilter,
    Microscope,
    Plus,
    Search,
    SlidersHorizontal,
    Table2,
    Target,
    Waves,
    X,
    ZoomIn,
    ScanLine,
    ChartScatter,
    Info,
    ClipboardList,
    BookMarked,
} from "lucide-react";
import {
    IntervalPlot,
    CorrelationProfile,
    SpectraPlot,
    BinnedDistribution,
    PcaScatter,
    Histogram,
    Sparkline,
} from "nirs4all-ui/viz";
import { ComparisonTable } from "nirs4all-ui/components";
import { ImagePixels } from "nirs4all-ui/multimodal";
import { createPortal } from "react-dom";
import { Literature, LiteraturePreview } from "./literature.jsx";
import { correlationCount, loadComparisonDetails } from "./compare.mjs";

const $ = (id) => document.getElementById(id);
const read = async (name) => {
    const res = await fetch("data/" + encodeURIComponent(name) + ".json");
    if (!res.ok) throw new Error("Could not load catalog data · " + name);
    return res.json();
};
const num = (x, k = 3) =>
    x == null || x === ""
        ? "—"
        : typeof x === "number" || (typeof x === "string" && /^-?\d+(\.\d+)?$/.test(x))
          ? Number(x).toLocaleString(
                "en-US",
                Math.abs(x) > 0 && Math.abs(x) < 10 ** -k
                    ? { maximumSignificantDigits: 3 }
                    : { maximumFractionDigits: k },
            )
          : String(x);
const text = (k) => k.replaceAll("_", " ").replace(/^./, (c) => c.toUpperCase());
const viz = "#07867e",
    coral = "#ed8057";
const name = (r) => r.sid || r.id;
const href = (r, t = "Overview") => "#/record/" + r.id + "/" + t;
const go = (path) => (location.hash = path);
const paths = ["Overview", "Signals", "Variables", "Quality", "Design", "Results", "Literature", "Sources", "Access"];
const compact = (r) => (r.name.length > 55 ? r.name.split(" — ")[0] || r.name : r.name);
const fieldTitle = (k) => text(k.split(".").slice(1).join(" "));
const tabName = (t) => (t === "Sources" ? "Sources & notes" : t);
const nativeGuide = "https://github.com/GBeurier/nirs4all-datasets/blob/main/docs/NATIVE.md";
const projectServiceGuide = "https://github.com/GBeurier/nirs4all-datasets/blob/main/docs/PROJECT_SERVICE.md";
const inputLabels = {
    originals: "Provider files",
    standard_tables: "Verified CSV",
    canonical: "Canonical Parquet",
};
const inputSummary = (row) => row.inputs?.map((key) => inputLabels[key]).join(" · ");
const accessLabels = {
    direct: "Get & prepare",
    external: "External access",
    gated: "Gated access",
    archive: "Archived",
};
const accessColors = { direct: "teal", external: "amber", gated: "blue", archive: "gray" };
const tierLabels = { public: "Public · Open license", public_origin: "Public · Provider terms", private: "Private" };
const visibility = (r) => r.tier === "private" ? "Private" : "Public";
const redistribution = (r) => !r.tier ? "No assembled copy" : r.tier === "public" ? "Under the open license" : "No redistribution grant";
const restricted = (r) => r.tier === "private" || r.access === "Token" || r.originReview === "restricted" ||
    (r.tier === "public_origin" && r.retrievalStatus === "documented_only");
const actions = {
    Recipe: "Get & prepare",
    Files: "Original files",
    Provider: "Provider page",
    Request: "By request",
    Guestbook: "Provider form",
    Token: "Project authorization",
    Embargo: "Embargo",
    Duplicate: "Duplicate",
    Withdrawn: "Withdrawn",
};
const stateNames = {
    prior: "Previously documented",
    revisited: "Reviewed again",
    added: "Newly documented",
    candidate: "Lead only",
    not_extracted: "Unrecorded",
    not_applicable: "Not applicable",
    other_workflow: "Other workflow",
    conflict: "Conflict",
};
const stateColor = {
    prior: "teal",
    revisited: "teal",
    added: "teal",
    candidate: "amber",
    conflict: "red",
    observed: "teal",
    documented: "blue",
};
function link(value) {
    if (typeof value !== "string") return null;
    const reference = value.trim().replace(/^doi:\s*/i, "");
    if (!reference || /[\s\\\p{Cc}]/u.test(reference)) return null;
    const address = /^10\.\d+\/.+/.test(reference) ? "https://doi.org/" + reference : reference;
    if (!/^https?:\/\/[^/]/i.test(address)) return null;
    try {
        const url = new URL(address);
        if (url.username || url.password) return null;
        if ([...url.searchParams.keys()].some((key) => /^(?:api[_-]?key|(?:access[_-]?|dataverse[_-]?)?token|password|gbrecs?|x-amz-signature)$/i.test(key)))
            return null;
        return url.href;
    } catch {
        return null;
    }
}
const index = await Promise.all([read("catalog"), read("audit")]).catch(() => null);
const [rows, audit] = index || [[], { fields: {}, counts: {} }];
const published = audit.public === true;
const activeRows = rows.filter((r) => r.accessMode !== "archive");
const archivedRows = rows.filter((r) => r.accessMode === "archive");
const find = (key) => rows.find((r) => r.id === key || r.sid === key);
const grouped = (list, key) =>
    list.reduce((o, e) => {
        const k = key(e);
        (o[k] ??= []).push(e);
        return o;
    }, {});
const fields = Object.keys(audit.fields);
const totals = audit.totals,
    structured = audit.counts["Structured descriptor"];
function Tag({ color = "gray", children }) {
    return <span className={"tag " + color}>{children}</span>;
}
function Route({ row }) {
    return (
        <Tag color={accessColors[row.accessMode]}>
            <i />
            {row.accessMode === "archive"
                ? actions[row.access]
                : accessLabels[row.accessMode]}
        </Tag>
    );
}
function Notice({ children, flag = false }) {
    return (
        <div className={"notice" + (flag ? " flag" : "")}>
            {flag ? <CircleAlert /> : <Info />}
            <div>{children}</div>
        </div>
    );
}
function Panel({ title, icon: Icon, action, children, extra = "" }) {
    return (
        <section className={"panel " + extra}>
            <div className="ph">
                <h2>
                    {Icon && <Icon />}
                    {title}
                </h2>
                {action}
            </div>
            {children}
        </section>
    );
}
function Jump({ row, tab, children }) {
    return (
        <a className="jump" href={href(row, tab)}>
            {children || tab}
            <ArrowRight />
        </a>
    );
}
function KV({ pairs }) {
    return (
        <dl>
            {pairs
                .filter((k) => k[1] != null && k[1] !== "")
                .map(([k, v]) => (
                    <div key={k}>
                        <dt>{k}</dt>
                        <dd>{v}</dd>
                    </div>
                ))}
        </dl>
    );
}
function Copy({ value, children = "Copy", small = false }) {
    const [state, set] = useState(false);
    return (
        <button
            aria-label={small ? (state ? "Copied" : "Copy command") : undefined}
            title={small ? (state ? "Copied" : "Copy command") : undefined}
            className={small ? "tiny" : "btn"}
            onClick={async () => {
                try {
                    await navigator.clipboard.writeText(value);
                    set(true);
                    setTimeout(() => set(false), 1600);
                } catch {
                    window.prompt("Copy the following text", value);
                }
            }}
        >
            {state ? <Check /> : <Clipboard />}
            {!small && (state ? "Copied" : children)}
        </button>
    );
}
function Modal({ title, children, close }) {
    const el = useRef();
    useEffect(() => {
        const d = el.current;
        d.showModal();
        return () => d.close();
    }, []);
    return createPortal(
        <dialog
            ref={el}
            onCancel={close}
            onClick={(e) => {
                if (e.target === el.current) close();
            }}
        >
            <section>
                <div className="ph">
                    <h2>{title}</h2>
                    <button aria-label="Close dialog" onClick={close}>
                        <X />
                    </button>
                </div>
                {children}
            </section>
        </dialog>,
        document.body,
    );
}
function SearchBox({ value, set, placeholder }) {
    return (
        <div className="search">
            <Search />
            <input
                aria-label={placeholder}
                placeholder={placeholder}
                value={value}
                onChange={(e) => set(e.target.value)}
            />
            {value && (
                <button aria-label="Clear" onClick={() => set("")}>
                    <X />
                </button>
            )}
        </div>
    );
}
function Select({ value, set, options, label, all }) {
    return (
        <label className="select">
            <select aria-label={label} value={value} onChange={(e) => set(e.target.value)}>
                {all && <option value="">{all}</option>}
                {options.map((t) =>
                    Array.isArray(t) ? (
                        <option key={t[0]} value={t[0]}>
                            {t[1]}
                        </option>
                    ) : (
                        <option key={t}>{t}</option>
                    ),
                )}
            </select>
            <ChevronDown />
        </label>
    );
}
function Pager({ page, set, n, size }) {
    return (
        n > size && (
            <div className="pager">
                <span>
                    {num(page * size + 1)}–{num(Math.min(n, (page + 1) * size))} of {num(n)}
                </span>
                <button className="btn" disabled={!page} onClick={() => set(page - 1)}>
                    Previous
                </button>
                <button className="btn" disabled={(page + 1) * size >= n} onClick={() => set(page + 1)}>
                    Next
                </button>
            </div>
        )
    );
}
const hasCurve = (s) => s?.spectral?.curve?.median?.some(Number.isFinite);

const domainGroups = [
    ["#248252", ["Plant ecology & vegetation", "Plants and forests"]],
    ["#9a6814", ["Agriculture", "Agriculture and livestock"]],
    ["#bb531b", ["Food & beverages", "Food and beverages"]],
    ["#906039", ["Soil science"]],
    ["#0878a7", ["Water", "Water and environment"]],
    ["#6748b3", ["Chemistry", "Chemistry and biochemistry"]],
    ["#395cb5", ["Polymers & manufactured materials", "Materials and textiles", "Polymers and microplastics"]],
    ["#b33a65", ["Biomedical", "Medicine and biology", "Functional NIRS"]],
    ["#983f93", ["Pharmaceutical & forensic", "Pharmaceuticals"]],
    ["#805947", ["Geology & planetary materials", "Geology and minerals"]],
    ["#127974", ["Microbiology and bioprocessing", "Zoology"]],
    ["#53559c", ["Remote sensing", "Astrochemistry and astronomy"]],
    ["#a63e38", ["Fuels", "Cultural heritage"]],
];
const domainColors = new Map(domainGroups.flatMap(([color, domains]) => domains.map((d) => [d, color])));
const domainStyle = (r) => ({ "--domain": domainColors.get(r.domain) || "#53657d" });
const taskLabel = (r) => r.task?.split("+").map(text).join(" + ") || "—";
function Domain({ r }) {
    return (
        <span className="domain" style={domainStyle(r)}>
            {r.domain || "Unspecified"}
        </span>
    );
}
function Spark({ row: r }) {
    const [x, y] = r.preview;
    if (!x?.length || !y?.some(Number.isFinite))
        return (
            <span className="dim">
                {r.scope === "Calculated modes"
                    ? "Mode distributions"
                    : r.signalStatus === "No finite signal"
                      ? "No finite signal"
                      : r.material || "—"}
            </span>
        );
    return (
        <Sparkline
            x={x}
            y={y}
            label={"Median signal · " + r.previewSource + " · individually scaled"}
            className="spark"
        />
    );
}
const waves = [
    [260, 50, 0.0044, 0, "#0d9488"],
    [290, 38, 0.0038, 2.1, "#0891b2"],
    [230, 30, 0.0052, 4.2, "#059669"],
].map(([base, amp, freq, phase, color]) => {
    const y = (x) => base + amp * (Math.sin(freq * x + phase) + 0.2 * Math.sin(1.7 * freq * x + phase * 0.6));
    return {
        color,
        d: "M" + Array.from({ length: 401 }, (_, i) => [i * 4, y(i * 4).toFixed(2)].join(",")).join("L"),
        y,
    };
});
function HeroWaves() {
    return (
        <svg className="waves" viewBox="0 0 1600 400" preserveAspectRatio="none" aria-hidden="true">
            {waves.map(({ color, d, y }, i) => (
                <g key={color}>
                    <linearGradient id={"wave" + i} x1="0" x2="0" y1="0" y2="1">
                        <stop stopColor={color} stopOpacity=".24" />
                        <stop offset="1" stopColor={color} stopOpacity="0" />
                    </linearGradient>
                    <path d={d + "L1600,400L0,400Z"} fill={"url(#wave" + i + ")"} />
                    <path d={d} fill="none" stroke={color} strokeWidth="2" opacity=".8" />
                    {[146, 475, 862, 1205, 1410].map((x) => (
                        <circle key={x} fill={color} cx={x + i * 62} cy={y(x + i * 62)} r="4" />
                    ))}
                </g>
            ))}
        </svg>
    );
}
function Home({ update }) {
    const [bank, setBank] = useState(null);
    const [failed, fail] = useState(false);
    const kpis = bank?.kpis.map(([value, label]) => {
        if (published) {
            if (label === "total samples") return [value, "reported sample IDs"];
            if (label === "reproducible routes")
                return [num(rows.filter((r) => r.accessMode === "direct").length), "direct imports"];
        }
        return [value, label];
    });
    useEffect(() => {
        read("landing")
            .then(setBank)
            .catch(() => fail(true));
    }, []);
    const stats = useRef(null);
    return (
        <main className="home">
            <section className="intro">
                <HeroWaves />
                <div className="intro-content">
                    <span className="heroBadge">
                        <i />
                        nirs4all Datasets · Reference collection
                    </span>
                    <h1>
                        A collection of <em>spectroscopy</em> reference datasets
                    </h1>
                    <p>
                        Explore spectra, targets and instruments across NIR, MIR, Raman and hyperspectral datasets.
                        Follow the original sources and see how to access each dataset.
                    </p>
                    <div className="ctas">
                        <a className="btn primary" href="#/catalog" onClick={() => update({})}>
                            Browse the catalog <ArrowRight />
                        </a>
                        <a className="btn" href={nativeGuide} target="_blank" rel="noreferrer">
                            Use the Rust CLI <ExternalLink />
                        </a>
                    </div>
                </div>
            </section>
            <section className="paper">
                <div className="homeWrap">
                    <div className="eyebrow">The bank at a glance</div>
                    <h2>
                        What you can <em>explore</em>
                    </h2>
                    {bank && (
                        <>
                            <div className="kpis">
                                {kpis.map(([n, label]) => (
                                    <div key={label}>
                                        <b>{n}</b>
                                        {label}
                                    </div>
                                ))}
                            </div>
                            <p>
                                {num(bank.knownSamples)} datasets report distinct sample IDs.
                                {published && " Counts are summed across those datasets, which may share samples."}{" "}
                                {num(audit.counts["Observation count"])} structured datasets report observation rows,
                                which can include repeat measurements.
                            </p>
                            {bank.literature?.reported > 0 && (
                                <details className="landing-literature">
                                    <summary>Published performance on {num(bank.literature.records)} dataset pages</summary>
                                    <p>Explore paper-reported values alongside their original targets, units and evaluation protocols.</p>
                                    <ul>
                                        {bank.literature.datasets.map(({ id, name, count }) => (
                                            <li key={id}><a href={href({ id }, "Literature")}>{name}</a> · {num(count)} values</li>
                                        ))}
                                    </ul>
                                </details>
                            )}
                        </>
                    )}
                    <div className="shortcuts">
                        {Object.entries({
                            "Quantile curve": "spectral previews",
                            "Spatial image": "spatial previews",
                            "PCA scores": "PCA projections",
                            "Target histogram": "target distributions",
                            "Channel correlations": "channel correlations",
                        })
                            .filter(([feature]) => audit.counts[feature])
                            .map(([feature, label]) => (
                                <a key={feature} href="#/catalog" onClick={() => update({ feature })}>
                                    {audit.counts[feature]} with {label} <ArrowRight />
                                </a>
                            ))}
                    </div>
                    <p>
                        These links include specialized previews from the {activeRows.length - structured} active source
                        records. <a href="#/coverage">See coverage</a>
                    </p>
                    <button className="jump" onClick={() => stats.current.scrollIntoView()}>
                        Explore the charts <ChevronDown />
                    </button>
                </div>
            </section>
            <section ref={stats} className="aurora">
                <div className="homeWrap">
                    <div className="eyebrow">Collection statistics</div>
                    <h2>
                        What’s <em>inside</em> the bank
                    </h2>
                    <p>
                        These charts describe the {structured} structured datasets. Select a point in the samples ×
                        features plot to open a record.
                    </p>
                    {failed ? (
                        <Notice flag>Collection charts could not be loaded.</Notice>
                    ) : bank ? (
                        <div className="bankCharts" dangerouslySetInnerHTML={{ __html: bank.charts }} />
                    ) : (
                        <p role="status">Loading charts…</p>
                    )}
                </div>
            </section>
            <section className="paper">
                <div className="homeWrap">
                    <div className="eyebrow">Provenance & citation</div>
                    <h2>
                        From <em>source</em> to analysis
                    </h2>
                    <p>
                        This site presents analyses and links to the original providers. Open Access on a record to find
                        the applicable terms and the steps for loading data on your computer.
                    </p>
                    <a className="btn primary" href="#/catalog" onClick={() => update({ access: "direct" })}>
                        Explore direct imports <ArrowRight />
                    </a>
                </div>
            </section>
        </main>
    );
}
function ImageCredit({ r, study, compact = false }) {
    if (!published) return null;
    const source = r.imageCredit || study;
    const title = source?.title || r.name;
    const url = link(source?.url);
    return (
        <small className="imageCredit">
            {compact ? "False color" : "Processed illustration · false-color composite and single bands"}
            {" · "}
            {url ? (
                <a href={url} target="_blank" rel="noreferrer" title={title}>
                    {compact ? r.sid || "Source" : title}
                </a>
            ) : (
                title
            )}
            {" · "}
            <a href="https://creativecommons.org/licenses/by/4.0/" target="_blank" rel="noreferrer">
                CC BY 4.0
            </a>
        </small>
    );
}
function Preview({ r }) {
    if (r.image)
        return (
            <div className="sampleThumb">
                <img loading="lazy" src={r.image} alt={"False-color composite · " + r.name} />
                <span>
                    <b>False color{r.cropped ? " · crop" : ""}</b>
                    <small>{r.imageShape.join(" × ")}</small>
                </span>
            </div>
        );
    if (r.modeSummary) {
        const bins = r.modeSummary.bins;
        const max = Math.max(...bins);
        return (
            <svg
                className="modeBins"
                role="img"
                aria-label="Frequency distribution of calculated modes"
                viewBox={"0 0 " + bins.length + " 50"}
                preserveAspectRatio="none"
            >
                {bins.map((v, i) => (
                    <rect key={i} x={i} y={50 - (50 * v) / max} width=".9" height={(50 * v) / max} />
                ))}
            </svg>
        );
    }
    if (r.cubeCount)
        return (
            <div className="documentThumb">
                <Boxes />
                Cube inventory · {num(r.cubeCount)} spatial blocks
            </div>
        );
    if (!r.tier && !r.curveCount)
        return (
            <div className="documentThumb">
                <BookOpen />
                {r.material} · {r.sid}
            </div>
        );
    return <Spark row={r} />;
}
function catalogCounts(r) {
    if (r.modeSummary)
        return [
            ["Structures", r.modeSummary.structures],
            ["Modes", r.modeSummary.count],
            ["Documents", r.documents],
        ];
    if (r.tier)
        return [
            r.n != null ? ["Sample IDs", r.n] : r.productIDs ? ["Product IDs", r.productIDs] : ["Rows", r.obs],
            ["Channels", r.totalChannels],
            ["Targets", r.targetCount],
            ["Sources", r.sources],
        ];
    if (!r.sources)
        return [
            ["Documents", r.documents],
            ["Fields", r.covered],
            ["Conflicts", r.conflicts],
        ];
    const bands = r.bandCounts;
    return [
        r.productIDs ? ["Product IDs", r.productIDs] : r.cubeCount ? ["Cubes", r.cubeCount] : ["Rows", r.matrixRows],
        [r.cubeCount ? "Bands" : "Width", bands.length === 1 ? bands[0] : num(bands[0]) + "–" + num(bands.at(-1))],
        ["Ref. variables", r.referenceVariables],
        [
            r.productIDs && r.cubeCount ? "Cubes" : "Blocks",
            !r.productIDs && r.cubeCount === r.sources ? null : r.sources,
        ],
    ].filter(([, n]) => n != null);
}
const Entry = React.memo(function Entry({ r, selected, full, toggle, table }) {
    const counts = catalogCounts(r);
    const device = r.instrument || r.reportedDevices.join(" · ");
    const deviceLabel = r.instrument ? device : device && "Reported · " + device;
    const spatial = r.modalities.includes("hyperspectral");
    const picker = <CompareButton r={r} selected={selected} full={full} toggle={toggle} icon />;
    const title = (
        <a id={"entry-" + r.id} href={href(r)} className="rowname" title={r.name}>
            {r.name}
        </a>
    );
    const technique = spatial
        ? "HSI · " + r.technique
        : r.modeSummary
          ? "Modes · " + r.technique
          : r.technique === "other"
            ? "Unclassified"
            : r.technique;
    const route = (
        <a href={href(r, "Access")} className="route">
            <Route row={r} />
        </a>
    );
    const signals = r.signalTypes?.join(", ");
    const license = r.originLicense || (r.tier === "public" ? r.catalogLicense : null);
    if (table)
        return (
            <tr style={domainStyle(r)}>
                <td>
                    {title}
                    <small>{name(r)}</small>
                </td>
                <td>
                    <Domain r={r} />
                </td>
                <td>
                    {technique}
                    <small>{signals}</small>
                </td>
                <td>
                    <Preview r={r} />
                    {r.image && <ImageCredit r={r} compact />}
                </td>
                {!r.tier && !r.sources ? (
                    <td colSpan={4}>
                        <div className="noticeCounts">
                            {counts.map(([key, value]) => (
                                <span key={key}>
                                    {num(value)} {key.toLowerCase()}
                                </span>
                            ))}
                        </div>
                    </td>
                ) : (
                    <>
                        <td className="count">
                            {num(counts[0][1])}
                            <small>{counts[0][0]}</small>
                        </td>
                        <td className="count">
                            {num(counts[1][1])}
                            {!r.tier && <small>{counts[1][0]}</small>}
                        </td>
                        <td className="count">
                            {num(r.targetCount ?? r.referenceVariables)}
                            {r.targetCount == null && r.referenceVariables && <small>Ref. variables</small>}
                        </td>
                        <td className="count">{num(r.sources)}</td>
                    </>
                )}
                <td>
                    {taskLabel(r)}
                    <small>{r.features.includes("Supplied split") ? "Native split" : ""}</small>
                </td>
                <td>
                    <span className="instrumentCell" title={deviceLabel}>
                        {deviceLabel || "—"}
                    </span>
                </td>
                <td>{r.lo != null && r.hi != null ? num(r.lo) + " – " + num(r.hi) + " " + r.unit : "—"}</td>
                <td>
                    {route}
                    <small>{tierLabels[r.tier] || "Public · Source only"}</small>
                    {r.inputs && <small>{inputSummary(r)}</small>}
                    <small>{license}</small>
                </td>
                <td>{picker}</td>
            </tr>
        );
    return (
        <article className="bankCard" style={domainStyle(r)}>
            <div className="cardTop">
                <Domain r={r} />
                {picker}
            </div>
            {title}
            <div className="cardMeta">
                <b>{technique}</b>
                {r.sid && <code>{r.sid}</code>}
                <span title={deviceLabel}>{deviceLabel || signals || (r.tier ? r.collection : r.material)}</span>
            </div>
            <div className={"cardPlot" + (r.image ? " hasImage" : "")}>
                <Preview r={r} />
            </div>
            {r.image && <ImageCredit r={r} compact />}
            <dl>
                {counts.map(([k, v]) => (
                    <div key={k}>
                        <dt>{k}</dt>
                        <dd>{num(v)}</dd>
                    </div>
                ))}
            </dl>
            <div className="cardTask">
                {r.task && <span>{taskLabel(r)}</span>}
                {r.declaredChannels != null && r.declaredChannels !== r.totalChannels && (
                    <span>{num(r.declaredChannels)} declared</span>
                )}
                {r.inputs && <span title="Accepted input">{inputSummary(r)}</span>}
                {r.modeSummary && <span>Frequency distribution</span>}
                {r.image && <span>Band explorer</span>}
                {!r.tier && !r.sources && !r.modeSummary && <span>Source record</span>}
                {r.features.includes("Supplied split") && <span>Native split</span>}
                {r.pcaCount > 0 && <span>PCA</span>}
                {r.correlationCount > 0 && <span>X–Y</span>}
            </div>
            <small className="fine">{tierLabels[r.tier] || "Public · Source only"}</small>
            <div className="cardBottom">
                {route}
                <small>{license}</small>
                <ArrowUpRight />
            </div>
        </article>
    );
});
function CompareButton({ r, compare, toggle, icon, selected = compare?.includes(r.id), full = compare?.length >= 4 }) {
    return (
        <button
            title={selected ? "Remove from comparison" : "Compare up to four entries"}
            className={(icon ? "pick" : "btn") + (selected ? " chosen" : "")}
            aria-label={"Compare " + r.name}
            aria-pressed={selected}
            disabled={!selected && full}
            onClick={() => toggle(r.id)}
        >
            {selected ? <Check /> : icon ? <Plus /> : <GitCompareArrows />}
            {icon ? null : selected ? "Added" : "Compare"}
        </button>
    );
}
function exportSelection(list) {
    const fields = [
        "id",
        "sid",
        "name",
        "domain",
        "task",
        "signalTypes",
        "totalChannels",
        "declaredChannels",
        "instrument",
        "material",
        "technique",
        "n",
        "obs",
        "matrixRows",
        "productIDs",
        "cubeCount",
        "bandCounts",
        "referenceVariables",
        "reportedDevices",
        "imageSource",
        "targetCount",
        "sources",
        "signalStatus",
        "curveCount",
        "pcaCount",
        "histogramCount",
        "correlationCount",
        "accessMode",
        "access",
        "inputs",
        "localRecipe",
        "recipeVersion",
        "originLicense",
        "originReview",
        "tier",
        "scope",
        "covered",
        "conflicts",
        "conflictFields",
        "reviewUrl",
    ];
    const quote = (v) => {
        const raw = String(v ?? "");
        const guarded = /^\s*[=+@-]/.test(raw) ? "'" + raw : raw;
        return '"' + guarded.replaceAll('"', '""') + '"';
    };
    const lines = [
        fields.join(","),
        ...list.map((row) => {
            const reviewUrl = new URL(row.conflicts ? href(row, "Sources") + "/conflict" : href(row), location.href);
            const item = { ...row, reviewUrl, conflictFields: row.conflictFields.join(" | ") };
            return fields.map((k) => quote(item[k])).join(",");
        }),
    ];
    const a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([lines.join("\r\n")], { type: "text/csv;charset=utf-8" }));
    a.download = "catalog-selection.csv";
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}
function Catalog({ compare, toggle, query, update, returnTo }) {
    const {
        q = "",
        material = "",
        local = "",
        input = "",
        access = "",
        domain = "",
        tech = "",
        feature = "",
        signals = "",
        license = "",
        rights = "",
        sort = "Analyses",
        layout = "cards",
        task = "",
        signal = "",
        tier = "",
    } = query;
    const [mobile, setMobile] = useState(false);
    const [scrolled, setScrolled] = useState(false);
    React.useLayoutEffect(() => {
        const previous = returnTo.current;
        returnTo.current = null;
        if (previous && previous.query === query) {
            const entry = document.getElementById("entry-" + previous.id);
            entry?.scrollIntoView({ block: "center" });
            entry?.focus({ preventScroll: true });
        }
        const check = () => setScrolled(window.scrollY > 800);
        check();
        window.addEventListener("scroll", check, { passive: true });
        return () => window.removeEventListener("scroll", check);
    }, []);
    function remember(e) {
        const link = e.target.closest('a[href^="#/record/"]');
        if (link) returnTo.current = { query, id: link.getAttribute("href").split("/")[2] };
    }
    const chips = [
        ["Quantile curve", "Spectra"],
        ...(audit.counts["Spatial image"] ? [["Spatial image", "Images"]] : []),
        ["PCA scores", "PCA"],
        ["At least one target", "Targets"],
        ["Supplied split", "Native split"],
        ...(audit.counts["Postharvest tasks"] ? [["Postharvest tasks", "Evaluations"]] : []),
        ["Documentary conflict", "Conflicts"],
    ];
    const set = (k, v) => update({ ...query, [k]: v });
    const options = (key) =>
        [
            ...new Set(
                activeRows
                    .flatMap((r) =>
                        key === "tech" ? [...r.modalities, ...(r.technique || "").split(" + ")] : [r[key]],
                    )
                    .filter(Boolean),
            ),
        ].sort();
    const filtered = useMemo(() => {
        const words = q.toLowerCase().trim().split(/\s+/);
        const hits = activeRows.filter(
            (r) =>
                (!local || r.local === local) &&
                (!input || r.inputs?.includes(input)) &&
                (!material || r.material === material) &&
                (!domain || domain === r.domain) &&
                (!tier || tier === r.tier) &&
                (!task || (r.task || "").split("+").includes(task)) &&
                (!signal || r.signalTypes.includes(signal)) &&
                (!feature || r.features.includes(feature)) &&
                (!signals || r.signalStatus === signals) &&
                (!license || r.originLicense === license) &&
                (!rights || r.originReview === rights) &&
                (!tech || r.modalities.includes(tech) || r.technique?.split(" + ").includes(tech)) &&
                words.every((w) =>
                    [
                        r.id,
                        r.sid,
                        r.name,
                        r.domain,
                        r.technique,
                        r.targets,
                        r.search,
                        accessLabels[r.accessMode],
                        actions[r.access],
                        tierLabels[r.tier] || "Public · Source only",
                        r.originLicense,
                        r.instrument,
                        r.reportedDevices,
                        r.task,
                        r.signalTypes,
                        r.collection,
                        ...r.modalities,
                    ]
                        .join(" ")
                        .toLowerCase()
                        .includes(w),
                ),
        );
        const rank = (r) =>
            ["Quantile curve", "Target histogram", "PCA scores", "Channel correlations", "Postharvest tasks"].filter(
                (k) => r.features.includes(k),
            ).length;
        return hits.sort(
            (a, b) =>
                (sort === "Analyses"
                    ? rank(b) - rank(a)
                    : sort === "Rows"
                      ? (b.obs ?? b.matrixRows ?? -1) - (a.obs ?? a.matrixRows ?? -1)
                      : sort === "Samples"
                        ? (b.n ?? -1) - (a.n ?? -1)
                        : sort === "Channels"
                          ? (b.totalChannels ?? -1) - (a.totalChannels ?? -1)
                          : sort === "Targets"
                            ? (b.targetCount ?? -1) - (a.targetCount ?? -1)
                            : sort === "Sources"
                              ? (b.sources ?? -1) - (a.sources ?? -1)
                              : 0) || a.name.localeCompare(b.name),
        );
    }, [q, local, input, material, domain, feature, signals, license, rights, tech, sort, task, signal, tier]);
    const list = access ? filtered.filter((r) => r.accessMode === access) : filtered;
    const table = layout === "table";
    const entries = list.map((r) => (
        <Entry
            key={r.id}
            r={r}
            table={table}
            selected={compare.includes(r.id)}
            full={compare.length >= 4}
            toggle={toggle}
        />
    ));
    const counts = grouped(filtered, (r) => r.accessMode);
    return (
        <main className="catalog">
            <div className="catalogtop">
                <div>
                    <div className="eyebrow">
                        <Database /> REFERENCE COLLECTION
                    </div>
                    <h1>
                        The <em>catalog</em>
                    </h1>
                    <p>
                        Explore {num(activeRows.length)} active records.{" "}
                        <a className="link" href="#/archive">
                            View {archivedRows.length} archived notices
                        </a>
                    </p>
                </div>
                <a className="studybox" href="#/coverage">
                    <span>
                        <strong>{structured}</strong> structured datasets
                        <br />
                        <strong>{activeRows.length - structured}</strong> source records
                    </span>
                    <ArrowUpRight />
                </a>
            </div>
            <div className="findline">
                <SearchBox
                    value={q}
                    set={(v) => set("q", v)}
                    placeholder="Search by dataset, ID, analyte, instrument or DOI"
                />
                <button className="btn mobile" onClick={() => setMobile(!mobile)}>
                    <ListFilter />
                    Filters
                </button>
                <div className="chipline">
                    {chips.map(([k, t]) => (
                        <button
                            key={k}
                            className={feature === k ? "on" : ""}
                            aria-pressed={feature === k}
                            onClick={() => set("feature", feature === k ? "" : k)}
                        >
                            {t}
                        </button>
                    ))}
                </div>
            </div>
            <div className="browse">
                <aside className={mobile ? "show" : ""}>
                    <div className="ph">
                        <h3>
                            <SlidersHorizontal />
                            Filters
                        </h3>
                        <button className="link" onClick={() => update({ layout })}>
                            Reset
                        </button>
                    </div>
                    <h4>Application domain</h4>
                    <Select
                        label="Domain"
                        options={options("domain")}
                        all="All domains"
                        value={domain}
                        set={(v) => set("domain", v)}
                    />
                    <h4>Technique or modality</h4>
                    <Select
                        label="Technique"
                        options={options("tech")}
                        all="All techniques"
                        value={tech}
                        set={(v) => set("tech", v)}
                    />
                    <h4>Task</h4>
                    <Select
                        label="Task"
                        options={["classification", "regression"].map((k) => [k, text(k)])}
                        all="All tasks"
                        value={task}
                        set={(v) => set("task", v)}
                    />
                    <h4>Declared signal</h4>
                    <Select
                        label="Declared signal"
                        options={[...new Set(activeRows.flatMap((r) => r.signalTypes))].sort()}
                        all="All signals"
                        value={signal}
                        set={(v) => set("signal", v)}
                    />
                    <h4>Data access</h4>
                    {["", "direct", "external", "gated"].map((k) => (
                        <button
                            className={"radio " + (access === k ? "selected" : "")}
                            key={k}
                            aria-pressed={access === k}
                            onClick={() => set("access", k)}
                        >
                            <i />
                            {k ? accessLabels[k] : "All records"}
                            <small>{num(k ? counts[k]?.length || 0 : filtered.length)}</small>
                        </button>
                    ))}
                    <p className="fine">
                        {access === "gated"
                            ? "A form, access request, usage restriction or project authorization applies."
                            : access === "external"
                              ? "Follow the provider instructions. Some records offer original files only."
                              : "Open a record’s Access tab to see which originals and preparation steps are supported."}
                    </p>
                    <h4>Record type</h4>
                    <Select
                        label="Record type"
                        options={options("material")}
                        all="All record types"
                        value={material}
                        set={(v) => set("material", v)}
                    />
                    <h4>Dataset rights</h4>
                    <Select
                        label="Dataset rights"
                        options={options("tier").map((key) => [key, tierLabels[key]])}
                        all="All rights"
                        value={tier}
                        set={(v) => set("tier", v)}
                    />
                    <h4>Accepted input</h4>
                    <Select label="Accepted input" options={Object.entries(inputLabels)}
                        all="All file types" value={input} set={(v) => set("input", v)} />
                    <h4>Spectral curves</h4>
                    <Select
                        label="Spectral curves"
                        options={options("signalStatus")}
                        all="Any curve coverage"
                        value={signals}
                        set={(v) => set("signals", v)}
                    />
                    <h4>Reported source license</h4>
                    <Select
                        label="Source license"
                        options={options("originLicense")}
                        all="All licenses"
                        value={license}
                        set={(v) => set("license", v)}
                    />
                    <h4>Source rights review · draft</h4>
                    <Select
                        label="Source rights review"
                        options={options("originReview").map((k) => [k, text(k)])}
                        all="All review categories"
                        value={rights}
                        set={(v) => set("rights", v)}
                    />
                    <h4>Available information</h4>
                    <Select
                        label="Coverage"
                        options={Object.keys(audit.counts)}
                        all="Any coverage"
                        value={feature}
                        set={(v) => set("feature", v)}
                    />
                    {audit.inventory && (
                        <>
                            <h4>Local inventory</h4>
                            <Select
                                label="Local inventory"
                                options={options("local")}
                                all="All local states"
                                value={local}
                                set={(v) => set("local", v)}
                            />
                        </>
                    )}
                    <p className="fine">
                        Public records can require an access step. Provider terms give no redistribution grant for an assembled copy.
                    </p>
                </aside>
                <div className="results" onClickCapture={remember}>
                    {scrolled && (
                        <button className="toTop btn" onClick={() => window.scrollTo(0, 0)}>
                            Back to filters ↑
                        </button>
                    )}
                    <div className="ph">
                        <strong aria-live="polite">{num(list.length)} records</strong>
                        <div className="switch" aria-label="View" role="group">
                            <button aria-pressed={!table} onClick={() => set("layout", "cards")}>
                                <Grid2X2 /> Cards
                            </button>
                            <button aria-pressed={table} onClick={() => set("layout", "table")}>
                                <Table2 /> Table
                            </button>
                        </div>
                        <button className="csv" disabled={!list.length} onClick={() => exportSelection(list)}>
                            <Download />
                            CSV
                        </button>
                        <Select
                            label="Sort by"
                            value={sort}
                            options={[
                                ["Analyses", "Most analysis types"],
                                ["Name", "Name A–Z"],
                                ["Samples", "Most sample IDs"],
                                ["Rows", "Most rows"],
                                ["Sources", "Most sources"],
                                ["Targets", "Most targets"],
                                ["Channels", "Most channels"],
                            ]}
                            set={(v) => set("sort", v)}
                        />
                    </div>
                    <p className="listHint">
                        Colors show application domains. Sample IDs count distinct identifiers. Rows include repeated
                        measurements across sources. Spectral medians use independent scales.
                    </p>
                    {!list.length ? (
                        <div className="empty panel">
                            <h2>No records match these filters</h2>
                            <button className="btn" onClick={() => update({ layout })}>
                                Clear filters
                            </button>
                        </div>
                    ) : table ? (
                        <div className="catalogGrid" role="region" aria-label="Catalog table" tabIndex={0}>
                            <table>
                                <thead>
                                    <tr>
                                        {[
                                            "Dataset",
                                            "Application domain",
                                            "Technique / signal",
                                            "Preview",
                                            "Size",
                                            "Channels",
                                            "Targets",
                                            "Sources / blocks",
                                            "Task",
                                            "Instrument¹",
                                            "Axis¹",
                                            "Access / license",
                                            "Compare",
                                        ].map((k) => (
                                            <th key={k}>{k}</th>
                                        ))}
                                    </tr>
                                </thead>
                                <tbody>{entries}</tbody>
                            </table>
                        </div>
                    ) : (
                        <div className="cardGrid">{entries}</div>
                    )}
                    <p className="fine">
                        {table &&
                            "¹ Instrument and axis refer to the spectral summary. Reported models come from source documentation. "}
                        A dash indicates missing information. Channels are totaled across structured sources. Bands and
                        widths report the per-block range. Reference variables may require a separate join.
                    </p>
                </div>
            </div>
        </main>
    );
}
function Compare({ compare, toggle, clear }) {
    const [details, setDetails] = useState({});
    const [attempt, retry] = useState(0);
    const [choices, choose] = useState({});
    const [differences, showDifferences] = useState(false);
    const [q, setQ] = useState("");
    useEffect(() => {
        let live = true;
        loadComparisonDetails(compare, details, read, (id, value) => {
            if (live) setDetails((old) => ({ ...old, [id]: value }));
        });
        return () => {
            live = false;
        };
    }, [compare, attempt]);
    const selected = compare.map((id) => {
        const r = find(id),
            d = details[id],
            sources = d?.card?.sources || d?.visualSources || [];
        const s =
            sources.find((x) => x.source_id === choices[id]) ||
            sources.find((x) => x.source_id === r.imageSource) ||
            sources.find(hasCurve) ||
            sources[0];
        return { r, d, s, sources };
    });
    function property(label, value, render, bar = false) {
        const values = selected.map(value);
        if (!render && values.every((v) => v == null)) return null;
        if (differences && selected.length > 1 && values.every((v) => v === values[0])) return null;
        return {
            id: label,
            label,
            cells: Object.fromEntries(
                selected.map((item, i) => [
                    item.r.id,
                    {
                        content: render ? render(item, values[i]) : bar ? num(values[i]) : values[i],
                        amount: bar ? values[i] : null,
                    },
                ]),
            ),
        };
    }
    const sections = [
        {
            id: "signal",
            title: "Selected source",
            rows: [
                {
                    id: "source",
                    label: "Source",
                    cells: Object.fromEntries(
                        selected.map(({ r, d, s, sources }) => [
                            r.id,
                            {
                                content: !d ? (
                                    "Loading…"
                                ) : d.error ? (
                                    <span>
                                        Unavailable ·{" "}
                                        <button
                                            className="link"
                                            aria-label={"Retry loading " + r.name}
                                            onClick={() => {
                                                setDetails((old) => ({ ...old, [r.id]: null }));
                                                retry((n) => n + 1);
                                            }}
                                        >
                                            Retry
                                        </button>
                                    </span>
                                ) : !s ? (
                                    "—"
                                ) : sources.length > 1 ? (
                                    <Select
                                        label={"Source for " + r.name}
                                        value={s.source_id}
                                        options={sources.map((x) => [
                                            x.source_id,
                                            [x.source_id, x.instrument_name || x.name].filter(Boolean).join(" · "),
                                        ])}
                                        set={(v) => choose({ ...choices, [r.id]: v })}
                                    />
                                ) : (
                                    s.source_id
                                ),
                            },
                        ]),
                    ),
                },
                {
                    id: "signal",
                    label: "Preview · independent scales",
                    cells: Object.fromEntries(
                        selected.map(({ r, d, s }) => [
                            r.id,
                            {
                                content: d?.images?.[s?.source_id] ? (
                                    <>
                                        <img
                                            className="compareScene"
                                            src={d.images[s.source_id].composite}
                                            alt={"False color · " + s.source_id}
                                        />
                                        <ImageCredit r={r} study={d.study} compact />
                                    </>
                                ) : r.modeSummary ? (
                                    <Preview r={r} />
                                ) : hasCurve(s) ? (
                                    <div style={domainStyle(r)}>
                                        <Spark
                                            row={{
                                                ...r,
                                                previewSource: s.source_id,
                                                preview: [s.spectral.curve.axis, s.spectral.curve.median],
                                            }}
                                        />
                                        {s.spectral.curve.relative && <small>Relative</small>}
                                    </div>
                                ) : (
                                    "—"
                                ),
                            },
                        ]),
                    ),
                },
                property("Instrument", ({ s }) => s?.instrument_name || null),
                property("Reported models", ({ r }) => r.reportedDevices.join(" · ") || null),
                property("Axis bounds", ({ s }) =>
                    s?.axis_min != null && s.axis_max != null
                        ? num(s.axis_min) + " – " + num(s.axis_max) + " " + s.axis_unit
                        : null,
                ),
                property("Channels", ({ s }) => s?.n_variables, null, true),
                property("Rows or preview units", ({ s }) =>
                    s ? num(s.n_observations) + " " + (s.previewUnit || "rows") : null,
                ),
                property("PC1 + PC2 variance", ({ s }) => {
                    const v = s?.spectral?.score_plot?.explained_variance_ratio;
                    return v?.length >= 2 ? num(100 * (v[0] + v[1]), 1) + "%" : null;
                }),
                property(
                    "Correlation profiles",
                    ({ s }) => correlationCount(s),
                    ({ d }, count) => (!d ? "Loading…" : d.error ? "Unavailable" : num(count)),
                    true,
                ),
            ],
        },
        {
            id: "design",
            title: "Dataset & experimental design",
            rows: [
                property(
                    "Domain",
                    ({ r }) => r.domain,
                    ({ r }) => <Domain r={r} />,
                ),
                property("Technique", ({ r }) => r.technique),
                property("Task", ({ r }) => taskLabel(r)),
                property("Sample IDs", ({ r }) => r.n, null, true),
                property("Matched product IDs", ({ r }) => r.productIDs, null, true),
                property("Cubes", ({ r }) => r.cubeCount, null, true),
                property("Matrix rows", ({ r }) => r.matrixRows, null, true),
                property("Structures", ({ r }) => r.modeSummary?.structures, null, true),
                property("Calculated modes", ({ r }) => r.modeSummary?.count, null, true),
                property("Observations", ({ r }) => r.obs, null, true),
                property("Sources / blocks", ({ r }) => r.sources, null, true),
                property("Total channels", ({ r }) => r.totalChannels, null, true),
                property("Reference variables", ({ r }) => r.referenceVariables, null, true),
                property("Target count", ({ r }) => r.targetCount, null, true),
                property(
                    "Declared targets",
                    ({ r }) => r.targets?.join(", ") || (r.targetCount === 0 ? "None" : "—"),
                    ({ r }, v) =>
                        r.targets?.length > 5 ? (
                            <details>
                                <summary>All {r.targetCount} targets</summary>
                                {v}
                            </details>
                        ) : (
                            v
                        ),
                ),
                property("Native split", ({ r }) =>
                    r.features.includes("Supplied split") ? "Supplied" : "Unconfirmed",
                ),
                property("Precaution group", ({ r }) => r.group),
            ],
        },
        {
            id: "access",
            title: "Availability & provenance",
            rows: [
                property(
                    "Access",
                    ({ r }) => r.accessMode,
                    ({ r }) => (
                        <a href={href(r, "Access")}>
                            <Route row={r} />
                        </a>
                    ),
                ),
                property("Accepted input", ({ r }) => inputSummary(r)),
                property("Acquisition", ({ r }) => actions[r.access]),
                property("Reported source license", ({ r }) => r.originLicense),
                property("Visibility", ({ r }) => visibility(r)),
                property("Assembled copy", ({ r }) => redistribution(r)),
                property("Local inventory", ({ r }) => r.local),
                property("Review scope", ({ r }) => r.scope || r.material),
                property("Documented fields", ({ r }) => r.covered, null, true),
                property(
                    "Conflicts",
                    ({ r }) => r.conflicts,
                    ({ r }) =>
                        r.conflicts ? <a href={href(r, "Sources") + "/conflict"}>{r.conflicts} · Review</a> : "0",
                ),
            ],
        },
    ].map((group) => ({ ...group, rows: group.rows.filter(Boolean) }));
    const matches = activeRows
        .filter(
            (r) =>
                !compare.includes(r.id) &&
                [r.name, r.sid, r.id, r.domain].join(" ").toLowerCase().includes(q.trim().toLowerCase()),
        )
        .slice(0, 6);
    return (
        <main className="comparison">
            <div className="eyebrow">
                <GitCompareArrows /> Compare · {compare.length} of 4
            </div>
            <h1>
                Compare <em>datasets</em>
            </h1>
            <p>
                Choose a source in each column. Bars compare counts within a row. Check units, sampling grids and shared
                populations before combining data.
            </p>
            <div className="compareTools">
                {compare.length < 4 && (
                    <div className="addRecord">
                        <SearchBox value={q} set={setQ} placeholder="Add a dataset by name or ID" />
                        {q.trim() && (
                            <div className="suggestions">
                                {matches.map((r) => (
                                    <button
                                        key={r.id}
                                        onClick={() => {
                                            toggle(r.id);
                                            setQ("");
                                        }}
                                    >
                                        <Plus />
                                        {r.name}
                                    </button>
                                ))}
                                {!matches.length && <p>No matching records</p>}
                            </div>
                        )}
                    </div>
                )}
                <a className="btn" href="#/catalog">
                    <Grid2X2 />
                    Catalog
                </a>
                {compare.length > 1 && (
                    <label>
                        <input
                            type="checkbox"
                            checked={differences}
                            onChange={(e) => showDifferences(e.target.checked)}
                        />{" "}
                        Differences only
                    </label>
                )}
                {!!compare.length && (
                    <button
                        className="link"
                        onClick={() => {
                            clear();
                            showDifferences(false);
                        }}
                    >
                        Clear comparison
                    </button>
                )}
            </div>
            {!selected.length ? (
                <div className="empty panel">
                    <h2>Start with a dataset</h2>
                    <p>Search above or select up to four records in the catalog.</p>
                </div>
            ) : (
                <ComparisonTable
                    caption="Dataset comparison"
                    corner="Property"
                    className="compareGrid"
                    sections={sections}
                    items={selected.map(({ r }) => ({
                        id: r.id,
                        header: (
                            <div style={domainStyle(r)}>
                                <button className="tiny" onClick={() => toggle(r.id)} aria-label={"Remove " + r.name}>
                                    <X />
                                </button>
                                <small>{name(r)}</small>
                                <a className="compareName" href={href(r)} title={r.name}>
                                    {r.name}
                                </a>
                            </div>
                        ),
                    }))}
                />
            )}
        </main>
    );
}
function Branch({ title, value }) {
    const [show, set] = useState(false);
    return (
        <details onToggle={(e) => set(e.currentTarget.open)}>
            <summary>{title}</summary>
            {show && <Tree data={value} />}
        </details>
    );
}
function Tree({ data }) {
    if (data == null) return <span className="dim">Not recorded</span>;
    if (typeof data !== "object") return <span className="val">{String(data)}</span>;
    const pairs = Object.entries(data);
    if (!pairs.length) return <span className="dim">Empty</span>;
    if (Array.isArray(data) && data.length > 60)
        return (
            <div>
                {Array.from({ length: Math.ceil(data.length / 60) }, (_, i) => (
                    <Branch
                        key={i}
                        title={"Items " + (i * 60 + 1) + "–" + Math.min(data.length, (i + 1) * 60)}
                        value={Object.fromEntries(data.slice(i * 60, i * 60 + 60).map((v, j) => [i * 60 + j + 1, v]))}
                    />
                ))}
            </div>
        );
    return (
        <div className="tree">
            {pairs.map(([k, v]) =>
                v && typeof v === "object" ? (
                    <Branch key={k} title={text(k) + " · " + Object.keys(v).length} value={v} />
                ) : (
                    <div key={k} className="pair">
                        <span>{text(k)}</span>
                        <Tree data={v} />
                    </div>
                ),
            )}
        </div>
    );
}
function Disclosure({ title, data, children, open = false }) {
    const [show, set] = useState(open);
    return (
        <details className="disclosure" open={show} onToggle={(e) => set(e.currentTarget.open)}>
            <summary>{title}</summary>
            {show && <div>{children ?? <Tree data={data} />}</div>}
        </details>
    );
}
function Stats({ list }) {
    return (
        <div className="stats">
            {list.map(([Icon, k, v, s]) => (
                <div key={k}>
                    <div className="stat-label">
                        <Icon />
                        {k}
                    </div>
                    <b>{v}</b>
                    <small>{s}</small>
                </div>
            ))}
        </div>
    );
}
function Curve({ source, declared, expanded = false }) {
    const sp = source.spectral,
        c = sp.curve;
    const flatMedian = new Set(c.median.filter(Number.isFinite)).size === 1;
    const [measure, setMeasure] = useState(flatMedian && c.mean ? "mean" : "median"),
        [requestedBand, setBand] = useState("90"),
        [at, setAt] = useState(null);
    const [wide, setWide] = useState(false);
    const descending = c.axis[0] > c.axis.at(-1);
    const unit = c.nativeAxis ? "index" : source.axis_unit,
        xLabel =
            unit === "nm"
                ? "Wavelength (nm)"
                : unit === "cm-1"
                  ? "Wavenumber (cm⁻¹)"
                  : unit === "index"
                    ? "Channel index"
                    : "Axis · " + unit;
    const signal =
        declared?.signal_type && !["auto", "unknown"].includes(declared.signal_type)
            ? declared.signal_type
            : source.signal_type;
    const yLabel = c.relative ? "Relative signal (0–100)" : signal && signal !== "unknown" ? text(signal) : "Signal";
    const width = expanded ? 1000 : 700,
        height = expanded ? 305 : 206;
    const band = requestedBand === "90" && !(c.q05 && c.q95) ? "50" : requestedBand;
    const range = band === "90" ? ["q05", "q95"] : ["q25", "q75"];
    const lower = c[range[0]],
        upper = c[range[1]];
    const single = source.n_observations === 1;
    const validBand = !single && band !== "off" && lower && upper;
    const statistic = single ? "Single observation" : text(measure);
    const left = 64,
        right = 24,
        lo = Math.min(...c.axis),
        hi = Math.max(...c.axis);
    function track(e) {
        const box = e.currentTarget.getBoundingClientRect();
        const x = (((width * (e.clientX - box.left)) / box.width - left) / (width - left - right)) * (hi - lo) + lo;
        setAt(c.axis.reduce((n, a, i) => (Math.abs(a - x) < Math.abs(c.axis[n] - x) ? i : n), 0));
    }
    const pct = at == null ? 0 : (100 * (left + ((width - left - right) * (c.axis[at] - lo)) / (hi - lo || 1))) / width;
    return (
        <>
            <div className="controls">
                {!single && !c.relative && (
                    <>
                        <div className="switch">
                            {["median", "mean"]
                                .filter((k) => c[k])
                                .map((k) => (
                                    <button key={k} aria-pressed={measure === k} onClick={() => setMeasure(k)}>
                                        {text(k)}
                                    </button>
                                ))}
                        </div>
                        <Select
                            label="Envelope"
                            value={band}
                            options={[
                                ...(c.q05 && c.q95 ? [["90", "5–95% range"]] : []),
                                ["50", "25–75% range"],
                                ["off", "Line only"],
                            ]}
                            set={setBand}
                        />
                    </>
                )}
                {!expanded && (
                    <button
                        className="tiny"
                        title="Expand signal"
                        aria-label="Expand signal"
                        onClick={() => setWide(true)}
                    >
                        <ZoomIn />
                    </button>
                )}
            </div>
            <div
                className="plot"
                onPointerMove={track}
                onPointerLeave={() => setAt(null)}
                role="slider"
                aria-label="Inspect a displayed channel using the arrow keys"
                aria-valuetext={num(c.axis[at ?? 0]) + " " + unit + " · " + num(c[measure][at ?? 0], 5)}
                aria-valuemin={0}
                aria-valuemax={c.axis.length - 1}
                aria-valuenow={descending ? c.axis.length - 1 - (at ?? 0) : (at ?? 0)}
                tabIndex={0}
                onBlur={() => setAt(null)}
                onKeyDown={(e) => {
                    if (["ArrowLeft", "ArrowRight"].includes(e.key))
                        setAt(
                            Math.max(
                                0,
                                Math.min(
                                    c.axis.length - 1,
                                    (at ?? 0) + (e.key === "ArrowLeft" ? -1 : 1) * (descending ? -1 : 1),
                                ),
                            ),
                        );
                }}
            >
                <SpectraPlot
                    wavelengths={c.axis}
                    series={[{ id: measure, label: statistic, values: c[measure], color: viz, opacity: 1 }]}
                    bands={
                        validBand
                            ? [
                                  {
                                      lower,
                                      upper,
                                      color: "#14b8a6",
                                      opacity: 0.22,
                                      label: band === "90" ? "5th to 95th percentiles" : "Interquartile range",
                                  },
                              ]
                            : []
                    }
                    xLabel={xLabel}
                    yLabel={yLabel}
                    width={width}
                    height={height}
                    padding={{ left, right, top: 15, bottom: 44 }}
                    title={statistic + " " + yLabel}
                />
                {at != null && (
                    <div className="cross" style={{ left: pct + "%" }}>
                        <div className={"tip " + (pct > 58 ? "flip" : "")}>
                            <b>
                                {num(c.axis[at])} {unit}
                                {c.nativeAxis && " · " + num(c.nativeAxis[at], 3) + " " + source.axis_unit}
                            </b>
                            <br />
                            {statistic} · {num(c[measure][at], 5)}
                            {validBand && lower[at] != null && upper[at] != null && (
                                <>
                                    <br />
                                    Range · {num(lower[at], 4)} – {num(upper[at], 4)}
                                </>
                            )}
                        </div>
                    </div>
                )}
            </div>
            <div className="legend">
                <span>
                    <i />
                    {statistic}
                </span>
                {validBand && (
                    <span>
                        <i className="shade" />
                        {band === "90" ? "5th–95th percentiles" : "Interquartile range"}
                    </span>
                )}
                <small>
                    {c.axis.length} displayed · {num(source.n_variables)} channels
                </small>
            </div>
            {c.relative && (
                <small>
                    Relative {single ? "trace" : "median"} · scaled from minimum to maximum and rounded to whole units.
                    Flat signals map to zero.
                </small>
            )}
            {flatMedian && c.mean && <small>The median is constant across the displayed channels.</small>}
            {c.nativeAxis && <small>Overlapping axis ranges · plotted in native channel order.</small>}
            {descending && (
                <small>Horizontal axis increases to the right. Source channels are stored in descending order.</small>
            )}
            {wide && (
                <Modal title={source.name || source.source_id} close={() => setWide(false)}>
                    <Curve source={source} declared={declared} expanded />
                </Modal>
            )}
        </>
    );
}
function Distribution({ v, summary = false }) {
    const { histogram: h, stats: s = {} } = v;
    const edges = h?.edges,
        counts = h?.counts;
    const numeric =
        edges &&
        counts?.length &&
        edges.length === counts.length + 1 &&
        counts.every((n) => Number.isSafeInteger(n) && n >= 0) &&
        edges.every((x, i) => Number.isFinite(x) && (!i || x > edges[i - 1])) &&
        edges.every(
            (x, i) =>
                Math.abs(x - edges[0] - (i * (edges.at(-1) - edges[0])) / counts.length) <
                ((edges.at(-1) - edges[0]) * 1e-6) / counts.length,
        );
    const quartiles = [s.min, s.q1, s.median, s.q3, s.max].every(
        (v, i, a) => Number.isFinite(v) && (!i || v >= a[i - 1]),
    );
    const u = v.unit ? " (" + v.unit + ")" : "";
    return (
        <div className="dist">
            {(!summary || s.median == null) && (
                <div className="varlabel">
                    <b>{v.name}</b>
                    <small>
                        {v.type} {u}
                    </small>
                </div>
            )}
            {numeric ? (
                <BinnedDistribution
                    title={v.name + " · observed counts"}
                    edges={edges}
                    counts={counts}
                    xLabel={v.name + u}
                    color={coral}
                    reference={s.median == null ? undefined : { value: s.median, label: "Median " + num(s.median, 3) }}
                    width={415}
                    height={summary ? 195 : 211}
                />
            ) : quartiles ? (
                <>
                    <IntervalPlot
                        title={v.name + " · reported quartiles and range"}
                        intervals={[
                            { label: v.name, min: s.min, max: s.max, quartiles: [s.q1, s.median, s.q3], color: coral },
                        ]}
                        xLabel={v.name + u}
                    />
                    <div className="quartiles">
                        {[
                            ["Min", s.min],
                            ["Q1", s.q1],
                            ["Median", s.median],
                            ["Q3", s.q3],
                            ["Max", s.max],
                        ].map(([k, x]) => (
                            <span key={k}>
                                <small>{k}</small>
                                <b>{num(x, 3)}</b>
                            </span>
                        ))}
                    </div>
                </>
            ) : s.top_classes?.length > 0 ? (
                <>
                    {s.top_classes.length < s.n_classes && (
                        <p className="fine">Top {s.top_classes.length} of {s.n_classes} classes by observed count.</p>
                    )}
                    <Histogram
                        bins={s.top_classes.map((t) => ({ label: String(t.name), count: t.count }))}
                        variant="classification"
                        barColor={coral}
                        title={s.top_classes.length < s.n_classes ? v.name + " · top " + s.top_classes.length + " of " + s.n_classes + " classes" : v.name + " · reported classes"}
                        width={410}
                        height={summary ? 195 : 212}
                    />
                </>
            ) : (
                <>
                    <p className="fine">{v.statistics_status === "unverified_for_this_edition" ? "The historical distribution has not been verified for this edition." : "No distribution available for this variable."}</p>
                    <KV
                        pairs={[
                            ["Distinct values", s.n_unique],
                            ["Minimum", s.min],
                            ["Maximum", s.max],
                        ]}
                    />
                </>
            )}
            <div className="ministats">
                {[
                    ["Present", s.n != null && s.n_missing != null ? s.n - s.n_missing : null],
                    ["Missing", s.n_missing],
                    ...(s.mean == null
                        ? [["Classes", s.n_classes]]
                        : [
                              ["Mean", s.mean],
                              ["Std. dev.", s.std],
                          ]),
                ]
                    .filter(([, val]) => val != null)
                    .map(([k, val]) => (
                        <div key={k}>
                            <small>{k}</small>
                            <b>{num(val, 2)}</b>
                        </div>
                    ))}
            </div>
        </div>
    );
}
function Structure({ r, d }) {
    const dims = d.study?.dimensions || {},
        shapes = Object.entries(dims.shapes || {}),
        sources = d.card.sources || [];
    const total = r.sources || 0;
    return (
        <Panel title={shapes.length ? "Array geometry" : "Source inventory"} icon={Boxes}>
            {shapes.length ? (
                <>
                    <p>Most frequent shapes · counts in blocks</p>
                    {shapes.map(([k, n]) => (
                        <div className="barline" key={k}>
                            <code>{k}</code>
                            <i>
                                <b style={{ width: (100 * n) / total + "%" }} />
                            </i>
                            <b>{num(n)}</b>
                        </div>
                    ))}
                    <p className="fine">
                        {num(dims.shape_count)} distinct shapes across {num(total)} blocks. Axes follow the source
                        order. Blocks can share a scene or sample.
                    </p>
                </>
            ) : sources.length ? (
                <div className="scroller">
                    <table>
                        <thead>
                            <tr>
                                <th>Source</th>
                                <th>Rows</th>
                                <th>Channels</th>
                                <th>Bounds</th>
                            </tr>
                        </thead>
                        <tbody>
                            {sources.map((s) => (
                                <tr key={s.source_id}>
                                    <td>{s.name || s.source_id}</td>
                                    <td>{num(s.n_observations)}</td>
                                    <td>{num(s.n_variables)}</td>
                                    <td>
                                        {num(s.axis_min)} – {num(s.axis_max)} {s.axis_unit}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            ) : (
                <KV
                    pairs={[
                        ["Record type", r.material],
                        ["Technique", r.technique],
                        ["Field", r.domain],
                        ["Reference sources", d.study.reference],
                        ["Declared signals", d.study.signals?.join(", ")],
                        ["Instruments", d.study.devices?.join(", ")],
                        ["Documented fields", r.covered],
                    ]}
                />
            )}
        </Panel>
    );
}
function CodeExample({ code }) {
    return (
        <div className="codebox">
            <Copy value={code} small />
            <pre>{code}</pre>
        </div>
    );
}
function OriginalFiles({ id, budget }) {
    const arg = JSON.stringify(id);
    return (
        <>
            <h4>Original files with the Rust CLI</h4>
            <CodeExample code={`n4ds originals ${arg}${budget.cli}`} />
            <p>
                Read the returned paths and check <code>verified</code> for agreement with pinned checksums.
            </p>
            <Disclosure title="Get originals in R or Octave">
                <h4>R</h4>
                <CodeExample code={`library(nirs4alldatasets)\n\nfiles <- n4ds_originals(${arg}${budget.r})`} />
                <h4>Octave</h4>
                <CodeExample code={`files = n4ds_originals(${arg}${budget.octave});`} />
            </Disclosure>
        </>
    );
}
function TableBindings({ id, source, local, nativeOnly, budget }) {
    const args = JSON.stringify(id) + ", " + JSON.stringify(source);
    const rPath = local ? ', path = "./standard-tables"' : "";
    const octavePath = local ? ', "./standard-tables"' : "";
    return (
        <>
            <h4>R</h4>
            <CodeExample code={`library(nirs4alldatasets)\n\nds <- n4ds_get(${args}${rPath}${budget?.r || ""})\nhead(ds$data)\nds$io_spec`} />
            <p>
                With the nirs4all R package, use <code>nirs4all::nirs4all_dataset(ds$io_spec)</code>.
            </p>
            <h4>Octave</h4>
            <CodeExample code={`ds = n4ds_get(${args}, "./prepared"${octavePath}${budget?.octave || ""});\ndisp(ds.io_spec);`} />
            {nativeOnly ? <p>This archive exceeds the WASM32 file size limit. Prepare it on disk with the CLI, R or Octave.</p> : <>
            <h4>JavaScript · WASM</h4>
            <p>
                With <code>@nirs4all/datasets-wasm</code> initialized as <code>wasm</code>, read the plan and supply its
                named files as <code>{"{name, bytes: Uint8Array}"}</code> entries in <code>files</code>.
            </p>
            <CodeExample
                code={
                    local
                        ? `const plan = JSON.parse(wasm.standardPlan(${args}));\n// Load the local files listed in plan.resources.\nconst ds = wasm.prepareStandardTables(${args}, files);`
                        : `const plan = wasm.resolveBrowserPlan(${args});\n// Load every named file listed in JSON.parse(plan).resources.\nconst ds = wasm.prepareBrowserDataset(plan, files);`
                }
            />
            </>}
        </>
    );
}
function PrepareOriginal({ id, sources, download, formats, nativeOnly, budget }) {
    const [selected, setSelected] = useState(sources[0]);
    const source = sources.includes(selected) ? selected : sources[0];
    const args = JSON.stringify(id) + " --source " + JSON.stringify(source);
    return (
        <Disclosure title="Prepare the provider’s originals">
            {sources.length > 1 && <Select label="Provider source" options={sources.map((key) => [key, formats?.[key] ? key + " · " + formats[key] : key])}
                value={source} set={setSelected} />}
            <p>
                {formats?.[source] && <b>{formats[source]}. </b>}Choose one source per command. The output folder
                contains a CSV, an IO specification and provenance.
            </p>
            {!download && <CodeExample code={`n4ds origin-plan ${args}`} />}
            {download && <CodeExample code={`n4ds get ${args}${budget.cli} --out ./prepared`} />}
            <p>Keep the provider’s filenames together and use <code>--path</code> for offline preparation.</p>
            <CodeExample code={`n4ds get ${args} --path ./originals --out ./prepared`} />
            {download ? (
                <TableBindings id={id} source={source} nativeOnly={nativeOnly?.includes(source)} budget={budget} />
            ) : (
                <p>
                    See the <a href={nativeGuide} target="_blank" rel="noreferrer">native Datasets examples</a> for
                    offline imports in R, Octave and JavaScript.
                </p>
            )}
        </Disclosure>
    );
}
function StandardCopy({ id, sources, canonical = false, editions }) {
    const [selected, setSelected] = useState(sources[0]);
    const source = sources.includes(selected) ? selected : sources[0];
    const edition = editions?.[source];
    const args = JSON.stringify(id) + " --source " + JSON.stringify(source);
    return (
        <Disclosure title={canonical ? "Open a local canonical edition" : "Open a local standardized copy"}>
            {canonical ? (
                <p>
                    Point to the folder containing <code>dataset.json</code> and the original Parquet subdirectories.
                    Keep the precision companion when listed. The CLI verifies the named files against the edition.
                </p>
            ) : <p>
                If you already have this dataset’s standardized tables, point to the folder containing <code>M.csv</code>,
                the selected <code>X*.csv</code> table, and <code>Y.csv</code> when declared. The CLI checks each input
                against the expected SHA-256 for this catalog edition.
            </p>}
            {sources.length > 1 && <Select label="Prepared source" options={sources}
                value={source} set={setSelected} />}
            {edition && <p>The historical table has {edition.channels} coordinates from {edition.min} to {edition.max} {edition.unit}.
                The provider description lists {edition.catalogChannels} modes per source.</p>}
            <p>Use a new output directory.</p>
            <CodeExample code={`n4ds standard-plan ${args}`} />
            <CodeExample code={`n4ds get ${args} --path ./standard-tables --out ./prepared`} />
            <TableBindings id={id} source={source} local />
        </Disclosure>
    );
}
function sourceFile(url) {
    return (
        /\.(?:zip|gz|csv|tsv|xlsx?|mat|rar|7z|parquet|tar)(?:[?#]|$)/i.test(url) &&
        !url.includes("github.com/") &&
        !url.includes("/tree/")
    );
}
function providerUrl(d) {
    const candidates = [
        ...(d.retrieval?.routes || []).map((item) => item.landing_url),
        d.study.url,
        d.review.version,
        ...(d.descriptor?.origin_sources || d.card.provenance?.origin_sources || []).map((o) => o.locator),
    ]
        .map(link)
        .filter(Boolean);
    return candidates.find((url) => !sourceFile(url)) || candidates[0];
}
function Command({ r, d }) {
    const url = providerUrl(d);
    const resources =
        (d.recipeFiles?.length && d.recipeFiles) ||
        d.study.route?.resources ||
        (d.retrieval?.routes || [])
            .filter((item) => item.method === "raw_retrieve" && (item.access ?? "open") === "open" && item.automated_download_allowed !== false)
            .sort((a, b) => (a.priority ?? 100) - (b.priority ?? 100))[0]?.resources ||
        [];
    const size =
        (!d.recipeFiles?.length && d.study.raw_bytes) ||
        (resources.length && resources.every((item) => item.size > 0)
            ? resources.reduce((sum, item) => sum + item.size, 0)
            : null);
    const names = [
        ...new Set(
            [
                ...resources.map((item) => item.file_name),
                ...(d.descriptor?.origin_sources || []).flatMap((origin) => origin.expected_files || []),
            ].filter(Boolean),
        ),
    ];
    const original = r.access === "Files";
    const showNative = r.accessMode !== "archive" && !restricted(r);
    const nativeOriginals = showNative && d.native?.originals === true;
    const offline = r.accessMode === "archive" ? [] : d.localInputs || [];
    const ids = (d.descriptor?.sources || []).map((s) => s.source_id);
    const nativeSources = offline.includes("originals") ? ids : showNative ? d.native?.sources || [] : [];
    const canonical = offline.includes("canonical");
    const standardSources = (showNative && r.tier === "public") || canonical || offline.includes("standard_tables") ? ids : [];
    const large = size > 1_000_000_000;
    const budget = {
        cli: large ? ` --max-total-bytes ${size}` : "",
        r: large ? `, max_total_bytes = ${size}` : "",
        octave: large ? `, "", struct("max_total_bytes", ${size})` : "",
    };
    return (
        <>
            <p>
                {
                    {
                        Recipe: "The CLI retrieves the provider’s files and prepares the selected source.",
                        Files: "Selected original files are listed in the acquisition plan.",
                        Embargo:
                            "Reported embargo through " +
                            d.study.embargo +
                            ". Confirm current availability with the provider.",
                        Guestbook: "Complete the provider’s guestbook before downloading the originals.",
                        Duplicate: "Use the primary record for access.",
                        Withdrawn: "The provider withdrew this version.",
                        Request: "Request access from the provider. The provider reviews and approves requests.",
                        Token: "Service access requires a project token with permission for this dataset.",
                        Provider: r.retrievalStatus === "documented_only"
                            ? "The source is documented, but no download route has been verified. Check availability with the provider."
                            : restricted(r)
                            ? "The source has usage restrictions. Ask the provider about access."
                            : nativeOriginals
                              ? "The CLI can retrieve the original files. To open this dataset, supply a verified local copy of the standardized tables."
                              : showNative && r.tier === "public"
                                ? "Request the files from the provider. The CLI opens a verified local copy of the standardized tables."
                                : "Check the provider’s page for availability, the application procedure and download terms.",
                    }[r.access]
                }
            </p>
            {(original || nativeOriginals) && (
                <Notice flag={large}>
                    {large && <b>Large download · </b>}
                    {size ? (
                        <>
                            {num(resources.length || d.study.raw_count)}{" "}
                            {(resources.length || d.study.raw_count) === 1 ? "file" : "files"} · {num(size)} bytes
                            {large && " (" + num(size / 1024 ** 3, 1) + " GiB)"}
                        </>
                    ) : (
                        "Download size unknown."
                    )}{" "}
                    {large && nativeOriginals && "The examples raise the 1 GB transfer limit to the listed size. "}
                    Check available storage before downloading. Unpacking and conversion require additional space.
                </Notice>
            )}
            {(nativeOriginals || nativeSources.length > 0 || standardSources.length > 0) && (
                <p>
                    <a href={nativeGuide} target="_blank" rel="noreferrer">Set up the Rust CLI and bindings</a>.
                </p>
            )}
            {offline.length > 0 && (
                <p>
                    Use your authorized local copy with <code>n4ds info {r.id}</code> and the matching instructions below.
                    {nativeSources.length === 0 && " This edition requires the prepared files listed in the plan."}
                </p>
            )}
            {r.inputs && <p><b>Accepted input</b> · {inputSummary(r)}. {r.inputs.length > 1 &&
                "A complete set of provider files takes priority when both editions are in the same folder."}</p>}
            {nativeOriginals && <OriginalFiles id={r.id} budget={budget} />}
            <div className="actions">
                {url && (
                    <a className="btn" target="_blank" rel="noreferrer" href={url}>
                        {sourceFile(url)
                            ? "Open original file"
                            : r.access === "Request"
                              ? "Request access"
                              : "Provider page"}{" "}
                        <ExternalLink />
                    </a>
                )}
                {d.study.duplicate_of && (
                    <a className="btn primary" href={href(find(d.study.duplicate_of))}>
                        Primary record <ArrowRight />
                    </a>
                )}
            </div>
            {nativeSources.length > 0 && <PrepareOriginal id={r.id} sources={nativeSources} formats={d.native?.formats} nativeOnly={d.native?.nativeOnly} download={nativeOriginals} budget={budget} />}
            {standardSources.length > 0 && <StandardCopy id={r.id} sources={standardSources} editions={d.native?.editions} canonical={canonical} />}
            {showNative && names.length > 0 && (
                <Disclosure title={"Listed source files · " + names.length}>
                    {names.map((file) => (
                        <p key={file}>
                            <code>{file}</code>
                        </p>
                    ))}
                </Disclosure>
            )}
            {d.recipeFiles?.length > 0 && <Disclosure title="Original file checksums" data={d.recipeFiles} />}
        </>
    );
}
function Scene({ scene }) {
    const [plane, setPlane] = useState(Math.min(3, scene.axis.length - 1));
    const [height, width, bands] = scene.shape;
    return (
        <Panel title="Hyperspectral scene" icon={Grid2X2} action={<Tag color="teal">Local preview</Tag>}>
            <div className="scene">
                <ImagePixels
                    height={height}
                    width={width}
                    range={[0, 255]}
                    channels={1}
                    size={242}
                    values={scene.pixels[plane]}
                    title={"Sample " + scene.sample + " at " + scene.axis[plane] + " " + scene.unit}
                />
                <div>
                    <small>ONE SCENE · BAND PREVIEW</small>
                    <h2>
                        {scene.axis[plane]} {scene.unit}
                    </h2>
                    <input
                        aria-label={scene.unit === "nm" ? "Wavelength" : "Band"}
                        type="range"
                        min={0}
                        max={scene.axis.length - 1}
                        value={plane}
                        aria-valuetext={scene.axis[plane] + " " + scene.unit}
                        onChange={(e) => setPlane(+e.target.value)}
                    />
                    <div className="ph">
                        <small>
                            {scene.axis[0]} {scene.unit}
                        </small>
                        <small>
                            {scene.axis.at(-1)} {scene.unit}
                        </small>
                    </div>
                    <div className="grayramp" />
                    <div className="ph">
                        <small>{num(scene.lo, 4)}</small>
                        <small>Signal</small>
                        <small>{num(scene.hi, 4)}</small>
                    </div>
                    <p className="fine">
                        {scene.axis.length} of {bands} bands · fixed 8-bit display scale across the selected planes.
                    </p>
                </div>
            </div>
            <div className="ph">
                <code>{scene.sample}</code>
                <small>
                    {height} × {width} pixels · {bands} bands
                </small>
            </div>
        </Panel>
    );
}
function ChartPicker({ label, picker, axis }) {
    if (picker.options.length < 2) return null;
    return (
        <div className="chartPicker">
            <b aria-hidden="true">{axis}</b>
            <Select label={label} {...picker} />
        </div>
    );
}
function SpatialSample({ image, r, study }) {
    const [plane, setPlane] = useState(-1);
    const [large, expand] = useState(false);
    const [top, left, h, w] = image.window;
    const cropped = h !== image.shape[0] || w !== image.shape[1];
    const coord = (i) =>
        image.unit === "index" || image.unit === "unit unspecified"
            ? "Index " + image.indices[i]
            : num(image.axis[i], 2) + " " + image.unit;
    const label = plane < 0 ? "False color · R / G / B" : coord(plane);
    const url = plane < 0 ? image.composite : image.planes[plane];
    return (
        <div className="spatialSample">
            <button className="sampleZoom" aria-label="Expand spatial image" onClick={() => expand(true)}>
                <img src={url} alt={label + " · " + r.name} />
                <ZoomIn />
            </button>
            <div className="sampleTools">
                <div className="ph">
                    <b>{label}</b>
                    <Jump row={r} tab="Signals">
                        Spectra
                    </Jump>
                </div>
                <small>
                    {plane < 0
                        ? image.rgb.map(coord).join(" / ")
                        : "Band " + (image.indices[plane] + 1) + " of " + image.shape[2]}
                </small>
                <div className="bandStrip">
                    <button aria-pressed={plane < 0} onClick={() => setPlane(-1)}>
                        RGB
                    </button>
                    {image.planes.map((src, i) => (
                        <button
                            key={i}
                            title={coord(i)}
                            aria-label={"Show " + coord(i)}
                            aria-pressed={plane === i}
                            onClick={() => setPlane(i)}
                        >
                            <img alt="" src={src} />
                        </button>
                    ))}
                </div>
                <small>
                    {image.layout === "original cube" && "Original scene · profiles use spatial means. "}
                    {image.shape.join(" × ")} · height × width × bands
                    {cropped && " · " + h + " × " + w + " crop at row " + top + ", column " + left + " (zero-based)"}
                </small>
                <small>
                    Display contrast per band · 2nd–98th percentiles. Transparent pixels indicate missing values.
                </small>
                <ImageCredit r={r} study={study} />
            </div>
            {large && (
                <Modal title={label} close={() => expand(false)}>
                    <img className="sceneLarge" alt={label} src={url} />
                    <ImageCredit r={r} study={study} />
                </Modal>
            )}
        </div>
    );
}
function AxisProfile({ r, d, source, declared, sourcePicker }) {
    const sp = source.spectral || {};
    const image = d.images?.[source.source_id];
    const instrument =
        [source.instrument_name, source.name].find((v) => v && v.toLowerCase() !== "unknown") || source.source_id;
    const comparable =
        source.axis_unit && !["index", "unknown"].includes(source.axis_unit)
            ? d.card.sources.filter(
                  (s) =>
                      s.axis_unit === source.axis_unit &&
                      Number.isFinite(s.axis_min) &&
                      Number.isFinite(s.axis_max) &&
                      s.axis_min <= s.axis_max,
              )
            : [];
    const ranges = [source, ...comparable.filter((s) => s !== source)].slice(0, 5).map((s) => ({
        label: s.source_id + " · " + (s.instrument_name || s.name || ""),
        min: s.axis_min,
        max: s.axis_max,
        color: s === source ? "#72efd4" : "#6296b6",
    }));
    const axis =
        source.axis_min != null && source.axis_max != null
            ? num(source.axis_min, 2) + " – " + num(source.axis_max, 2) + " " + (source.axis_unit || "")
            : null;
    const facts = [
        ["Sample IDs", r.n],
        ["Matched product IDs", r.n == null ? r.productIDs : null],
        ["Cubes", r.cubeCount],
        ["Matrix rows", !r.tier && !r.cubeCount ? r.matrixRows : null],
        [
            source.previewUnit
                ? "Profile · " + source.previewUnit
                : d.card.sources.length > 1
                  ? "Rows · this source"
                  : "Observations",
            source.n_observations,
        ],
        ["Channels", source.n_variables],
        [r.targetCount === 1 ? "Target" : "Targets", r.targetCount],
        [
            "Other variables",
            r.n == null && d.card.variables?.length > r.targetCount ? d.card.variables.length - r.targetCount : null,
        ],
    ].filter(([, n]) => n != null);
    const fin = sp.profile?.integrity?.finite_ratio;
    return (
        <section className="identity">
            <div className="idLeft">
                <div className="idTop">
                    <span>
                        <Fingerprint /> Dataset ID
                    </span>
                    <code>{name(r)}</code>
                </div>
                {sourcePicker.options.length > 1 ? (
                    <ChartPicker label="Source" picker={sourcePicker} axis="Source" />
                ) : (
                    <h2>
                        {/\.(csv|txt|parquet|xlsx?)$/i.test(instrument) ? "Source " + source.source_id : instrument}
                    </h2>
                )}
                <div className="idAxis">
                    {[axis, source.modality && source.modality !== "other" && text(source.modality)]
                        .filter(Boolean)
                        .join(" · ")}
                </div>
                <div className="idValues">
                    {facts.map(([k, n]) => (
                        <div key={k}>
                            <b>{num(n)}</b>
                            <span>{k}</span>
                        </div>
                    ))}
                </div>
                <div className="idFoot">
                    <a href={href(r, "Design")}>
                        {source.previewUnit
                            ? num(d.card.sources.length) +
                              (d.card.sources.length === 1 ? " preview · " : " previews · ") +
                              num(r.sources) +
                              (r.sources === 1 ? " inventory block" : " inventory blocks")
                            : num(d.card.sources.length) + (d.card.sources.length === 1 ? " source" : " sources")}
                        {r.obs != null && d.card.sources.length > 1
                            ? " · " + num(r.obs) + " total rows"
                            : sp.spacing?.median != null
                              ? " · " + num(sp.spacing.median) + " " + (source.axis_unit || "") + " median step"
                              : ""}
                    </a>
                    {fin != null && (
                        <a href={href(r, "Quality")}>
                            {fin < 1 && fin > 0.999999 ? "<100" : num(100 * fin, 4)}% finite cells <ArrowRight />
                        </a>
                    )}
                </div>
            </div>
            {image ? (
                <SpatialSample key={source.source_id} image={image} r={r} study={d.study} />
            ) : hasCurve(source) ? (
                <div className="idTrace">
                    <div className="charttop">
                        <Jump row={r} tab="Signals">
                            Spectral profile
                        </Jump>
                    </div>
                    <Curve key={source.source_id} source={source} declared={declared} />
                </div>
            ) : (
                <div className="idFallback">
                    {comparable.length > 1 && comparable.includes(source) ? (
                        <>
                            <div className="ph">
                                <h3>Channel ranges</h3>
                                <Jump row={r} tab="Design">
                                    All sources
                                </Jump>
                            </div>
                            <IntervalPlot
                                intervals={ranges}
                                title="Reported bounds by source"
                                xLabel={source.axis_unit}
                            />
                            <small>
                                {fin === 0 ? "No finite signal cells." : "No spectral curve recorded."} Selected source
                                first · {ranges.length} of {comparable.length} in {source.axis_unit} · Equal bounds can
                                have different sampling grids.
                            </small>
                        </>
                    ) : (
                        <>
                            <h3>{r.scope === "Descriptor only" ? "Declared measurements" : "Measurement details"}</h3>
                            <p className="fine">
                                {fin === 0
                                    ? "All signal cells are missing or non-finite. No spectral curve can be drawn."
                                    : r.scope === "Descriptor only"
                                      ? "Source dimensions come from the descriptor. Numerical qualification has not run."
                                      : "The selected source has no spectral curve in this review."}
                            </p>
                            <KV
                                pairs={[
                                    [
                                        "Signal",
                                        [declared?.signal_type, source.signal_type].find(
                                            (v) => v && !["auto", "unknown"].includes(v),
                                        ),
                                    ],
                                    ["Source", source.source_id],
                                    [
                                        "Median step",
                                        sp.spacing?.median != null
                                            ? num(sp.spacing.median) + " " + (source.axis_unit || "")
                                            : null,
                                    ],
                                    [
                                        "Reported range",
                                        sp.value_min != null && sp.value_max != null
                                            ? num(sp.value_min) + " – " + num(sp.value_max)
                                            : null,
                                    ],
                                    ["Reference variables", d.references.length || null],
                                ]}
                            />
                            <Jump row={r} tab="Design">
                                Source inventory
                            </Jump>
                        </>
                    )}
                </div>
            )}
        </section>
    );
}
function Association({ row: xy, unit, wide = false }) {
    const c = xy.curve;
    return (
        <>
            {xy.max_abs_corr != null && (
                <div className="reading">
                    <strong>{num(xy.max_abs_corr)}</strong>
                    <span>
                        peak |r|
                        {xy.argmax_axis != null && (
                            <>
                                {" "}
                                at{" "}
                                <b>
                                    {num(xy.argmax_axis)} {unit}
                                </b>
                            </>
                        )}
                    </span>
                </div>
            )}
            {c?.corr?.some(Number.isFinite) && (
                <CorrelationProfile
                    axis={c.axis}
                    values={c.corr}
                    title={"Pearson correlation with " + xy.target}
                    xLabel={
                        unit === "nm" ? "Wavelength (nm)" : unit === "cm-1" ? "Wavenumber (cm⁻¹)" : unit || "Channel"
                    }
                    marker={xy.argmax_axis}
                    width={wide ? 950 : 410}
                    height={wide ? 245 : 192}
                    color="#6757b7"
                />
            )}
            <p className="fine">
                {xy.target} · {num(xy.n)} pairs · Pearson r
                {xy.argmax_axis != null &&
                    c?.corr?.some(Number.isFinite) &&
                    xy.argmax_axis >= Math.min(...c.axis) &&
                    xy.argmax_axis <= Math.max(...c.axis) &&
                    " · Dashed line marks the reported peak in the full grid."}
            </p>
        </>
    );
}
function ProjectionNote({ plot: p, filtered }) {
    if (filtered) {
        const shown = p.points.reduce((count, cell) => count + cell.count, 0);
        return (
            <p className="fine">
                {num(shown)} of {num(p.projected)} projected spectra shown in {num(p.points.length)} cells. Each dot
                represents a cell. Cells containing one spectrum are omitted.
            </p>
        );
    }
    return (
        <p className="fine">
            {p.grid
                ? num(p.projected) + " projected · " + num(p.points.length) + " occupied cells · one dot per cell"
                : num(p.points.length) + " projected points"}{" "}
            · Spectra only
        </p>
    );
}
function Projection({ projection: p, filtered }) {
    const ratios = p.explained_variance_ratio;
    const pair = ratios?.length >= 2 && ratios.slice(0, 2).every(Number.isFinite);
    return (
        <>
            {pair && (
                <div className="reading">
                    <strong>{num((ratios[0] + ratios[1]) * 100, 1)}%</strong>
                    <span>of variance in PC1 + PC2</span>
                </div>
            )}
            <PcaScatter
                width={410}
                height={192}
                padding={{ left: 62, right: 20, top: 14, bottom: 40 }}
                points={p.points}
                pointRadius={2.2}
                pointOpacity={0.55}
                explained={pair ? ratios : undefined}
                legend={false}
                title="Spectra projected onto PC1 and PC2"
            />
            <ProjectionNote plot={p} filtered={filtered} />
        </>
    );
}
function Integrity({ r, sp }) {
    const profile = sp.profile || {},
        health = profile.integrity || {},
        art = profile.artefacts || {};
    const measures = [
        ["Missing spectral cells", health.nan_ratio],
        ["Infinite cells", health.inf_count, "count"],
        ["Zero cells", health.zero_ratio],
        ["Flagged jumps", art.jump_rate],
        ["Flagged spikes", art.spike_rate],
        ["Repeat groups", profile.repeatability?.n_repeat_groups, "count"],
        ["Noise proxy", sp.quality?.noise_proxy_db, "dB"],
        ["Effective rank", sp.dimensionality?.effective_rank, "count"],
    ].filter(([, value]) => Number.isFinite(value));
    if (!measures.length) return null;
    return (
        <Panel title="Signal checks" icon={ScanLine} action={<Jump row={r} tab="Quality" />}>
            <KV
                pairs={measures.map(([title, v, unit]) => [
                    title,
                    unit ? num(v) + (unit === "dB" ? " dB" : "") : num(100 * v, 4) + "%",
                ])}
            />
            {(art.jump_rate != null || art.spike_rate != null) && (
                <p className="fine">
                    Jump and spike rates describe flagged differences along the spectral axis. Real spectral features
                    can also trigger these checks.
                </p>
            )}
        </Panel>
    );
}
function SourceSummary({ r, d }) {
    const keys = Object.keys(d.coverage);
    const conflicts = keys.filter((k) => d.coverage[k] === "conflict");
    const preferred = [
        "variables.reference_method",
        "design.observation_unit",
        "design.study_objective",
        "acquisition.axis_sampling_resolution",
        "material.preparation_summary",
        "validation.dependency_policy",
        "acquisition.model",
        "material.product",
        "variables.definition",
        "identity.access_and_license",
    ];
    const highlights = [...new Set([...conflicts, ...preferred, ...keys])]
        .filter((k) => ["prior", "added", "revisited", "conflict"].includes(d.coverage[k]))
        .slice(0, 4);
    return (
        <Panel
            title="Sources & notes"
            icon={BookOpen}
            action={
                <Jump row={r} tab="Sources">
                    All sources
                </Jump>
            }
        >
            <p className="fine">
                {published
                    ? "Browse references and field coverage."
                    : "Trace a statement to a document or a file check."}{" "}
                {num(d.review.documents)} {published ? "documents reviewed" : "linked documents"} · {r.covered}{" "}
                documented fields.
            </p>
            {highlights.map((k) => (
                <a className="sourceJump" key={k} href={href(r, "Sources") + "/" + k}>
                    <span>{fieldTitle(k)}</span>
                    {conflicts.includes(k) && <Tag color="red">Conflict</Tag>}
                    <ChevronRight />
                </a>
            ))}
        </Panel>
    );
}
function EvaluationPreview({ r, d, target, source }) {
    const tasks = d.experiments.tasks || [],
        external = tasks.filter((t) => t.kind === "external");
    const related = external.filter((t) => t.y.toLowerCase() === target?.name.toLowerCase());
    const first =
        related.find((t) => t.source.toLowerCase() === source?.instrument_name?.toLowerCase()) ||
        related[0] ||
        external[0] ||
        tasks[0];
    if (!first) return null;
    return (
        <Panel
            title="Archived evaluations"
            icon={FlaskConical}
            action={
                <Jump row={r} tab="Results">
                    All {tasks.length} tasks
                </Jump>
            }
        >
            <p className="fine">
                {external.length} external · {tasks.length - external.length} internal ·{" "}
                {related.length ? "Matching target name" : "Example from the archive"}
            </p>
            <div className="reading">
                <strong>
                    {num(first.selected)} {first.unit}
                </strong>
                <span>
                    {first.score.toUpperCase()} · {first.y}
                </span>
            </div>
            <KV
                pairs={[
                    ["Source → test", first.source + " → " + first.target],
                    ["Contrast", first.task],
                    ["Train / test units", first.train_units + " / " + first.test_units],
                    ["Selected treatment", first.chosen],
                    ["Baseline", num(first.baseline)],
                ]}
            />
        </Panel>
    );
}
function CalculatedModes({ modes }) {
    return (
        <section>
            <p>
                <b>{num(modes.count)} calculated modes</b> across {num(modes.structures)} structures. Each mode
                contributes one count. The calculations supply discrete lines without an experimental spectrum or a
                common sampling grid.
            </p>
            <div className="mainGrid">
                {Object.entries(modes.columns).map(([name, { unit, histogram }]) => (
                    <Panel key={name} title={text(name)} icon={ChartScatter}>
                        <BinnedDistribution
                            title={text(name) + " · mode counts"}
                            edges={histogram.edges}
                            counts={histogram.counts}
                            xLabel={text(name) + " (" + (unit || "unit unspecified") + ")"}
                            color={name === "frequency" ? viz : coral}
                            width={480}
                            height={230}
                        />
                        <p className="fine">
                            {num(histogram.counts.reduce((a, b) => a + b, 0))} finite values · {histogram.counts.length}{" "}
                            bins
                        </p>
                    </Panel>
                ))}
            </div>
        </section>
    );
}
function SourceRecord({ r, d }) {
    if (d.modes) return <CalculatedModes modes={d.modes} />;
    if (d.scene || d.study.dimensions?.shape_count) {
        return (
            <div className="mainGrid">
                {d.scene ? <Scene scene={d.scene} /> : <Structure r={r} d={d} />}
                {d.scene ? (
                    <Structure r={r} d={d} />
                ) : (
                    <Panel title="Source access" icon={FolderOpen} action={<Route row={r} />}>
                        <Command r={r} d={d} />
                    </Panel>
                )}
            </div>
        );
    }
    const kind =
        {
            Documentation: "Source documentation",
            Annex: "Supplementary material",
            "Discrete modes": "Discrete modes",
            Duplicate: "Duplicate notice",
        }[r.material] || r.material;
    const provider = providerUrl(d);
    return (
        <section className="identity documentary">
            <div className="idLeft">
                <div className="idTop">
                    <span>
                        <BookOpen /> Source record
                    </span>
                    <code>{name(r)}</code>
                </div>
                <h2>{kind}</h2>
                <div className="idAxis">{r.domain}</div>
                <div className="idValues">
                    <div>
                        <b>{num(d.review.documents)}</b>
                        <span>{published ? "Documents reviewed" : "Linked documents"}</span>
                    </div>
                    <div>
                        <b>{num(r.covered)}</b>
                        <span>Documented fields</span>
                    </div>
                </div>
                <Jump row={r} tab="Sources">
                    Inspect sources
                </Jump>
            </div>
            <div className="idFallback">
                <div className="ph">
                    <h3>Source access</h3>
                    <Jump row={r} tab="Access">
                        Access details
                    </Jump>
                </div>
                <KV
                    pairs={[
                        ["Provider", provider && new URL(provider).hostname],
                        ["Technique", r.technique],
                        ["Instrument", d.study.devices?.join(", ")],
                        ["Reported signals", d.study.signals?.join(", ")],
                        ["Acquisition", actions[r.access]],
                    ]}
                />
                <p className="fine">
                    {r.access === "Embargo"
                        ? "Embargo reported through " + d.study.embargo + ". Check the current terms at the source."
                        : r.access === "Duplicate"
                          ? "The primary record contains the acquisition instructions."
                          : r.access === "Withdrawn"
                            ? "The provider withdrew this version."
                            : r.access === "Files"
                              ? "Selected original files are available. The catalog has no qualified numerical profile for this record."
                              : "This record describes the source. It contains no qualified numerical profile."}
                </p>
                <div className="actions">
                    {d.study.duplicate_of ? (
                        <a className="jump" href={href(find(d.study.duplicate_of))}>
                            Primary record · {d.study.duplicate_of} <ArrowRight />
                        </a>
                    ) : (
                        provider && (
                            <a className="jump" target="_blank" rel="noreferrer" href={provider}>
                                {sourceFile(provider) ? "Open original file" : "Provider page"} <ExternalLink />
                            </a>
                        )
                    )}
                </div>
            </div>
        </section>
    );
}
function ScientificReview({ review, topic }) {
    const notes = review?.filter((note) => !topic || note.topic === topic) || [];
    if (!notes.length) return null;
    return (
        <Panel title="Data and evaluation precautions" icon={Microscope}>
            {notes.map(({ title, summary }) => (
                <section key={title}>
                    <h4>{title}</h4>
                    <p>{summary}</p>
                </section>
            ))}
        </Panel>
    );
}
function projectionLimit(source) {
    if (source?.spectral?.pca?.status === "constant_spectra")
        return "Every row in this block contains the same standardized spectrum. PCA requires variation between spectra.";
    if (source?.n_observations > 0 && source.n_observations < 3)
        return "Two centered principal components require at least three observations. This source has " + source.n_observations + ".";
    return null;
}

function Overview({ r, d, source, declared, target, targets, sourcePicker, targetPicker }) {
    const meta = d.card,
        sp = source?.spectral || {},
        p = sp.score_plot;
    const xy = target && sp.xy?.find((x) => x.target === target.name);
    const hasCorrelations = target && meta.sources?.some((s) => s.spectral?.xy?.length);
    const paired = new Set(sp.xy?.map((row) => row.target));
    const shared = r.group && rows.some((x) => x.group === r.group && x.id !== r.id);
    return (
        <>
            <ScientificReview review={d.scientificReview} />
            {source ? <AxisProfile {...{ r, d, source, declared, sourcePicker }} /> : <SourceRecord r={r} d={d} />}
            {r.declaredChannels != null && r.declaredChannels !== r.totalChannels && (
                <p className="fine">
                    The analyzed sources contain {num(r.totalChannels)} channels in total. The descriptor reports{" "}
                    {num(r.declaredChannels)}. Counts and charts use the analyzed grids.
                </p>
            )}
            {r.productIDs && r.n == null && (
                <p className="fine">
                    {num(r.productIDs)} product codes matched to the SpectroFood reference table across{" "}
                    {num(r.cubeCount || r.obs)} {r.cubeCount ? "cubes" : "rows"}.{" "}
                    {r.productIDs < (r.cubeCount || r.obs) && "Repeated views share product codes."}
                </p>
            )}
            {d.supplement && (
                <p className="fine">
                    {source.previewUnit
                        ? "Selected blocks · " +
                          num(source.n_observations) +
                          " " +
                          source.previewUnit +
                          " shown. Preview units may share a scene or sample."
                        : "Additional summaries computed from the original measurements."}{" "}
                    {source.n_observations < 3 && "PCA requires at least three rows per source."}
                </p>
            )}
            {source?.previewUnit === "pixels" && (
                <p className="fine">Pixels can include background. No additional segmentation was applied.</p>
            )}
            {!d.supplement && source?.n_observations < 3 && hasCurve(source) && (
                <p className="fine">PCA requires at least three rows per source.</p>
            )}
            {meta.qualification_provenance?.assessment_mode === "source_review" && (!published || meta.warnings?.length > 0) && (
                <Disclosure title={"Original review · " + r.scope}>
                    {meta.warnings.map((w, i) => (
                        <p key={i}>{w}</p>
                    ))}
                </Disclosure>
            )}
            <div className="insights">
                {target && (
                    <Panel title="Target distribution" icon={Target} action={<Jump row={r} tab="Variables" />}>
                        <ChartPicker label="Target" picker={targetPicker} axis="Y" />
                        {target.stats?.median != null && (
                            <div className="reading">
                                <strong>
                                    {num(target.stats.median, 3)}
                                    {target.unit && " " + target.unit}
                                </strong>
                                <span>median · {target.name}</span>
                            </div>
                        )}
                        <Distribution v={target} summary />
                    </Panel>
                )}
                {(p?.points?.length > 0 || (r.tier === "public" && projectionLimit(source))) && (
                    <Panel
                        title="PCA projection"
                        icon={ChartScatter}
                        action={
                            <Jump row={r} tab="Signals">
                                Inspect
                            </Jump>
                        }
                    >
                        <ChartPicker label="PCA source" picker={sourcePicker} axis="X" />
                        {p?.points?.length ? (
                            <Projection projection={p} filtered={published && ["public_origin", "private"].includes(r.tier) && !!p.grid} />
                        ) : (
                            <p className="fine" role="status">{projectionLimit(source)}</p>
                        )}
                    </Panel>
                )}
                {hasCorrelations && (
                    <Panel
                        title="Channel correlation"
                        icon={Waves}
                        action={
                            <Jump row={r} tab="Signals">
                                Inspect
                            </Jump>
                        }
                    >
                        <div className="chartPair">
                            <ChartPicker label="Correlation source" picker={sourcePicker} axis="X" />
                            <ChartPicker
                                label="Correlation target"
                                picker={{
                                    ...targetPicker,
                                    options: targetPicker.options.map(([i, label]) => [
                                        i,
                                        paired.has(targets[i].name) ? label : label + " · unavailable",
                                    ]),
                                }}
                                axis="Y"
                            />
                        </div>
                        {xy ? (
                            <Association row={xy} unit={source.axis_unit} />
                        ) : (
                            <p className="fine" role="status">
                                {source.spectral?.xy_status === "historical_profiles_excluded" ? "No verified channel correlation for this edition" : "No channel correlation recorded"} for {source.source_id} and {target.name}.
                            </p>
                        )}
                    </Panel>
                )}
                <EvaluationPreview {...{ r, d, target, source }} />
                {d.literature && <LiteraturePreview literature={d.literature} link={href(r, "Literature")} />}
                <Integrity r={r} sp={sp} />
                <Panel
                    title="Experimental design"
                    icon={FlaskConical}
                    action={
                        <Jump row={r} tab="Design">
                            Details
                        </Jump>
                    }
                >
                    <KV
                        pairs={[
                            ["Measurement", source?.name],
                            ["Reference method", meta.provenance?.reference_method || d.study.reference],
                            ["Alignment", meta.alignment?.level],
                            ["Supplied split", r.features.includes("Supplied split") ? "Available" : "None recorded"],
                            [
                                "Related records",
                                shared ? rows.filter((x) => x.group === r.group && x.id !== r.id).length : null,
                            ],
                            ["Source blocks", !source ? r.sources : null],
                            ["Review scope", !source ? r.material : null],
                        ]}
                    />
                    {shared && (
                        <Notice flag>Related records may share samples. Review overlap before splitting.</Notice>
                    )}
                    {meta.identity?.description && !meta.identity.description.includes("Auto-generated") && (
                        <Disclosure title="Full description and study notes">{meta.identity.description}</Disclosure>
                    )}
                    {d.limitations && (
                        <Disclosure title="Original review notes">
                            <blockquote lang="fr">{d.limitations}</blockquote>
                        </Disclosure>
                    )}
                </Panel>
                <SourceSummary r={r} d={d} />
            </div>
            {d.visualSources && <SourceRecord r={r} d={d} />}
        </>
    );
}
function Signals({ r, d, source: s, declared, target }) {
    const sp = s?.spectral || {},
        p = sp.score_plot;
    const review = <ScientificReview review={d.scientificReview} topic="signals" />;
    if (!s) {
        return (
            <>
                {review}
                <Structure r={r} d={d} />
            </>
        );
    }
    return (
        <>
            {review}
            <Panel icon={Activity} title={s.name || s.source_id} action={<Tag>{s.source_id}</Tag>}>
                {hasCurve(s) ? (
                    <Curve key={s.source_id} source={s} declared={declared} expanded />
                ) : (
                    <>
                        <p className="fine">
                            {sp.profile?.integrity?.finite_ratio === 0
                                ? "No finite measurements in "
                                : "No spectral curve available for "}
                            {s.source_id}.
                        </p>
                        <Structure r={r} d={d} />
                    </>
                )}
                <KV
                    pairs={[
                        ["Declared signal", declared?.signal_type],
                        ["Automatic estimate", s.spectral && s.signal_type],
                        ["Instrument", s.instrument_name],
                        [s.previewUnit ? "Preview · " + s.previewUnit : "Observations", num(s.n_observations)],
                        ["Channels", num(s.n_variables)],
                        ["Axis bounds", num(s.axis_min) + " – " + num(s.axis_max) + " " + s.axis_unit],
                        ["Median channel step", num(sp.spacing?.median)],
                    ]}
                />
                <Disclosure
                    title="Axis, spacing and channel summaries"
                    data={{ spacing: sp.spacing, curve: sp.curve, declared }}
                />
            </Panel>
            {r.tier === "public" && !p?.points?.length && projectionLimit(s) && (
                <p className="fine" role="status">{projectionLimit(s)}</p>
            )}
            {p?.points?.length > 0 && (
                <Panel title="Principal components" icon={ChartScatter}>
                    <PcaScatter
                        width={870}
                        height={314}
                        points={p.points}
                        explained={p.explained_variance_ratio}
                        legend={false}
                        title="Recorded score projection"
                    />
                    <ProjectionNote plot={p} filtered={published && ["public_origin", "private"].includes(r.tier) && !!p.grid} />
                    <Disclosure title="Variance and scores" data={{ pca: sp.pca, score_plot: p }} />
                </Panel>
            )}
            {sp.xy?.length > 0 && (
                <Panel title="Channel–target associations" icon={Waves}>
                    <p>
                        Descriptive correlations on the reported pairs. The channel with the largest absolute
                        correlation is not a validated predictor.
                    </p>
                    {sp.xy.map((x, i) => (
                        <Disclosure
                            key={target ? target.name + i : i}
                            open={target ? x.target === target.name : !i}
                            title={x.target + " · " + num(x.n) + " pairs"}
                        >
                            <Association row={x} unit={s.axis_unit} wide />
                            <Tree data={x} />
                        </Disclosure>
                    ))}
                </Panel>
            )}
            <Disclosure title="All source properties" data={s} />
        </>
    );
}
const scientificKinds = {
    adjusted: "Adjusted phenotype",
    aggregate: "Group aggregate",
    class: "Class label",
    computed: "Calculated quantity",
    condition: "Experimental condition",
    descriptor: "Descriptive attribute",
    identifier: "Identifier",
    measurement: "Measurement",
    nominal: "Nominal category",
    numeric_trait: "Quantitative trait",
    ordinal: "Ordered category",
    quantitative_reference: "Quantitative reference",
    spatial_context: "Spatial context",
    standard: "Reference standard",
};
function Variables({ d, r, target }) {
    const all = d.card.variables || [],
        [q, setQ] = useState(""),
        [role, setRole] = useState(""),
        [which, set] = useState(target?.name || all[0]?.name);
    const list = all.filter((v) => (!role || v.role === role) && v.name.toLowerCase().includes(q.toLowerCase())),
        v = list.find((t) => t.name === which) || list[0];
    const nature = v && d.variableNature?.find((item) => item.name === v.name);
    return (
        <>
            <ScientificReview review={d.scientificReview} topic="variables" />
            {d.card.qualification_status === "reviewed_historical" && (
                <Notice>The current dictionary is shown with qualification from an earlier edition. Distributions that no longer match this edition are omitted.</Notice>
            )}
            {published && restricted(r) && all.length > 0 && (
                <Notice>This restricted preview shows variable definitions and recorded population counts. Reference values, distributions and class labels are withheld.</Notice>
            )}
            <div className="split">
                <Panel title={"Variables · " + all.length} icon={Table2}>
                    <SearchBox value={q} set={setQ} placeholder="Find a variable" />
                    <div className="switch">
                        {["", "target", "metadata"].map((k) => (
                            <button key={k} aria-pressed={role === k} onClick={() => setRole(k)}>
                                {text(k || "all")}
                            </button>
                        ))}
                    </div>
                    <div className="varlist">
                        {list.map((t) => (
                            <button className={v === t ? "on" : ""} key={t.name} onClick={() => set(t.name)}>
                                {t.name}
                                <small>{t.role}</small>
                            </button>
                        ))}
                    </div>
                </Panel>
                {v ? (
                    <Panel
                        title={v.name}
                        icon={v.role === "target" ? Target : ClipboardList}
                        action={<Tag color="teal">{v.role}</Tag>}
                    >
                        <div className="vgrid">
                            <Distribution v={v} />
                            <KV
                                pairs={[
                                    ["Type", v.type],
                                    ["Scientific nature", scientificKinds[nature?.kind]],
                                    ["Scientific role", v.semantic_role && text(v.semantic_role)],
                                    ["Derived from", v.derived_from?.join(", ")],
                                    ["Equivalent to", v.equivalent_to],
                                    ["Unit", v.unit],
                                    ["Denominator", v.denominator && text(v.denominator)],
                                    ["Minimum", num(v.stats?.min)],
                                    ["First quartile", num(v.stats?.q1)],
                                    ["Median", num(v.stats?.median)],
                                    ["Third quartile", num(v.stats?.q3)],
                                    ["Maximum", num(v.stats?.max)],
                                ]}
                            />
                        </div>
                        <Disclosure
                            title="Processing directives and recorded statistics"
                            data={{ variable: v, contract: d.descriptor?.variables?.find((t) => t.name === v.name) }}
                        />
                    </Panel>
                ) : (
                    <Notice>
                        {all.length ? "No matching variables." : "No variables declared for this conversion."}
                    </Notice>
                )}
            </div>
            <Panel title="Reference sources" icon={BookOpen}>
                <p>
                    References reported by the review may describe a different version or a separate table. Only
                    declared targets belong to this conversion.
                </p>
                {d.references.map((v, i) => (
                    <Disclosure key={i} title={v.variable + " · " + v.kind + " · " + v.grain} data={v} />
                ))}
                {d.science.units && <Disclosure title="Measurement units and reference basis" data={d.science.units} />}
                {d.science.analytical_units && (
                    <Disclosure title="Analytical unit decisions" data={d.science.analytical_units} />
                )}
                <Disclosure
                    title="Curation and join key"
                    data={{ key: d.card.variable_join_key, curation: d.card.curation }}
                />
            </Panel>
        </>
    );
}
const metricRegistry = new Map(audit.metrics.map((m) => [m.metric_id, m]));
function Measurement({ group, k, v }) {
    const key = group + "." + k,
        definition = metricRegistry.get(key);
    const fraction = [
        "integrity.finite_ratio",
        "integrity.nan_ratio",
        "integrity.zero_ratio",
        "integrity.zero_column_ratio",
        "artefacts.spike_rate",
        "artefacts.jump_rate",
        "artefacts.clip_fraction",
        "quality.saturation_fraction",
        "dimensionality.cumulative_top10",
    ].includes(key);
    const display =
        typeof v === "number" ? (fraction ? num(100 * v, 5) + "%" : num(v, 6)) : v == null ? "Unavailable" : String(v);
    const row = (
        <div className="measurement">
            <div>
                <b>{text(k)}</b>
                <small>{audit.help[key]}</small>
            </div>
            <code title={String(v)}>{display}</code>
        </div>
    );
    return definition ? (
        <details className="definition">
            <summary>{row}</summary>
            <Tree data={{ exact_value: v, ...definition }} />
        </details>
    ) : (
        row
    );
}
function Quality({ r, d, source }) {
    const [q, set] = useState(""),
        sp = source?.spectral || {},
        profile = sp.profile || {},
        diag = profile.diagnostics || [];
    const ratios = sp.pca?.explained_variance_ratio || [];
    const groups = Object.entries({
        ...profile,
        spacing: sp.spacing,
        quality: sp.quality,
        dimensionality: sp.dimensionality,
    }).filter(
        ([k, v]) =>
            v && typeof v === "object" && !["diagnostics", "legacy_metric_aliases", "profile_scores"].includes(k),
    );
    return (
        <>
            {ratios.length > 0 && (
                <div className="mainGrid">
                    <Panel title="Variance by principal component" icon={ChartNoAxesColumn}>
                        <div className="scree">
                            {ratios.slice(0, 10).map((v, i) => (
                                <div key={i} title={"PC" + (i + 1) + " · " + num(100 * v, 6) + "%"}>
                                    <small>{num(100 * v, 2)}%</small>
                                    <i style={{ height: 125 * v + "px" }} />
                                    <b>PC{i + 1}</b>
                                </div>
                            ))}
                        </div>
                        <p className="fine">
                            Exploratory PCA · First {Math.min(10, ratios.length)} components · Common scale from 0 to
                            100% of variance.
                        </p>
                        <Disclosure title="Full reported variance sequence" data={sp.pca} />
                    </Panel>
                    <Panel title="Spectral structure" icon={Waves} action={<Jump row={r} tab="Signals" />}>
                        <KV
                            pairs={[
                                ["PCs to reach 95%", num(sp.dimensionality?.n_components_95)],
                                ["PCs to reach 99%", num(sp.dimensionality?.n_components_99)],
                                ["Effective rank", num(sp.dimensionality?.effective_rank)],
                                ["Repeat groups", num(profile.repeatability?.n_repeat_groups)],
                            ]}
                        />
                        <p className="fine">
                            Variance describes the spectra. Selecting components for prediction requires training data
                            and a validation design.
                        </p>
                    </Panel>
                </div>
            )}
            <Panel icon={ScanLine} title="Source measurements" action={<Tag>{source?.source_id}</Tag>}>
                <p>
                    {r.scope} · {num(source?.n_observations)} observations. Noise estimates are roughness proxies. Check
                    the producer and denominator before comparing values.
                </p>
                <SearchBox value={q} set={set} placeholder="Filter by metric, category or definition" />
                {groups.map(([group, metrics]) => {
                    const shown = Object.entries(metrics).filter(([k]) =>
                        [group, k, audit.help[group + "." + k]]
                            .join(" ")
                            .replaceAll("_", " ")
                            .toLowerCase()
                            .includes(q.toLowerCase().replaceAll("_", " ")),
                    );
                    return shown.length ? (
                        <Disclosure
                            key={group + q}
                            title={text(group) + " · " + shown.length}
                            open={!!q || group === "integrity"}
                        >
                            {shown.map(([k, v]) =>
                                typeof v === "object" && v != null ? (
                                    <Disclosure key={k} title={text(k)} data={v} />
                                ) : (
                                    <Measurement key={k} group={group} k={k} v={v} />
                                ),
                            )}
                        </Disclosure>
                    ) : null;
                })}
                {!groups.length && <p>No numeric profile was released for this block.</p>}
                <Disclosure title="Full source record · exact values and aliases" data={source} />
            </Panel>
            {diag.length > 0 && (
                <Panel title="Diagnostic hypotheses" icon={CircleHelp}>
                    <Notice>
                        Uncalibrated indicators suggest checks to run. Their scores are neither probabilities nor
                        dataset rankings.
                    </Notice>
                    {diag.map((e, i) => (
                        <Disclosure key={i} title={e.label || e.key} data={e} />
                    ))}
                    <Disclosure title="Profile scores" data={profile.profile_scores} />
                </Panel>
            )}
            <Disclosure title="Calculation protocol" data={d.card.qualification_provenance} />
        </>
    );
}
function References({ d, r }) {
    const url = providerUrl(d);
    const citation = d.descriptor?.citation;
    const articles = [...(d.papers || []), ...(d.card.provenance?.publications || d.descriptor?.publications || [])];
    const links = new Map();
    for (const article of articles) {
        const href = link(article.doi);
        if (href && href !== url) links.set(href, article.title || links.get(href) || article.doi);
    }
    return (
        <Panel
            title="References"
            icon={BookMarked}
            action={
                <Jump row={r} tab="Access">
                    Access & terms
                </Jump>
            }
        >
            {citation && <blockquote>{citation}</blockquote>}
            <div className="references">
                {url && (
                    <a className="itemlink" href={url} target="_blank" rel="noreferrer">
                        {sourceFile(url) && "Original file · "}
                        {d.study.title || r.name} <ExternalLink />
                    </a>
                )}
                {[...links].map(([href, label]) => (
                    <a className="itemlink" key={href} href={href} target="_blank" rel="noreferrer">
                        {label} <ExternalLink />
                    </a>
                ))}
            </div>
            {!citation && !links.size && !url && <p>No public reference is listed for this record.</p>}
        </Panel>
    );
}
function OriginReview({ review }) {
    if (!review) return null;
    const sections = [
        ["access", "Origin access"],
        ["terms", "Source terms"],
        ["editions", "Source editions"],
        ["visibility", "Catalog access"],
    ].filter(([key]) => review[key]?.summary);
    if (!sections.length) return null;
    return (
        <Panel title="Origin review" icon={Fingerprint}>
            {sections.map(([key, title]) => (
                <section key={key}>
                    <h4>{title}</h4>
                    <p>{review[key].summary}</p>
                    {review[key].links?.length > 0 && (
                        <div className="references">
                            {review[key].links.map(({ label, url }) => (
                                <a className="itemlink" key={url} href={url} target="_blank" rel="noreferrer">
                                    {label} <ExternalLink />
                                </a>
                            ))}
                        </div>
                    )}
                </section>
            ))}
        </Panel>
    );
}
function Sources({ d, r, field }) {
    const [original, loaded] = useState(null);
    useEffect(() => {
        if (published || !d.review.dataset_id) return;
        const controller = new AbortController();
        async function load() {
            const response = await fetch("data/" + encodeURIComponent(d.review.dataset_id) + ".claims.gz", {
                signal: controller.signal,
            });
            if (!response.ok) throw Error("Missing bundle");
            const bundle = await new Response(response.body.pipeThrough(new DecompressionStream("gzip"))).json();
            const { claims, retained_claims, ...documents } = bundle;
            loaded({
                documents,
                byField: grouped(
                    [...claims, ...retained_claims.map((c) => ({ ...c, retained: true }))],
                    (c) => c.field_path,
                ),
            });
        }
        load().catch(() => {
            if (!controller.signal.aborted) loaded({ error: true });
        });
        return () => controller.abort();
    }, [d.review.dataset_id]);
    const abc = useMemo(() => grouped(d.science.evidence || [], (e) => e.field_path), [d]);
    const [q, set] = useState(fields.includes(field) ? fieldTitle(field) : ""),
        [filter, choose] = useState(field === "conflict" ? "conflict" : "available");
    const subset = fields.filter((k) => {
        const state = d.coverage[k];
        return (
            (filter === "all" ||
                (filter === "available"
                    ? ["prior", "added", "revisited", "conflict"].includes(state)
                    : filter === state)) &&
            [
                k,
                k.replaceAll("_", " "),
                audit.fields[k][0],
                JSON.stringify(d.facts[k] || []),
                JSON.stringify(abc[k] || []),
                ...(original?.byField?.[k] || []).map((c) => JSON.stringify(c.value)),
            ]
                .join(" ")
                .toLowerCase()
                .includes(q.toLowerCase())
        );
    });
    const groups = grouped(subset, (k) => k.split(".")[0]);
    return (
        <>
            {published && <References d={d} r={r} />}
            <OriginReview review={d.originUpdate} />
            <Panel title="Sources & notes" icon={BookOpen} action={<Tag color="blue">Review · {audit.date}</Tag>}>
                {published ? (
                    <p>
                        The review records which fields are documented for this dataset. Open a field for its definition
                        and review status. A conflict indicates that the reviewed sources disagree.
                    </p>
                ) : (
                    <>
                        <p>
                            Where does each fact come from? Open a field to see the original statement, who or what it
                            describes and where to find it.
                        </p>
                        <div className="sourceKey">
                            <div>
                                <Tag color="blue">Reported</Tag>
                                <span>A publication, record or author states it.</span>
                            </div>
                            <div>
                                <Tag color="teal">Observed</Tag>
                                <span>A check of the files or their structure found it.</span>
                            </div>
                            <div>
                                <Tag color="amber">Lead</Tag>
                                <span>A possible match still needs verification.</span>
                            </div>
                            <div>
                                <Tag color="red">Conflict</Tag>
                                <span>Sources disagree on this field.</span>
                            </div>
                        </div>
                    </>
                )}
                <p className="fine">
                    {r.covered} documented fields · {d.review.candidate_only} fields with leads only · {r.conflicts}{" "}
                    conflicts
                </p>
                <div className="findline">
                    <SearchBox
                        value={q}
                        set={set}
                        placeholder={published ? "Find a field or definition" : "Find a field, statement or subject"}
                    />
                    <Select
                        label="Field status"
                        value={filter}
                        set={choose}
                        options={[
                            ["available", "Documented & conflicting"],
                            ["all", "All " + fields.length + " fields"],
                            ...Object.entries(stateNames),
                        ]}
                    />
                </div>
                <div className="ph">
                    <strong>
                        {subset.length} {subset.length === 1 ? "field" : "fields"}
                    </strong>
                    <small>
                        {published
                            ? num(d.review.documents) + " documents reviewed"
                            : "Machine draft · " + d.review.documents + " linked documents"}
                    </small>
                </div>
                {published ? null : !original ? (
                    <p>Loading original statements…</p>
                ) : original.error ? (
                    <Notice flag>Original claims could not be opened.</Notice>
                ) : null}
                {Object.entries(groups).map(([group, keys]) => (
                    <div key={group}>
                        <h4>
                            {text(group)} · {keys.length}
                        </h4>
                        {keys.map((k) => (
                            <Disclosure
                                key={k}
                                open={field === k}
                                title={
                                    <>
                                        <span>{fieldTitle(k)}</span>
                                        <Tag color={stateColor[d.coverage[k]]}>
                                            {["prior", "revisited", "added"].includes(d.coverage[k])
                                                ? "Documented"
                                                : stateNames[d.coverage[k]]}
                                        </Tag>
                                    </>
                                }
                            >
                                <p>{audit.fields[k][0]}</p>
                                <small>
                                    {stateNames[d.coverage[k]]} · <code>{k}</code>
                                </small>
                                {d.facts[k]?.map(([state, subject, val, citation, sha, src, locator, url], i) => (
                                    <div className="fact" key={i}>
                                        <Tag color={stateColor[state]}>
                                            {{ documented: "Reported", candidate: "Lead", prior: "Earlier review" }[
                                                state
                                            ] || text(state)}
                                        </Tag>{" "}
                                        <small>{subject}</small>
                                        <blockquote>{val}</blockquote>
                                        <small>
                                            {src && (
                                                <>
                                                    {src} · {locator}
                                                    <br />
                                                </>
                                            )}
                                            {citation}
                                        </small>
                                        {link(url) && (
                                            <a className="jump" target="_blank" rel="noreferrer" href={link(url)}>
                                                Open source <ExternalLink />
                                            </a>
                                        )}
                                        {sha && (
                                            <details>
                                                <summary>Source SHA-256</summary>
                                                <code>{sha}</code>
                                            </details>
                                        )}
                                    </div>
                                ))}
                                {abc[k] && (
                                    <Disclosure title={"File checks and references · " + abc[k].length} data={abc[k]} />
                                )}
                                {original?.byField?.[k] && (
                                    <Disclosure
                                        title={"Original statements · " + original.byField[k].length}
                                        data={original.byField[k]}
                                    />
                                )}
                            </Disclosure>
                        ))}
                    </div>
                ))}
                {original?.documents && (
                    <Disclosure
                        title="Documents, subjects, computations and content bindings"
                        data={original.documents}
                    />
                )}
                <Disclosure title="Review counts and provenance" data={d.review} />
            </Panel>
        </>
    );
}
function TaskScores({ task: t }) {
    const lines = [
        ["Baseline", t.baseline],
        ["Raw", t.raw],
        ["SNV", t.snv],
    ].filter(([, v]) => v && Number.isFinite(+v));
    const max = Math.max(...lines.map(([, v]) => +v));
    if (!(max > 0)) return null;
    return (
        <div className="scores">
            <div className="ph">
                <b>RMSE · {t.unit || "target units"}</b>
                <Tag color="teal">Selected · {t.chosen}</Tag>
            </div>
            {lines.map(([k, v]) => (
                <div key={k} className="barline">
                    <span>{k}</span>
                    <i>
                        <b style={{ width: (100 * v) / max + "%" }} />
                    </i>
                    <b>{num(v)}</b>
                </div>
            ))}
            <small>Selection follows the archived training protocol. Test scores are shown in fixed order.</small>
        </div>
    );
}
function Results({ d }) {
    const { tasks = [], metrics = [], manifest } = d.experiments;
    const [kind, choose] = useState(tasks.some((t) => t.kind === "external") ? "external" : "internal"),
        [q, set] = useState(""),
        [page, paginate] = useState(0);
    const hits = tasks.filter(
        (t) =>
            (!kind || t.kind === kind) &&
            [t.y, t.domain, t.task, t.source, t.target].join(" ").toLowerCase().includes(q.toLowerCase()),
    );
    return (
        <>
            <ScientificReview review={d.scientificReview} topic="design" />
            <Panel
                title="Postharvest evaluations"
                icon={ChartScatter}
                action={<Tag color="blue">{tasks.length} tasks</Tag>}
            >
                <p>
                    Archived results by direction, target and task. These experiments have their own split, exclusions
                    and transformation choices. Match the experimental version before reusing a result.
                </p>
                {!tasks.length && (
                    <Notice flag>No evaluated task is available. The archived manifest records the exclusions.</Notice>
                )}
                <div className="findline">
                    <SearchBox
                        value={q}
                        set={(v) => {
                            set(v);
                            paginate(0);
                        }}
                        placeholder="Search targets, domains and tasks"
                    />
                    <Select
                        label="Validation"
                        options={["external", "internal"]}
                        value={kind}
                        all="All tasks"
                        set={(v) => {
                            choose(v);
                            paginate(0);
                        }}
                    />
                </div>
                <p className="fine">
                    {hits.length} tasks · RMSE in target units, lower is better. Balanced accuracy is higher for better
                    classification. Intervals are as reported. Shared groups can recur across tasks.
                </p>
                {hits.slice(page * 12, page * 12 + 12).map((t, i) => {
                    const subset = metrics.filter((m) =>
                        ["source", "target", "task", "domain", "y", "kind", "unit"].every((k) => m[k] === t[k]),
                    );
                    return (
                        <Disclosure
                            key={t.job}
                            open={i === 0}
                            title={
                                <span className="taskTitle">
                                    <b>
                                        {t.y} · {t.task}
                                    </b>
                                    <small>
                                        {t.source} → {t.target}
                                    </small>
                                    <code>
                                        {t.score.toUpperCase()} {num(t.selected)} {t.unit}
                                    </code>
                                </span>
                            }
                        >
                            {t.score === "rmse" && <TaskScores task={t} />}
                            <KV
                                pairs={[
                                    ["Train / test units", t.train_units + " / " + t.test_units],
                                    ["Selected treatment", t.chosen],
                                    ["Components", t.k],
                                    ["Baseline", num(t.baseline)],
                                    ["Reported 95% interval", num(t.lo95) + " – " + num(t.hi95)],
                                    ["Split SHA-256", t.split_sha256],
                                ]}
                            />
                            <Disclosure title="Task, exclusions and design" data={t} />
                            <Disclosure title={"Associated metric rows · " + subset.length} data={subset} />
                        </Disclosure>
                    );
                })}
                <Pager n={hits.length} page={page} size={12} set={paginate} />
            </Panel>
            <Disclosure title="Archived study manifest" data={manifest} />
            {Object.entries(d.experiments)
                .filter(([k]) => !["tasks", "metrics", "manifest"].includes(k))
                .map(([k, v]) => (
                    <Disclosure key={k} title={text(k) + " · " + v.length} data={v} />
                ))}
            <Disclosure title="Evaluation policy" data={audit.policy} />
            <Disclosure title={"All original metric rows · " + metrics.length} data={metrics} />
        </>
    );
}
function BlockList({ blocks }) {
    const [q, set] = useState(""),
        [page, paginate] = useState(0);
    const list = blocks.filter((t) =>
        [t.source, t.instrument, t.shape, t.signal, t.axis_unit].join(" ").toLowerCase().includes(q.toLowerCase()),
    );
    return (
        <Panel title={"Review inventory · " + num(blocks.length) + " blocks"} icon={Boxes}>
            <p>
                Source edition as inspected by the reviewers. A block can represent repeated scans, a scene or another
                view of the same units.
            </p>
            <SearchBox
                value={q}
                set={(v) => {
                    set(v);
                    paginate(0);
                }}
                placeholder="Find a source, shape or instrument"
            />
            {list.slice(page * 12, page * 12 + 12).map((b, i) => (
                <Disclosure
                    key={b.source + i}
                    title={
                        <span className="taskTitle">
                            <b>{b.source}</b>
                            <span>{b.instrument || b.signal}</span>
                            <code>
                                {b.shape} · {b.axis_unit}
                            </code>
                        </span>
                    }
                    data={b}
                />
            ))}
            <Pager size={12} n={list.length} page={page} set={paginate} />
        </Panel>
    );
}
function Design({ d, r }) {
    const related = rows.filter((v) => r.group && v.group === r.group && v !== r);
    return (
        <>
            <ScientificReview review={d.scientificReview} topic="design" />
            <Panel title="Units and partitions" icon={FlaskConical}>
                {d.card.identity?.description?.includes("Auto-generated") ? null : (
                    <p>{d.card.identity?.description || d.study.title}</p>
                )}
                <KV
                    pairs={[
                        ["Sample IDs", num(r.n)],
                        ["Observation rows across sources", num(r.obs)],
                        ["Join key", d.card.variable_join_key],
                        ["Alignment level", d.card.alignment?.level],
                        ["Precaution group", r.group],
                        [
                            "Native partitions",
                            d.card.splits?.length ? d.card.splits.map((x) => x.name).join(", ") : "None recorded",
                        ],
                    ]}
                />
                {d.limitations && <blockquote>{d.limitations}</blockquote>}
                {related.length > 0 && (
                    <>
                        <h4>Potential overlap · keep together during evaluation</h4>
                        {related.map((t) => (
                            <a className="itemlink" key={t.id} href={href(t)}>
                                {name(t)} · {t.name}
                                <ArrowRight />
                            </a>
                        ))}
                    </>
                )}
                {d.card.warnings?.map((t, i) => (
                    <Notice flag key={i}>
                        {d.supplement && "Original review · "}
                        {t}
                    </Notice>
                ))}
                {d.card.alignment && (
                    <Disclosure title="Sample identity, coverage and repetitions" data={d.card.alignment} />
                )}
                {!!d.card.splits?.length && <Disclosure title="Supplied partitions" data={d.card.splits} />}
                {d.study.dimensions && (
                    <Disclosure title="Source review · all declared dimensions" data={d.study.dimensions} />
                )}
            </Panel>
            <Structure r={r} d={d} />
            {Object.keys(d.science).length > 0 && (
                <Panel title="Scientific review" icon={Microscope}>
                    {Object.entries(d.science)
                        .filter(([k]) => k !== "evidence")
                        .map(([k, v]) => (
                            <Disclosure title={text(k) + " · " + v.length} data={v} key={k} />
                        ))}
                </Panel>
            )}
            {d.blocks.length > 0 && <BlockList blocks={d.blocks} />}
        </>
    );
}
function Access({ r, d }) {
    const card = d.card;
    return (
        <>
            <OriginReview review={d.originUpdate} />
            <div className="mainGrid">
                <Panel title="Acquisition" icon={Download} action={<Route row={r} />}>
                    <Command r={r} d={d} />
                    <KV
                        pairs={[
                            ["Acquisition", actions[r.access]],
                            ["Preparation recipe", r.recipeVersion],
                        ]}
                    />
                    {r.local && (
                        <KV
                            pairs={[
                                ["Local inventory", r.local],
                                ["Snapshot", audit.inventory.slice(0, 10)],
                            ]}
                        />
                    )}
                    {r.access === "Token" && (
                        <Disclosure title="Read an authorized project record">
                            <p>
                                If your project hosts this dataset, ask the administrator for the HTTPS Datasets service
                                URL, the immutable record SHA-256, and a project token with <code>datasets.read</code>{" "}
                                permission. Set <code>DATASETS_SERVICE_URL</code> to the full service URL without a
                                trailing slash and <code>DATASETS_RECORD_ID</code> to the record digest.
                            </p>
                            <p>
                                Set <code>DATASETS_AUTH_HEADER_FILE</code> to the path of a mode <code>0600</code> file
                                containing a single <code>Authorization: Bearer …</code> header with your token.
                                Run the command in a new private directory.
                            </p>
                            <CodeExample
                                code={[
                                    "(",
                                    "  umask 077",
                                    '  status=$(curl --disable --silent --show-error --fail \\',
                                    "    --no-location --proto '=https' --noproxy '*' \\",
                                    '    --header "@${DATASETS_AUTH_HEADER_FILE:?}" \\',
                                    "    --write-out '%{http_code}' --output project-record.json \\",
                                    '    "${DATASETS_SERVICE_URL:?}/v1/records/${DATASETS_RECORD_ID:?}") &&',
                                    '  [ "$status" = 200 ]',
                                    ")",
                                ].join("\n")}
                            />
                            <p>
                                A successful response saves the record’s descriptor and file inventory as{" "}
                                <code>project-record.json</code>. See the{" "}
                                <a href={projectServiceGuide} target="_blank" rel="noreferrer">project service documentation</a>{" "}
                                for the separate file retrieval route and SHA-256 verification.
                            </p>
                        </Disclosure>
                    )}
                    {d.retrieval && <Disclosure title="Acquisition plan and file checksums" data={d.retrieval} />}
                </Panel>
                <Panel title="Rights and version" icon={Fingerprint}>
                    <KV
                        pairs={[
                            ["Reported source license", r.originLicense],
                            ["Source rights review (draft)", r.originReview],
                            ["Catalog license", card.governance?.license],
                            ["Visibility", visibility(r)],
                            ["Assembled copy", redistribution(r)],
                            ["Content version", r.version],
                            ["Source version or identifier", d.review.version],
                        ]}
                    />
                    <p>{card.governance?.permitted_use || card.governance?.redistribution_rights}</p>
                    {card.governance?.access_policy && <p>{card.governance.access_policy}</p>}
                    {r.conflictFields.includes("identity.access_and_license") && (
                        <Notice flag>
                            Sources disagree on access or licensing.{" "}
                            <a href={href(r, "Sources") + "/identity.access_and_license"}>Review the source terms</a>{" "}
                            before reuse.
                        </Notice>
                    )}
                    {card.governance ? (
                        <Disclosure title="Terms of use" data={card.governance} />
                    ) : (
                        <p>Consult the provider for current terms of use.</p>
                    )}
                    {published && r.tier === "public" && (
                        <>
                            <h4>Download metadata</h4>
                            <div className="actions">
                                <a className="btn" href={`data/${r.id}.card.json`} download>
                                    <Download /> Card JSON
                                </a>
                                <a className="btn" href={`data/${r.id}.croissant.json`} download>
                                    <Download /> Croissant JSON
                                </a>
                            </div>
                        </>
                    )}
                </Panel>
            </div>
            <Panel title="Attribution & provenance" icon={BookMarked}>
                <p>{card.provenance?.contributor}</p>
                {d.study.url && link(d.study.url) && (
                    <a className="itemlink" href={link(d.study.url)} target="_blank" rel="noreferrer">
                        {d.study.title}
                        <ExternalLink />
                    </a>
                )}
                {d.papers
                    ?.filter((p) => link(p.doi))
                    .map((p, i) => (
                        <a key={i} className="itemlink" href={link(p.doi)} target="_blank" rel="noreferrer">
                            {p.role} · {p.doi}
                            <ExternalLink />
                        </a>
                    ))}
                {card.provenance?.origin_sources?.map(
                    (o, i) =>
                        link(o.locator) && (
                            <a key={i} className="itemlink" href={link(o.locator)} target="_blank" rel="noreferrer">
                                {o.title || o.locator}
                                <ExternalLink />
                            </a>
                        ),
                )}
                {card.provenance && <Disclosure title="Provenance" data={card.provenance} />}
                {card.versions && (
                    <Disclosure
                        title="Versions & integrity"
                        data={{ versions: card.versions, integrity: card.integrity }}
                    />
                )}
            </Panel>
        </>
    );
}
function Record({ r, d: record, tab, field, compare, toggle }) {
    const descriptor = record.descriptor;
    // Keep a metadata-only view separate from the original qualification record.
    const d =
        r.scope === "Descriptor only"
            ? {
                  ...record,
                  card: {
                      identity: { description: descriptor.description },
                      governance: descriptor.governance,
                      provenance: { ...descriptor.provenance, origin_sources: descriptor.origin_sources },
                      sources: descriptor.sources,
                      variables: descriptor.variables,
                      versions: descriptor.versions,
                  },
              }
            : record.visualSources
              ? { ...record, card: { sources: record.visualSources } }
              : record;
    const sources = d.card.sources || [],
        targets = (d.card.variables || []).filter((v) => v.role === "target");
    // Start with the catalog image, then prefer sources with a projection or a curve.
    const [si, setSi] = useState(() => {
            const sceneIndex = sources.findIndex((s) => s.source_id === r.imageSource);
            if (sceneIndex >= 0) return sceneIndex;
            const projected = sources.findIndex((s) => s.spectral?.score_plot?.points?.length);
            if (projected >= 0) return projected;
            return Math.max(0, sources.findIndex(hasCurve));
        }),
        [vi, setVi] = useState(() => {
            const paired = new Set(sources[si]?.spectral?.xy?.map((row) => row.target));
            const hist = targets.filter((t) => t.histogram?.counts?.length);
            const candidates = hist.length ? hist : targets;
            const first = candidates.find((t) => paired.has(t.name)) ?? candidates[0];
            return Math.max(0, targets.indexOf(first));
        }),
        [action, setAction] = useState(false);
    const source = sources[si],
        declared = d.descriptor?.sources?.find((s) => s.source_id === source?.source_id);
    const sourcePicker = {
        value: si,
        set: (x) => setSi(+x),
        options: sources.map((s, i) => [
            i,
            [
                ...new Set(
                    [d.images?.[s.source_id] && "Image", s.instrument_name, s.name || s.modality, s.source_id].filter(
                        (v) => v && v.toLowerCase() !== "unknown",
                    ),
                ),
            ].join(" · "),
        ]),
    };
    const targetPicker = {
        value: vi,
        set: (x) => setVi(+x),
        options: targets.map((v, i) => [i, v.name + (v.unit ? " (" + v.unit + ")" : "")]),
    };
    const props = { r, d, source, declared, target: targets[vi], targets, field, sourcePicker, targetPicker };
    const tabs = paths.filter(
        (k) =>
            ({
                Signals: Boolean(sources.length || d.scientificReview?.some((note) => note.topic === "signals")),
                Variables: Boolean(
                    d.card.variables?.length || d.references.length ||
                    d.scientificReview?.some((note) => note.topic === "variables"),
                ),
                Quality:
                    !d.visualSources &&
                    !!source?.spectral &&
                    Object.values(source.spectral).some((v) => (Array.isArray(v) ? v.length : v != null)),
                Results: !!d.experiments.manifest?.length,
                Literature: !!d.literature?.papers.length,
            })[k] ?? true,
    );
    const active = tab === "Evidence" ? "Sources" : tabs.includes(tab) ? tab : "Overview";
    useEffect(() => {
        const el = document.querySelector(".tabs [aria-current]");
        if (el) el.parentNode.scrollLeft = el.offsetLeft - el.parentNode.offsetLeft - 16;
    }, [active]);
    const View = { Overview, Signals, Variables, Quality, Design, Results, Literature, Sources, Access }[active];
    const mainAction = "View access";
    const title = compact(r);
    const description = d.card.identity?.description;
    const subtitle = r.name !== title ? r.name.slice(title.length + 3) : null;
    const synopsis =
        description && !description.includes("Auto-generated") && description.match(/^.{1,190}?[.!?](?=\s|$)/)?.[0];
    const sub =
        subtitle ||
        synopsis ||
        (r.tier &&
            [
                r.domain,
                r.technique,
                sources.length && (sources.length === 1 ? "1 source" : num(sources.length) + " sources"),
                r.obs != null && num(r.obs) + " observations",
            ]
                .filter(Boolean)
                .join(" · "));
    return (
        <main className="record">
            <div className="crumb">
                {r.accessMode === "archive" ? <a href="#/archive">Archive</a> : <a href="#/catalog">Catalog</a>}
                <ChevronRight />
                <Domain r={r} />
                <ChevronRight />
                <code>{name(r)}</code>
            </div>
            <div className="mast">
                <div>
                    <div className="tags">
                        <Route row={r} />
                        <Tag>{tierLabels[r.tier] || "Public · Source only"}</Tag>
                        <Tag color="mint">{r.technique || r.material}</Tag>
                        {!r.tier && r.technique && r.material !== r.access && <Tag>{r.material}</Tag>}
                        {r.version && <span className="fine">v{r.version}</span>}{" "}
                        {active === "Overview" && r.scope && <span className="fine">{r.scope}</span>}
                        {r.originLicense ? (
                            <a className="fine" href={href(r, "Access")}>
                                Source · {r.originLicense}
                            </a>
                        ) : (
                            d.card.governance?.license && (
                                <span className="fine">Catalog · {d.card.governance.license}</span>
                            )
                        )}
                        {r.conflicts > 0 && (
                            <a href={href(r, "Sources") + "/conflict"}>
                                <Tag color="red">
                                    {r.conflicts} {r.conflicts === 1 ? "conflict" : "conflicts"}
                                </Tag>
                            </a>
                        )}
                    </div>
                    <h1 className={title.length > 85 ? "long" : ""}>{title}</h1>
                    {sub && sub !== r.name && <p className="subtitle">{sub}</p>}
                </div>
                <div className="actions">
                    <CompareButton r={r} compare={compare} toggle={toggle} />
                    <button className="btn primary" onClick={() => setAction(true)}>
                        {d.native?.originals ? <ArrowDownToLine /> : <Info />}
                        {mainAction}
                    </button>
                </div>
            </div>
            {action && (
                <Modal title={mainAction} close={() => setAction(false)}>
                    <Route row={r} />
                    <Command r={r} d={d} />
                    <button
                        className="jump"
                        onClick={() => {
                            setAction(false);
                            go(href(r, "Access"));
                        }}
                    >
                        Read rights and provenance <ArrowRight />
                    </button>
                </Modal>
            )}
            <div className="tabs">
                {tabs.map((t) => (
                    <a key={t} href={href(r, t)} aria-current={t === active ? "page" : undefined}>
                        {tabName(t)}
                        {t === "Variables" && <small>{d.card.variables?.length || d.references.length}</small>}
                        {t === "Results" && <small>{d.experiments.tasks?.length || 0}</small>}
                        {t === "Literature" && <small>{d.literature.papers.length}</small>}
                        {t === "Sources" && r.conflicts > 0 && (
                            <small>
                                {r.conflicts} {r.conflicts === 1 ? "conflict" : "conflicts"}
                            </small>
                        )}
                    </a>
                ))}
            </div>
            {["Signals", "Quality"].includes(active) && (
                <div className="pickers">
                    <ChartPicker label="Source" picker={sourcePicker} axis="Source" />
                    {active === "Signals" && d.card.sources.some((s) => s.spectral?.xy?.length) && (
                        <ChartPicker label="Target" picker={targetPicker} axis="Target" />
                    )}
                    {r.scope && <small>Analysis · {r.scope}</small>}
                </div>
            )}

            <View {...props} key={active + (active === "Overview" ? "" : si) + (field || "")} />
            <Disclosure
                title={
                    published
                        ? "Record details · metadata and analysis summaries"
                        : "Complete record · card, descriptor, sources and original metrics"
                }
            >
                <Tree data={record} />
            </Disclosure>
            <div className="endline">
                <small>
                    {published ? "Catalog record" : "Local research preview"} · {r.id}
                </small>
                <Copy value={location.href}>Copy link</Copy>
            </div>
        </main>
    );
}
function Coverage() {
    const [q, set] = useState(""),
        [which, change] = useState("Fields");
    const tally = grouped(rows, (r) => r.access);
    const duplicates = rows.filter((r) => !r.tier && r.access === "Duplicate").length;
    const groups = grouped(fields, (k) => k.split(".")[0]);
    return (
        <main className="coverage">
            <div className="eyebrow">
                <ClipboardList /> COLLECTION AUDIT · {audit.date}
            </div>
            <h1>
                What the catalog contains<span>.</span>
            </h1>
            <p>
                One record per passport. An S number identifies a source record. A source may have multiple blocks and
                share a population with other sources.
            </p>
            <div className="crosswalk">
                <div>
                    <b>{totals.historical} historical datasets</b>
                    <small>Catalog identifier</small>
                </div>
                <div>
                    <b>{structured - totals.historical} recent datasets</b>
                    <small>S number and dataset identifier</small>
                </div>
                <div>
                    <b>{rows.length - structured} source records</b>
                    <small>S number only · includes {num(duplicates)} {duplicates === 1 ? "duplicate" : "duplicates"}</small>
                </div>
            </div>
            <p>
                The last two groups account for the {totals.recent} recent records. The first two make up the{" "}
                {structured} structured datasets. The catalog displays {num(activeRows.length)} active records.{" "}
                <a className="link" href="#/archive">
                    View {archivedRows.length} archived notices
                </a>
                .
            </p>
            <Stats
                list={[
                    [Database, "Records", num(rows.length), "Including archived notices"],
                    [Layers, "Structured", audit.counts["Structured descriptor"], "Dataset contracts"],
                    [BookOpen, "Documented fields", num(totals.documented), "Across all records"],
                    [CircleAlert, "Conflicts", totals.conflicts, audit.counts["Documentary conflict"] + " records"],
                    totals.tasks
                        ? [
                              FlaskConical,
                              "Evaluation tasks",
                              num(totals.tasks),
                              audit.counts["Postharvest tasks"] + " datasets",
                          ]
                        : [
                              ChartScatter,
                              "PCA projections",
                              num(audit.counts["PCA scores"] || 0),
                              "Records with scores",
                          ],
                ]}
            />
            <div className="halves">
                {[
                    [Object.entries(audit.counts), "Available analyses", Activity],
                    [
                        Object.entries(tally)
                            .map(([k, v]) => [actions[k], v.length])
                            .sort((a, b) => b[1] - a[1]),
                        "Acquisition details",
                        FolderOpen,
                    ],
                ].map(([values, title, icon]) => (
                    <Panel key={title} title={title} icon={icon}>
                        {values.map(([k, n]) => (
                            <div key={k} className="barline">
                                <span>{k}</span>
                                <i>
                                    <b style={{ width: (100 * n) / rows.length + "%" }} />
                                </i>
                                <b>{num(n)}</b>
                            </div>
                        ))}
                        <p className="fine">
                            {title === "Available analyses"
                                ? "Counts include a record if at least one source or target has this output. Categories overlap."
                                : "The audit includes archived notices. The catalog groups active records by access and keeps redistribution rights separate."}
                        </p>
                    </Panel>
                ))}
            </div>
            {audit.inventory && (
                <Panel title={"Local inventory · " + audit.inventory.slice(0, 10)} icon={Database}>
                    <p>
                        The local snapshot records file availability independently of the provider route. A complete raw
                        inventory can still require preparation.
                    </p>
                    {Object.entries(grouped(rows, (r) => r.local)).map(([k, v]) => (
                        <div className="barline" key={k}>
                            <span>{k}</span>
                            <i>
                                <b style={{ width: (100 * v.length) / rows.length + "%" }} />
                            </i>
                            <b>{num(v.length)}</b>
                        </div>
                    ))}
                </Panel>
            )}
            <Panel
                title="Spectral curves"
                icon={Waves}
                action={
                    <button className="csv" onClick={() => exportSelection(rows)}>
                        <Download />
                        Record audit CSV
                    </button>
                }
            >
                <p>
                    {num(rows.reduce((n, r) => n + r.curveCount, 0))} spectral profiles across{" "}
                    {audit.counts["Quantile curve"]} records. Each record appears once below. The CSV lists the sources,
                    plots, access route and unresolved conflicts for each record.
                </p>
                {Object.entries(grouped(rows, (r) => r.signalStatus)).map(([k, v]) => (
                    <div className="barline" key={k}>
                        <span>{k}</span>
                        <i>
                            <b style={{ width: (100 * v.length) / rows.length + "%" }} />
                        </i>
                        <b>{num(v.length)}</b>
                    </div>
                ))}
            </Panel>
            <Panel title="Analysis scope" icon={ScanLine}>
                <p>Each record appears once. A selected summary can describe only part of the original material.</p>
                {Object.entries(grouped(rows, (r) => r.scope || "No analysis card")).map(([k, v]) => (
                    <div className="barline" key={k}>
                        <span>{k}</span>
                        <i>
                            <b style={{ width: (100 * v.length) / rows.length + "%" }} />
                        </i>
                        <b>{num(v.length)}</b>
                    </div>
                ))}
            </Panel>
            <Panel title="Scientific inventory" icon={Microscope}>
                <p>
                    Denis Cornet’s review adds {num(totals.added)} newly documented fields across {totals.gained}{" "}
                    records. The proposed registry has {totals.registry} keys, including {fields.length} scientific
                    fields. {totals.claims != null && `The source editions contain ${num(totals.claims)} assertions. `}
                    Applicability depends on the experiment. Counts describe documentation coverage.
                </p>
                <div className="findline">
                    <SearchBox value={q} set={set} placeholder="Search the registry and definitions" />
                    <div className="switch">
                        {["Fields", "Metrics"].map((k) => (
                            <button key={k} aria-pressed={k === which} onClick={() => change(k)}>
                                {k} · {k === "Fields" ? fields.length : audit.metrics.length}
                            </button>
                        ))}
                    </div>
                </div>
                {which === "Fields" ? (
                    Object.entries(groups).map(([g, keys]) => {
                        const filtered = keys.filter((k) =>
                            [k, ...audit.fields[k]].join(" ").toLowerCase().includes(q.toLowerCase()),
                        );
                        return filtered.length ? (
                            <Disclosure key={g + q} title={text(g) + " · " + filtered.length} open={!!q}>
                                {filtered.map((k) => {
                                    const f = audit.coverage[k];
                                    return (
                                        <div className="fielditem" key={k}>
                                            <b>{k}</b>
                                            <p>{audit.fields[k][0]}</p>
                                            <small>
                                                {audit.fields[k].slice(1).join(" · ")} · proposed deposit rules
                                            </small>
                                            <KV pairs={Object.entries(f).map(([s, n]) => [stateNames[s], num(n)])} />
                                        </div>
                                    );
                                })}
                            </Disclosure>
                        ) : null;
                    })
                ) : (
                    <>
                        <Notice>
                            The protocol 7 inventory includes legacy aliases and migration entries. Its size does not
                            count independent computed properties.
                        </Notice>
                        {audit.metrics
                            .filter((m) => JSON.stringify(m).toLowerCase().includes(q.toLowerCase()))
                            .map((m, i) => (
                                <Disclosure key={i} title={m.metric_id} data={m} />
                            ))}
                    </>
                )}
            </Panel>
        </main>
    );
}
function Archive() {
    return (
        <main className="coverage">
            <a className="jump" href="#/catalog">
                Catalog <ArrowRight />
            </a>
            <h1>Archived notices</h1>
            <p>
                These {archivedRows.length} notices remain available for provenance. Their status reflects the reviewed
                edition. A past embargo date requires confirmation from the provider.
            </p>
            {Object.entries(grouped(archivedRows, (r) => r.access)).map(([key, notices]) => (
                <Panel key={key} title={actions[key]} icon={BookOpen} action={<Tag>{notices.length}</Tag>}>
                    {notices.map((r) => (
                        <p key={r.id}>
                            <a className="link" href={href(r, "Access")}>
                                <code>{name(r)}</code> · {r.name}
                            </a>
                        </p>
                    ))}
                </Panel>
            ))}
        </main>
    );
}
function App() {
    const returnTo = useRef(null);
    const [hash, setHash] = useState(location.hash),
        [data, load] = useState(null),
        [compare, updateList] = useState([]),
        [query, update] = useState({});
    const [, screen = "home", key, tab, field] = hash.split("/");
    const r = screen === "record" ? find(key) : null;
    useEffect(() => {
        const handler = () => {
            setHash(location.hash);
            window.scrollTo(0, 0);
        };
        window.addEventListener("hashchange", handler);
        return () => window.removeEventListener("hashchange", handler);
    }, []);
    useEffect(() => {
        let active = true;
        document.title = (r ? r.name : text(screen)) + " · Datasets · nirs4all";
        if (r)
            read(r.id)
                .then((d) => {
                    if (active) load({ id: r.id, d });
                })
                .catch((e) => {
                    if (active) load({ id: r.id, error: e.message });
                });
        return () => {
            active = false;
        };
    }, [r, screen]);
    const toggle = React.useCallback(
        (id) => updateList((v) => (v.includes(id) ? v.filter((x) => x !== id) : v.length < 4 ? [...v, id] : v)),
        [],
    );
    const props = { compare, toggle };
    return (
        <>
            <header>
                <nav>
                    <a className="logo" href="#/home">
                        <img src="horizontal.svg" alt="nirs4all Datasets" />
                    </a>
                    <div className="navlinks">
                        <a href="#/home" className={screen === "home" ? "current" : ""}>
                            Home
                        </a>
                        <a href="#/catalog" className={screen === "catalog" || r ? "current" : ""}>
                            Catalog
                        </a>
                        <a href="#/coverage" className={screen === "coverage" ? "current" : ""}>
                            Coverage
                        </a>
                        <a href="#/compare" className={screen === "compare" ? "current" : ""}>
                            Compare {compare.length > 0 && <b>{compare.length}</b>}
                        </a>
                    </div>
                    <a className="ecosystem" href="https://nirs4all.org" target="_blank" rel="noreferrer">
                        nirs4all.org <ArrowUpRight />
                    </a>
                </nav>
            </header>
            {screen === "home" || !screen ? (
                <Home update={update} />
            ) : screen === "record" ? (
                !r ? (
                    <main>
                        Unknown record. <a href="#/catalog">Back to catalog</a>
                    </main>
                ) : data?.id !== r.id ? (
                    <main>Loading record…</main>
                ) : data.error ? (
                    <main>{data.error}</main>
                ) : (
                    <Record key={r.id} r={r} d={data.d} tab={tab} field={field} {...props} />
                )
            ) : screen === "archive" ? (
                <Archive />
            ) : screen === "coverage" ? (
                <Coverage />
            ) : screen === "compare" ? (
                <Compare {...props} clear={() => updateList([])} />
            ) : (
                <Catalog returnTo={returnTo} query={query} update={update} {...props} />
            )}
            {compare.length > 0 && screen !== "compare" && (
                <div className="dock">
                    {compare.map((id) => (
                        <button
                            key={id}
                            className="dockItem"
                            style={domainStyle(find(id))}
                            title={find(id).name}
                            aria-label={"Remove " + find(id).name}
                            onClick={() => toggle(id)}
                        >
                            <span>{find(id).sid || find(id).name}</span>
                            <X />
                        </button>
                    ))}
                    <button onClick={() => updateList([])} aria-label="Clear comparison">
                        <X />
                    </button>
                    <a href="#/compare">
                        <GitCompareArrows /> Compare {compare.length} of 4 <ArrowRight />
                    </a>
                </div>
            )}
            <footer>
                nirs4all Datasets
                {published ? (
                    <a className="link" href="guide.html">
                        Catalog guide
                    </a>
                ) : (
                    <span>Private design preview · Local records only</span>
                )}
            </footer>
        </>
    );
}
createRoot($("root")).render(
    index ? (
        <App />
    ) : (
        <main>
            <h1>Catalog unavailable</h1>
            <p role="alert">The catalog could not be loaded. Check your connection and try again.</p>
            <button className="btn" onClick={() => location.reload()}>
                Reload catalog
            </button>
        </main>
    ),
);
