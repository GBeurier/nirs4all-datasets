// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
import { useId, useState } from "react";
import { ArrowLeft, ArrowRight, BookOpen, ExternalLink } from "lucide-react";
import {
    filterReported,
    literatureSummary,
    metricName,
    reportedValue,
} from "./literature.mjs";

const associationNames = {
    uses_dataset: "Uses the dataset",
    documents_dataset: "Documents the dataset",
    declared_documentation: "Declared documentation",
    cites_dataset: "Cites the dataset",
    previous_context: "Context for an earlier edition",
    previous_documentation: "Documents an earlier edition",
    documents_edition: "Documents a specified edition",
    companion_study: "Companion study",
    experimental_context: "Experimental context",
};
const scopeNames = {
    article_only: "Article-reported result",
    study_only: "Study-specific result",
    study_subset: "Study subset",
    simulated_sensor: "Simulated sensor response",
    additional_inputs: "Model requires additional inputs",
};
const currentAssociations = new Set([
    "uses_dataset",
    "documents_dataset",
    "declared_documentation",
    "cites_dataset",
]);
const pageSize = 12;
const countLabel = (n, singular, plural) =>
    n.toLocaleString("en-US") + " " + (n === 1 ? singular : plural);
const doiUrl = (doi) =>
    "https://doi.org/" + doi.split("/").map(encodeURIComponent).join("/");

function WorkLink({ paper }) {
    if (paper.report) return <span>{paper.title}</span>;
    return (
        <a href={doiUrl(paper.doi)} target="_blank" rel="noreferrer">
            {paper.title || paper.doi}{" "}
            <ExternalLink size={14} aria-hidden="true" />
        </a>
    );
}

export function LiteraturePreview({ literature, link }) {
    const { count, paper, samples } = literatureSummary(literature);
    return (
        <section className="panel literature-preview">
            <div className="ph">
                <h3>
                    <BookOpen aria-hidden="true" /> Literature
                </h3>
                <a className="jump" href={link}>
                    View literature <ArrowRight aria-hidden="true" />
                </a>
            </div>
            <p className="fine">
                {countLabel(
                    literature.papers.length,
                    "publication",
                    "publications",
                )}
                {count > 0 &&
                    " · " +
                        countLabel(count, "reported value", "reported values")}
            </p>
            {paper && samples.length > 0 && (
                <div className="literature-example">
                    <p className="fine">
                        Reported example ·{" "}
                        {[
                            scopeNames[samples[0].scope],
                            samples[0].target,
                            samples[0].model,
                            samples[0].preprocessing,
                            samples[0].split,
                        ]
                            .filter(Boolean)
                            .join(" · ")}
                    </p>
                    <dl>
                        {samples.map((row) => (
                            <div key={row.metric}>
                                <dt>{metricName(row.metric)}</dt>
                                <dd>{reportedValue(row)}</dd>
                            </div>
                        ))}
                    </dl>
                    <small>
                        <WorkLink paper={paper} />
                    </small>
                </div>
            )}
        </section>
    );
}

function ScoreTable({ rows }) {
    const id = useId();
    const [target, setTarget] = useState("");
    const [metric, setMetric] = useState("");
    const [page, setPage] = useState(0);
    const targets = [
        ...new Set(rows.map((row) => row.target).filter(Boolean)),
    ].sort();
    const metrics = [
        ...new Set(filterReported(rows, target, "").map((row) => row.metric)),
    ].sort();
    const hits = filterReported(rows, target, metric);
    const pages = Math.ceil(hits.length / pageSize);
    const start = page * pageSize;
    const pageRows = hits.slice(start, start + pageSize);
    return (
        <>
            <div className="literature-filters">
                <label htmlFor={id + "-target"}>
                    Target
                    <select
                        id={id + "-target"}
                        value={target}
                        onChange={(event) => {
                            setTarget(event.target.value);
                            setMetric("");
                            setPage(0);
                        }}
                    >
                        <option value="">All targets</option>
                        {targets.map((label) => (
                            <option key={label}>{label}</option>
                        ))}
                    </select>
                </label>
                <label htmlFor={id + "-metric"}>
                    Metric
                    <select
                        id={id + "-metric"}
                        value={metric}
                        onChange={(event) => {
                            setMetric(event.target.value);
                            setPage(0);
                        }}
                    >
                        <option value="">All metrics</option>
                        {metrics.map((label) => (
                            <option value={label} key={label}>
                                {metricName(label)}
                            </option>
                        ))}
                    </select>
                </label>
                <p className="fine" role="status">
                    {hits.length
                        ? `${start + 1}–${start + pageRows.length} of ${hits.length.toLocaleString("en-US")} values`
                        : "No values match these filters."}
                </p>
            </div>
            <div
                className="literature-table"
                tabIndex={0}
                role="region"
                aria-label="Reported values table"
            >
                <table>
                    <caption>
                        Reported performance with the study protocol and source
                        locator
                    </caption>
                    <thead>
                        <tr>
                            <th scope="col">Target</th>
                            <th scope="col">Metric</th>
                            <th scope="col">Reported value</th>
                            <th scope="col">Model and preprocessing</th>
                            <th scope="col">Evaluation and population</th>
                            <th scope="col">Source locator</th>
                        </tr>
                    </thead>
                    <tbody>
                        {pageRows.map((row, i) => (
                            <tr key={start + i}>
                                <th scope="row">{row.target || "—"}</th>
                                <td>{metricName(row.metric)}</td>
                                <td className="literature-value">
                                    {reportedValue(row)}
                                </td>
                                <td>
                                    {row.model || "—"}
                                    {row.preprocessing && (
                                        <small>{row.preprocessing}</small>
                                    )}
                                    {row.latent_variables != null && (
                                        <small>
                                            {row.latent_variables} latent
                                            variables
                                        </small>
                                    )}
                                    {row.predictors != null && (
                                        <small>
                                            {row.predictors} predictors
                                        </small>
                                    )}
                                </td>
                                <td>
                                    {row.split || "—"}
                                    {row.population && (
                                        <small>{row.population}</small>
                                    )}
                                    <small>
                                        {scopeNames[row.scope]}
                                        {row.edition && " · " + row.edition}
                                    </small>
                                    {row.grain && (
                                        <small>
                                            Unit of analysis · {row.grain}
                                        </small>
                                    )}
                                    {row.n_calibration != null && (
                                        <small>
                                            Calibration · {row.n_calibration}
                                        </small>
                                    )}
                                    {row.n_validation != null && (
                                        <small>
                                            Validation · {row.n_validation}
                                        </small>
                                    )}
                                </td>
                                <td>
                                    {row.locator || "—"}
                                    {row.protocol_locator && (
                                        <small>
                                            Protocol · {row.protocol_locator}
                                        </small>
                                    )}
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
            {pages > 1 && (
                <div
                    className="literature-pager"
                    aria-label="Reported values pagination"
                >
                    <button
                        className="jump"
                        type="button"
                        disabled={page === 0}
                        onClick={() => setPage(page - 1)}
                    >
                        <ArrowLeft aria-hidden="true" /> Previous
                    </button>
                    <span className="fine">
                        Page {page + 1} of {pages}
                    </span>
                    <button
                        className="jump"
                        type="button"
                        disabled={page + 1 === pages}
                        onClick={() => setPage(page + 1)}
                    >
                        Next <ArrowRight aria-hidden="true" />
                    </button>
                </div>
            )}
        </>
    );
}

function Paper({ paper, initiallyOpen }) {
    const [open, setOpen] = useState(initiallyOpen);
    return (
        <article className="literature-work">
            <h4>
                <WorkLink paper={paper} />
            </h4>
            <div className="literature-meta">
                <span>{associationNames[paper.association]}</span>
                {paper.scope && <span>Source scope · {paper.scope}</span>}
                {paper.doi && paper.title && <code>{paper.doi}</code>}
            </div>
            {paper.reported?.length > 0 && (
                <details
                    open={open}
                    onToggle={(event) => setOpen(event.currentTarget.open)}
                >
                    <summary>
                        {countLabel(
                            paper.reported.length,
                            "reported value",
                            "reported values",
                        )}
                    </summary>
                    {open && <ScoreTable rows={paper.reported} />}
                </details>
            )}
        </article>
    );
}

export function Literature({ d }) {
    const { content, papers } = d.literature;
    const { count, paper: firstReported } = literatureSummary(d.literature);
    return (
        <section className="panel literature-panel">
            <div className="ph">
                <h3>
                    <BookOpen aria-hidden="true" /> Literature
                </h3>
            </div>
            <p className="fine">
                {content
                    ? `Catalog edition ${content}`
                    : `Documented study ${d.literature.study}`}{" "}
                · {countLabel(papers.length, "publication", "publications")}
                {count > 0 &&
                    " · " +
                        countLabel(count, "reported value", "reported values")}
            </p>
            {count > 0 && (
                <p>
                    Values come from the cited papers and use each study’s own
                    data, protocol and units. Check the source before comparing
                    values across studies. Where shown, ± denotes the reported
                    standard deviation.
                </p>
            )}
            {papers
                .filter((paper) => currentAssociations.has(paper.association))
                .map((paper) => (
                    <Paper
                        key={paper.doi ?? paper.report}
                        paper={paper}
                        initiallyOpen={paper === firstReported}
                    />
                ))}
            {papers.some(
                (paper) => !currentAssociations.has(paper.association),
            ) && (
                <details className="literature-history">
                    <summary>Earlier editions and related studies</summary>
                    {papers
                        .filter(
                            (paper) =>
                                !currentAssociations.has(paper.association),
                        )
                        .map((paper) => (
                            <Paper
                                key={paper.doi ?? paper.report}
                                paper={paper}
                                initiallyOpen={false}
                            />
                        ))}
                </details>
            )}
        </section>
    );
}
