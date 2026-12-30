"""Recipes for fetching and assembling selected public EcoSIS resources.

Recipes name the exact origin resource, because a CKAN package can contain many
instruments or processing variants. Spectral columns retain the origin axis.
"""

from __future__ import annotations

import csv
import json
from collections import Counter
from functools import lru_cache
from pathlib import Path
from typing import TYPE_CHECKING, Any, cast

import numpy as np
import pandas as pd

if TYPE_CHECKING:
    from nirs4all_datasets.schema import DatasetDescriptor


@lru_cache(maxsize=1)
def _recipes() -> dict[str, Any]:
    return cast(dict[str, Any], json.loads(Path(__file__).with_name("ecosis_recipes.json").read_text(encoding="utf-8")))


def supports(dataset_id: str) -> bool:
    """Return whether a verified origin recipe exists for this dataset."""
    return dataset_id in _recipes()


def originals(descriptor: DatasetDescriptor, context: Any) -> list[Path]:
    recipe = _recipes()[descriptor.id]
    blocks = recipe.get("blocks") or {"X": recipe}
    files = [item for block in blocks.values() for item in [block, *_joins(block)]]
    return [context.download(item["url"], item["filename"]) for item in files]


def _joins(recipe: dict[str, Any]) -> list[dict[str, Any]]:
    return cast(list[dict[str, Any]], recipe.get("joins", [recipe["join"]] if "join" in recipe else []))


def build(descriptor: DatasetDescriptor, context: Any) -> Path:
    """Download the selected original tables and assemble a standardized leaf.

    A recipe names one spectral resource, or one per source under ``blocks`` when a package
    publishes several measurement modes of the same samples (e.g. reflectance and transmittance).
    """
    recipe = _recipes().get(descriptor.id)
    if recipe is None:
        raise ValueError(f"No verified EcoSIS assembly recipe for {descriptor.id!r}")
    parts = recipe.get("blocks") or {descriptor.sources[0].source_id: recipe}
    if set(parts) != {source.source_id for source in descriptor.sources}:
        raise ValueError(f"EcoSIS recipe for {descriptor.id} must name one resource per source")
    spectra: dict[str, pd.DataFrame] = {}
    targets, metadata = [], []
    start = 1
    for source in descriptor.sources:
        block, y, m = _assemble(descriptor, source, parts[source.source_id], context, start, partial_targets="blocks" in recipe)
        spectra[source.source_id] = block
        targets.append(y)
        metadata.append(m)
        start += len(block)
    return Path(context.write_tables(spectra, pd.concat(targets, ignore_index=True), pd.concat(metadata, ignore_index=True)))


def _assemble(descriptor: DatasetDescriptor, source: Any, recipe: dict[str, Any], context: Any, start: int, *, partial_targets: bool) -> tuple[pd.DataFrame, pd.DataFrame, pd.DataFrame]:
    """Join one spectral resource with its declared tables; observation ids continue from ``start``."""
    path = context.download(recipe["url"], recipe["filename"])
    # pandas would rename a second "400" to "400.1", fabricating a wavelength.
    with Path(path).open(encoding="utf-8-sig", newline="") as stream:
        repeated_headers = {name for name, count in Counter(next(csv.reader(stream), [])).items() if count > 1}
    raw = pd.read_csv(path, low_memory=False)
    for join in _joins(recipe):
        extra_path = context.download(join["url"], join["filename"])
        extra = pd.read_csv(extra_path, low_memory=False, encoding=join.get("encoding", "utf-8"))
        for original, alias in join.get("rename", {}).items():
            if original not in extra:
                raise ValueError(f"EcoSIS join {join['url']} is missing expected column {original!r}")
            extra[alias] = extra[original]
        if join.get("duplicate_policy") == "first_with_records":
            key = join["on"]
            duplicates = extra.loc[extra.duplicated(key, keep=False)]
            if not duplicates.empty:
                records_name = f"raw_{Path(join['filename']).stem}_duplicate_records"
                records = pd.DataFrame(
                    [(value, rows.to_json(orient="records")) for value, rows in duplicates.groupby(key, dropna=False, sort=False)],
                    columns=[key, records_name],
                )
                extra = extra.drop_duplicates(key, keep="first").merge(records, on=key, how="left", validate="one_to_one")
        collisions = {column: f"raw_{Path(join['filename']).stem}_{column}" for column in extra if column != join["on"] and column in raw}
        extra = extra.rename(columns=collisions)
        raw = raw.merge(extra, on=join["on"], how="left", validate="many_to_one", indicator=True)
        if not join.get("allow_unmatched", False) and (raw["_merge"] != "both").any():
            raise ValueError(f"EcoSIS join {join['url']} is missing source sample IDs")
        raw = raw.drop(columns="_merge")
        for column in extra.columns:
            if column in raw and (pd.api.types.is_object_dtype(raw[column].dtype) or pd.api.types.is_string_dtype(raw[column].dtype)):
                raw[column] = raw[column].map(lambda value: value.strip() if isinstance(value, str) else value)
    declared_axis = recipe.get("axis_columns")
    if declared_axis is not None:
        aliases = {original: axis for axis, original in declared_axis.items()}
        if len(aliases) != len(declared_axis) or not aliases.keys() <= set(raw.columns):
            raise ValueError(f"{descriptor.id}: original table does not match the declared axis columns")
        raw = raw.rename(columns=aliases)
    if "filter_notnull" in recipe:
        column = recipe["filter_notnull"]
        if column not in raw:
            raise ValueError(f"EcoSIS resource is missing filter column {column!r}")
        raw = raw.loc[raw[column].notna()].reset_index(drop=True)
    if source.axis_min is None or source.axis_max is None:
        raise ValueError(f"EcoSIS recipe for {descriptor.id} requires a declared axis range")
    axis = []
    coordinates: set[float] = set()
    for column in raw.columns:
        try:
            value = float(column)
        except ValueError:
            continue
        if source.axis_min <= value <= source.axis_max:
            original = declared_axis.get(column, column) if declared_axis is not None else column
            if original in repeated_headers or value in coordinates:
                raise ValueError(f"{descriptor.id}: duplicate numeric axis coordinate {column}")
            coordinates.add(value)
            axis.append(column)
    if declared_axis is not None and set(axis) != set(declared_axis):
        raise ValueError(f"{descriptor.id}: unexpected columns within the declared axis")
    if recipe.get("drop_empty_spectra"):
        raw = raw.loc[raw[axis].notna().any(axis=1)].reset_index(drop=True)
    if len(axis) != source.n_variables:
        raise ValueError(f"EcoSIS resource {recipe['url']} has {len(axis)} axis columns; expected {source.n_variables}")
    targets = [v.name for v in descriptor.variables if v.role.value == "target"]
    # Each measurement-mode resource of a multi-source package carries its own subset of targets.
    target_columns = recipe.get("target_columns", {name: name for name in targets if not partial_targets or name in raw.columns})
    sample_column = recipe["sample_column"]
    required = [*([sample_column] if sample_column else []), *target_columns.values(), *recipe["metadata_columns"].values()]
    missing = [column for column in required if column not in raw.columns]
    if missing:
        raise ValueError(f"EcoSIS resource {recipe['url']} is missing expected columns: {missing}")
    ids = pd.Series([f"{descriptor.id}_{i:06d}" for i in range(start, start + len(raw))], name="observation_id")
    try:
        spectra = raw[axis].apply(pd.to_numeric, errors="raise")
    except (ValueError, TypeError) as exc:
        raise ValueError(f"EcoSIS resource {recipe['url']} has nonnumeric spectral values; retry the download") from exc
    if np.isinf(spectra.to_numpy(copy=False)).any():
        raise ValueError(f"EcoSIS resource {recipe['url']} has infinite spectral values")
    spectra.insert(0, "observation_id", ids)
    y = pd.DataFrame({name: raw[column] for name, column in target_columns.items()})
    for name, mapping in recipe.get("target_maps", {}).items():
        mapped = y[name].map(mapping)
        if (mapped.isna() & y[name].notna()).any():
            raise ValueError(f"EcoSIS resource has unknown category in {name}")
        y[name] = mapped
    y.insert(0, "observation_id", ids)
    metadata = pd.DataFrame({"observation_id": ids, "sample_id": raw[sample_column].astype(str) if sample_column else ids})
    if sample_column and raw[sample_column].isna().any():
        raise ValueError(f"EcoSIS resource {recipe['url']} contains missing sample identities")
    for name, column in recipe["metadata_columns"].items():
        metadata[name] = raw[column]
    metadata["ecosis_resource_id"] = recipe["resource_id"]
    if recipe.get("child"):
        metadata["SpectralRep"] = 1
    # Preserve all original non-spectral columns; targets already appear in Y.
    extra_columns = {}
    for column in raw.columns.difference(axis, sort=False):
        if column in targets and column not in recipe.get("target_maps", {}):
            continue
        output_name = f"raw_{column}" if column in targets else column
        if column in metadata.columns or column in {"dataset_id", "observation_id", "sample_id"}:
            output_name = f"raw_{column}"
        extra_columns[output_name] = raw[column]
    if extra_columns:
        metadata = pd.concat([metadata, pd.DataFrame(extra_columns)], axis=1)
    return spectra, y, metadata
