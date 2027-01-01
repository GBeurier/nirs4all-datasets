"""Descriptor role inference shared by curation and the lightweight public catalog."""

import re
import unicodedata

from nirs4all_datasets.schema import Variable, VariableRole

_PASSPORT = frozenset({
    "dataset_id", "observation_id", "sample_id", "notes", "note", "license",
    "license_id", "license_url", "rights_status", "usage_scope", "source_file", "source_file_spectra",
    "source_file_metadata", "source_dataset_title", "source_dataset_url", "source_dataset_doi", "source_package_url", "source_resource",
    "source_relative_dir", "source_root", "source_grouped_y_exports", "source_member", "source_subset", "target_file",
    "source_url", "source_page", "sample_id_available", "public_release_allowed", "n_points_original", "axis_unit",
    "axis_min", "axis_max", "official_source_url", "official_data_url", "official_package_url", "standardization_batch",
    "ecosis_resource_id", "dataset", "dataset_slug", "dataset_title", "dataset_owner", "task_type",
    "trait_header", "trait_header_original", "target_original_name", "spectroscopy_type", "signal_type", "dimensions",
    "wavelength_note", "source_label", "split_original", "split_source", "original_split",
    "collection_name", "dataset_code", "source_script_reference", "feature_count_per_dimension",
    "active_status", "replaces_dataset_id",
})


def canonical_name(name: str) -> str:
    """Normalize source spellings consistently across curation and descriptor readers."""
    text = unicodedata.normalize("NFKC", str(name)).strip()
    text = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", text)
    return re.sub(r"[^\w]+", "_", text.casefold(), flags=re.UNICODE).strip("_") or "unnamed"


def is_provenance_column(name: str) -> bool:
    """Known passport fields only; source_temperature remains experimental context."""
    normalized = canonical_name(name)
    return normalized in _PASSPORT or name.casefold() in _PASSPORT or normalized.startswith(("manual_download", "license_", "doi_"))


def is_source_provenance(name: str) -> bool:
    """Identify source export bookkeeping in raw M headers."""
    normalized = canonical_name(name)
    return normalized.startswith("source_") and is_provenance_column(name)


def semantic_role(name: str, *, target: bool = False) -> str:
    """Classify known plumbing exactly; scientific API/reference names stay measured."""
    if target:
        return "measured_trait"
    if is_provenance_column(name):
        return "provenance"
    lower = canonical_name(name)
    if lower.endswith("_id") or lower.endswith("_identifier") or lower in {"spectralrep", "class_index", "replicate", "compound_rep_index", "batch_number", "pot_number", "acquisition_index"}:
        return "identifier"
    return "experimental_context"


def resolved_role(variable: Variable) -> str:
    """Resolve the role while the variable still has its original descriptor name."""
    # A context label must not turn a source locator into a predictor or
    # expose its value after masking. Keep explicit response dependencies.
    if (
        variable.role is VariableRole.METADATA and variable.semantic_role != "target_copy"
        and (is_provenance_column(variable.name) or (variable.original_name and is_provenance_column(variable.original_name)))
    ):
        return "provenance"
    return variable.semantic_role or semantic_role(variable.name, target=variable.role is VariableRole.TARGET)
