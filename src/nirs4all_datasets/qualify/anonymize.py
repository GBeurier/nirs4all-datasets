"""The anonymized-tier transform: opaque variable names + z-scored numeric targets.

The ``anonymized`` :class:`~nirs4all_datasets.schema.Tier` keeps a dataset usable for benchmarking
with opaque structural keys supplied by the curator. Each variable is renamed to a generic ``var_NNN``
slot (order preserved), every NUMERIC target is z-scored (deterministic ``(x-mean)/std``), and any
identifying free text in the card (descriptions, contributor, origin/publication titles) is masked.

Two layers are transformed, by the plugin ``get()`` and the static site, in lock-step:

* :func:`anonymize_variables` rewrites the canonical ``variables.parquet`` frame (data);
* :func:`anonymize_card` rewrites the already-built ``card.json`` (metadata).

Both are pure (no network, no I/O) and deterministic — the same input always yields the same output,
so an anonymized artifact is reproducible. Descriptor slots are shared by the table and
card writers so a missing or reordered column never changes a variable's public identity.
"""
from __future__ import annotations

import copy
from typing import TYPE_CHECKING, Any

from nirs4all_datasets.variable_roles import resolved_role

if TYPE_CHECKING:  # keep the module import-light; pandas is only needed by anonymize_variables
    import pandas as pd

    from nirs4all_datasets.schema import DatasetDescriptor

# The canonical join key is structural plumbing, never a variable; it is always preserved verbatim.
_JOIN_KEY = "sample_id"
_MASK = "---"


def _generic_name(index: int) -> str:
    """Return the opaque slot name for the ``index``-th (0-based) variable column."""
    return f"var_{index + 1:03d}"


def _descriptor_slots(descriptor: DatasetDescriptor) -> dict[str, str]:
    return {v.name: _generic_name(i) for i, v in enumerate(descriptor.variables)}


def anonymize_variables(df: pd.DataFrame, descriptor: DatasetDescriptor) -> tuple[pd.DataFrame, dict[str, str]]:
    """Anonymize a canonical ``variables.parquet`` frame: z-score numeric targets, mask all names.

    Every NUMERIC target column is replaced by its z-score ``(x - mean) / std`` computed over the
    finite values (population std; when ``std == 0`` the column becomes all-zeros — a constant carries
    no distributional information to leak). Response-related or derived metadata, provenance, governance and
    undeclared fields keep their slots with values withheld. Every variable column is renamed to a generic
    ``var_NNN`` slot in descriptor order. The ``sample_id`` join key is kept verbatim
    (it is structural, not a variable) and is **not** counted in the ``var_NNN`` numbering.

    Args:
        df: The canonical per-sample variables frame (``sample_id`` + one column per variable).
        descriptor: The dataset descriptor (its ``variables`` give each column's role/type).

    Returns:
        ``(df_out, name_map)`` — a new frame (the input is not mutated) and the ``{original: generic}``
        map for every renamed variable column (``sample_id`` is not in the map).
    """
    from nirs4all_datasets.curation import _response_fields
    from nirs4all_datasets.schema import VariableRole, VarType

    slots = _descriptor_slots(descriptor)
    targets = {v.name for v in descriptor.variables if v.role is VariableRole.TARGET and v.type is VarType.NUMERIC}
    responses = _response_fields(descriptor)
    withheld = {
        v.name for v in descriptor.variables
        if v.role is VariableRole.METADATA and (v.name in responses or resolved_role(v) in {"provenance", "governance", "derived"})
    }
    out = df.copy()

    for col in out.columns:
        if col in {_JOIN_KEY, "observation_id"}:
            continue
        if col in withheld or col not in slots:
            # Replace the entire series so even categorical dictionaries cannot reveal raw labels.
            out[col] = float("nan")
            continue
        if col not in targets:
            continue
        series = out[col].astype("float64")
        finite = series[series.notna()]
        mean = float(finite.mean()) if len(finite) else 0.0
        std = float(finite.std(ddof=0)) if len(finite) else 0.0
        out[col] = (series - mean) / std if std > 0.0 else (series - mean) * 0.0

    name_map: dict[str, str] = {}
    for col in out.columns:
        if col not in {_JOIN_KEY, "observation_id"}:
            name_map[col] = slots.setdefault(col, _generic_name(len(slots)))
    out = out.rename(columns=name_map)
    return out, name_map


def _anonymize_numeric_stats(stats: dict[str, Any]) -> dict[str, Any]:
    """Replace a z-scored numeric variable's stats with range-free, normalized values.

    After z-scoring, the only honest distributional facts left are: the count, the missing count,
    mean ~ 0 and std ~ 1. Location/scale facts (min/max/median/quartiles) are dropped to ``None`` so
    the anonymized card cannot be used to reconstruct the original target range.
    """
    n = stats.get("n")
    n_missing = stats.get("n_missing")
    return {
        "n": n,
        "n_missing": n_missing,
        "min": None,
        "max": None,
        "mean": 0.0 if n else None,
        "std": 1.0 if n else None,
        "median": None,
        "q1": None,
        "q3": None,
    }


def _variable_index_map(card: dict[str, Any], descriptor: DatasetDescriptor | None) -> dict[str, str]:
    """Use descriptor slots at qualification and preserve gaps on a second masking pass."""
    names = [str(var.get("name")) for var in card.get("variables") or []]
    if descriptor is None and all(name.startswith("var_") and name[4:].isdecimal() for name in names):
        return {name: name for name in names}
    slots = _descriptor_slots(descriptor) if descriptor is not None else {}
    return {name: slots.setdefault(name, _generic_name(len(slots))) for name in names}


def _mask_variable_assets(assets: list[str], name_map: dict[str, str]) -> list[str]:
    """Rewrite ``assets/variables/<name>.png`` paths so the basename is the opaque ``var_NNN`` slot.

    A variable asset path embeds the original variable name in its filename; left as-is it would leak
    the name an anonymized card must hide. The path is rebuilt with the masked slot name, preserving
    the directory and extension. A path that does not match a known variable is dropped (it could only
    carry an identifying name).
    """
    masked: list[str] = []
    for path in assets or []:
        head, _, basename = path.rpartition("/")
        stem, dot, ext = basename.partition(".")
        generic = name_map.get(stem)
        if generic is not None:
            masked.append(f"{head}/{generic}{dot}{ext}" if head else f"{generic}{dot}{ext}")
    return masked


def anonymize_card(card: dict[str, Any], *, descriptor: DatasetDescriptor | None = None) -> dict[str, Any]:
    """Return a deep-copied card with all identifying names and free text masked.

    Variable names are replaced by their ``var_NNN`` slot; a NUMERIC variable's stats are replaced by
    the z-scored ones (mean ~ 0, std ~ 1, range-free); identifying free text (identity name/description/
    keywords, every source's human names, provenance contributor/reference method, the titles of origin
    sources and publications, and the free-text governance fields) is masked. The card's ``warnings``
    (top-level, per-source, per-variable) are **emptied**: they routinely quote original variable names
    and authored free text (e.g. ``variable 'Moisture' declared numeric ...``) and would otherwise leak.
    Origin and publication links can identify a dataset directly and are withheld.
    The input card is not mutated.
    """
    out = copy.deepcopy(card)
    if "curation" in out:
        report = out["curation"] or {}
        counts = report.get("view_counts")
        if counts is None:
            counts = {name: len(columns) for name, columns in report.get("views", {}).items()}
        out["curation"] = {
            "schema_version": report.get("schema_version"), "grain": report.get("grain"),
            "view_counts": counts, "mapping": "withheld for anonymized tier",
        }
    out.pop("study", None)
    alignment = out.get("alignment")
    if isinstance(alignment, dict) and isinstance(alignment.get("identity"), dict):
        # Identity conclusions, units, evidence and key columns quote authored text and raw column names.
        alignment["identity"].update(conclusion=_MASK, unit=_MASK, evidence=[], source_columns=[], missing_source_columns=[])
        alignment["unit"] = _MASK
    if isinstance(out.get("qualification_provenance"), dict):
        out["qualification_provenance"]["diagnostic_domain"] = None
    out.pop("assessment_selection", None)  # Population/context selectors may identify private groups.
    name_map = _variable_index_map(out, descriptor)
    # A curation-only refresh combines raw variable sections with previously masked curves.
    xy_names = {slot: slot for slot in name_map.values()}
    xy_names.update(name_map)
    out["warnings"] = []  # warnings quote original variable names / authored free text -> drop wholesale
    if "assessments" in out:
        from nirs4all_datasets.qualify.assessments import public_assessments

        out["assessments"] = public_assessments(out["assessments"], anonymized=True)

    identity = out.get("identity")
    if isinstance(identity, dict):
        identity["name"] = identity.get("id")  # the slug id is already opaque; reuse it as the display name
        identity["description"] = _MASK
        identity["keywords"] = []
        identity["domain"] = None  # the domain (e.g. "grapevine", "soil") reveals what the dataset is

    for source in out.get("sources") or []:
        if isinstance(source, dict):
            source["name"] = source.get("source_id")
            source["instrument_name"] = None
            source["warnings"] = []  # per-source warnings may quote authored text
            spectral = source.get("spectral")
            if isinstance(spectral, dict):
                profile = spectral.get("profile")
                if isinstance(profile, dict):
                    profile["diagnostics"] = [row for row in (profile.get("diagnostics") or []) if isinstance(row, dict) and row.get("key") != "vera25_like"]
                    if isinstance(profile.get("producer"), dict):
                        profile["producer"] = {key: profile["producer"][key] for key in ("name", "engine_version", "protocol_version", "scope") if key in profile["producer"]}
                    if isinstance(profile.get("signature_metadata"), dict):
                        profile["signature_metadata"]["domain_context"] = None
                for xy in spectral.get("xy") or []:
                    if isinstance(xy, dict) and xy.get("target") is not None:
                        xy["target"] = xy_names.get(str(xy.get("target")), _MASK)

    for var in out.get("variables") or []:
        if not isinstance(var, dict):
            continue
        var.pop("normalization", None)  # original names/raw parsing rules belong to private provenance
        var.pop("histogram", None)  # the raw-value histogram would leak the real distribution/range
        var.pop("warnings", None)
        if var.get("type") == "numeric":
            var.pop("class_stats", None)
            var.pop("balance", None)
            if isinstance(var.get("shape"), dict):
                # The original std/abs(mean) for a target and a shifted copy can reveal both quantities.
                var["shape"].pop("cv", None)
        if "assets" in var:
            var["assets"] = _mask_variable_assets(var.get("assets") or [], name_map)
        original = str(var.get("name"))
        var["name"] = name_map.get(original, original)
        var["unit"] = None
        stats = var.get("stats")
        if var.get("type") == "numeric" and isinstance(stats, dict) and stats:
            var["stats"] = _anonymize_numeric_stats(stats)
        elif isinstance(stats, dict):
            stats.pop("top_classes", None)  # labels can contain names of sites, products or participants

    assets = out.get("assets")
    if isinstance(assets, dict) and "variables" in assets:
        assets["variables"] = _mask_variable_assets(assets.get("variables") or [], name_map)

    governance = out.get("governance")
    if isinstance(governance, dict):
        # license + tier are legal/structural facts (kept); the free-text policy fields can name the
        # original owner/source ("Eigenvector page says ...") and are masked.
        for field in ("permitted_use", "access_policy", "redistribution_rights"):
            if governance.get(field) is not None:
                governance[field] = _MASK

    provenance = out.get("provenance")
    if isinstance(provenance, dict):
        provenance["contributor"] = _MASK
        provenance["reference_method"] = None
        provenance["warnings"] = []  # provenance warnings may quote authored free text
        provenance["origin_sources"] = []
        provenance["publications"] = []

    return out


def public_card(card: dict[str, Any], tier: Any, *, descriptor: DatasetDescriptor | None = None) -> dict[str, Any]:
    """The public-safe card for a ``tier``: :func:`anonymize_card` for ``ANONYMIZED``, current tier for historical provider cards.

    The single chokepoint every reader of ``card.json`` (the CLI ``card``, the catalog, the site) goes
    through, so an anonymized card can never be served raw.
    """
    from nirs4all_datasets.schema import Tier

    if tier is Tier.PUBLIC_ORIGIN:
        # Keep the qualified artifact and its integrity hashes intact.
        card = dict(card)
        for key in ("identity", "governance"):
            if (card.get(key) or {}).get("tier") == Tier.PRIVATE:
                card[key] = {**card[key], "tier": tier.value}
    return anonymize_card(card, descriptor=descriptor) if tier is Tier.ANONYMIZED else card


def public_descriptor(descriptor: DatasetDescriptor) -> DatasetDescriptor:
    """The public-safe descriptor for a dataset's tier.

    For the ``ANONYMIZED`` tier, a copy with every variable name masked to its ``var_NNN`` slot and every
    identifying field removed (name -> opaque id, description/keywords/domain/citation/contributor/origin &
    publication titles/DataCite); other tiers are returned unchanged. The catalog index, the plugin
    accessors, the datasheet/Croissant renderers and Dataverse publication all derive their descriptor
    fields from this, so no path can leak an anonymized identity.
    """
    from nirs4all_datasets.schema import DataverseRef, Governance, Provenance, Retrieval, RetrievalStatus, Tier

    if descriptor.tier is not Tier.ANONYMIZED:
        return descriptor
    names = _descriptor_slots(descriptor)
    # Resolve source aliases before removing them. As in _declared_dependencies,
    # an explicitly named variable owns its name even when it also occurs as an alias.
    references = {v.original_name: names[v.name] for v in descriptor.variables if v.original_name}
    references.update(names)
    variables = [
        v.model_copy(update={
            "name": names[v.name], "unit": None, "original_name": None,
            "semantic_role": resolved_role(v),
            "classes": None, "missing_values": [], "numeric_sentinels": [],
            "equivalent_to": references.get(v.equivalent_to) if v.equivalent_to else None,
            "derived_from": [references[name] for name in v.derived_from if name in references],
        })
        for v in descriptor.variables
    ]
    return descriptor.model_copy(
        update={
            "name": descriptor.id,
            "description": _MASK,
            "keywords": [],
            "domain": None,
            "citation": None,
            "sources": [source.model_copy(update={"name": source.source_id, "vendor": None, "instrument_name": None}) for source in descriptor.sources],
            "splits": [split.model_copy(update={"documented_origin": None, "path": None}) for split in descriptor.splits],
            "variables": variables,
            "provenance": Provenance(contributor=_MASK, conversion_status=descriptor.provenance.conversion_status),
            "governance": Governance(license=descriptor.governance.license),
            "publications": [],
            "origin_sources": [],
            "dataverse": DataverseRef(instance=""),
            "datacite": None,
            "retrieval": Retrieval(status=RetrievalStatus.TOKEN_REQUIRED, public_retrievable=False, public_redistributable=False),
            "generation": None,
            "reproducibility": {},
        }
    )
