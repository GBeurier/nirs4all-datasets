"""Portable, versioned exports of already prepared Datasets and IO objects."""

from __future__ import annotations

import csv
import json
from collections.abc import Iterable, Sequence
from pathlib import Path
from tempfile import TemporaryDirectory
from typing import TYPE_CHECKING, Any

import numpy as np
import pyarrow as pa
import pyarrow.csv as arrow_csv
import pyarrow.parquet as pq

from nirs4all_datasets.dataset import NirsDataset
from nirs4all_datasets.manifest import read_manifest, sha256_file

if TYPE_CHECKING:
    from nirs4all_io import Dataset, MultimodalDataset


def _csv(path: Path, header: Sequence[str], rows: Iterable[Iterable[Any]]) -> None:
    with path.open("w", encoding="utf-8", newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(header)
        writer.writerows(rows)


def _spectra(dataset: NirsDataset, entry: dict[str, Any], archived: set[str], output: Path) -> dict[str, Any]:
    source_id = entry["source_id"]
    if Path(source_id).name != source_id or "\\" in source_id:
        raise ValueError("Invalid precision source identifier")
    path = Path(entry["path"])
    parquet = pq.ParquetFile(path)
    schema = parquet.schema_arrow
    keys = [key for key in ("observation_id", "sample_id") if key in schema.names]
    labels = [column for column in schema.names if column not in keys]
    sidecar = f"canonical/precision/{source_id}_f64.parquet"
    if sidecar in archived or (dataset._dir / sidecar).exists():
        # The owner checks the checksum, observation order and float32 projection.
        matrix = dataset.archived_x(source_id)
        ids = parquet.read(columns=keys)
        identities = zip(*(ids[key].to_pylist() for key in keys), strict=True)
        _csv(output, [*keys, *labels], ((*row, *values) for row, values in zip(identities, matrix, strict=True)))
        dtype = str(matrix.dtype)
    else:
        # Keep wide spectra bounded by a batch of roughly one million cells.
        with arrow_csv.CSVWriter(str(output), schema) as writer:
            for batch in parquet.iter_batches(batch_size=max(1, 1_000_000 // len(schema)), use_threads=False):
                writer.write_batch(batch)
        dtype = str(np.dtype(schema.field(labels[0]).type.to_pandas_dtype()))
    source = next(item for item in dataset.descriptor.sources if item.source_id == source_id)
    return {
        "source_id": source_id, "path": output.name, "format": "csv", "keys": keys, "dtype": dtype,
        "shape": [parquet.metadata.num_rows, len(labels)], "axis_coordinates": labels,
        "axis_unit": entry.get("axis_unit") or source.axis_unit.value, "axis_conversion": entry.get("axis_conversion"),
        "modality": source.modality.value, "signal_type": source.signal_type.value, "instrument_name": source.instrument_name,
    }


def _canonical(dataset: NirsDataset, root: Path) -> dict[str, Any]:
    config = dataset._config
    descriptor = dataset.descriptor
    base = dataset._dir.resolve()
    for entry in [*config["sources"], config.get("variables"), *config.get("splits", [])]:
        if entry and entry.get("path") and not Path(entry["path"]).resolve().is_relative_to(base):
            raise ValueError("A canonical table is outside the dataset directory")
    manifest = base / "manifest.json"
    archived: set[str] = set()
    provenance: dict[str, Any] = {"raw_sha256": descriptor.provenance.raw_sha256, "license": descriptor.governance.license, "citation": descriptor.citation}
    if manifest.exists():
        record = read_manifest(manifest)
        archived = {item.path for item in record.files}
        provenance.update(record.model_dump(mode="json", include={"processing_hash", "converter_name", "converter_version"}))

    tables: list[dict[str, Any]] = []

    def table(frame: Any, file: str, role: str, key: str | None, **extra: str) -> None:
        if frame is None:
            return
        key = key or ("observation_id" if "observation_id" in frame else "sample_id")
        if key not in frame:
            raise ValueError(f"{file} lacks its declared join key {key}")
        arrow_csv.write_csv(pa.Table.from_pandas(frame, preserve_index=False), str(root / file))
        tables.append({"role": role, "path": file, "join_key": key, **extra})

    # Use the same anonymization and observation grain as the public accessors.
    variables = dataset._variables_frame()
    if variables is not None:
        table(variables[0], "variables.csv", "variables", config["variables"].get("join_key"))
    table(dataset.observation_variables(), "observations.csv", "observations", "observation_id")
    for number, split in enumerate(config.get("splits", []), 1):
        table(dataset.split(split["name"]), f"split_{number:03d}.csv", "split", split.get("join_key"), name=split["name"])

    return {
        "kind": "canonical", "id": dataset.id, "name": descriptor.name, "tier": dataset.tier.value,
        "versions": descriptor.versions.model_dump(mode="json"), "provenance": provenance,
        "alignment_level": config["alignment_level"], "join_key": config["join_key"],
        "sources": [_spectra(dataset, item, archived, root / f"source_{number:03d}.csv") for number, item in enumerate(config["sources"], 1)],
        "variables": [item.model_dump(mode="json", include={"name", "role", "type", "unit"}) for item in dataset.variables()],
        "tables": tables,
    }


def _names(names: Sequence[Any] | None, count: int, reserved: Sequence[str]) -> list[str]:
    labels = [str(name) for name in names] if names is not None else []
    if len(labels) != count or len(set(labels + list(reserved))) != count + len(reserved):
        return [f"value_{index}" for index in range(count)]
    return labels


def _mixed_cell(value: Any) -> str:
    """Keep 1, "1", null and the empty string distinct in object-valued columns."""
    if isinstance(value, np.generic):
        value = value.item()
    if isinstance(value, float) and not np.isfinite(value):
        value = {"nonfinite": str(value)}
    return json.dumps(value, ensure_ascii=False, allow_nan=False)


def _series(source: Any, path: Path, present: Iterable[int]) -> None:
    times = source.axis_coordinates.get("time")
    ragged = hasattr(source, "offsets")
    has_time = source.time_coordinates is not None if ragged else times is not None
    keys = ["sample_id", "time" if has_time else "step_index"]
    labels = _names(source.feature_names or source.axis_coordinates.get("variable"), source.values.shape[-1], keys)

    def rows() -> Iterable[tuple[Any, ...]]:
        for i in present:
            series = source.values[i]
            coordinates = times
            if ragged and has_time:
                coordinates = source.time_coordinates[source.offsets[i]:source.offsets[i + 1]]
            if coordinates is None:
                coordinates = range(len(series))
            for time, row in zip(coordinates, series, strict=True):
                yield (source.sample_ids[i], time, *row)

    _csv(path, [*keys, *labels], rows())


def _arrays(source: Any, path: Path, present: Iterable[int]) -> str:
    values = source.values
    png = (source.representation_id == "gray_image" and values.dtype in (np.uint8, np.uint16)) or (source.representation_id == "rgb_image" and values.dtype == np.uint8)
    extension = "png" if png else "npy"
    folder = path.with_suffix("")
    folder.mkdir()

    def rows() -> Iterable[tuple[str, str]]:
        for i in present:
            file = folder / f"{i:08d}.{extension}"
            if png:
                from PIL import Image

                Image.fromarray(values[i]).save(file)
            else:
                np.save(file, values[i], allow_pickle=False)
            yield source.sample_ids[i], file.relative_to(path.parent).as_posix()

    _csv(path, ["sample_id", "path"], rows())
    return extension


def _source(source: Any, path: Path) -> str:
    present = (i for i, flag in enumerate(source.presence_mask) if flag)
    values = source.values
    if source.representation_id == "series_mv":
        _series(source, path, present)
    elif source.representation_id in {"gray_image", "rgb_image"} or values.ndim > 2:
        return _arrays(source, path, present)
    elif values.ndim == 1:
        _csv(path, ["sample_id", "value"], ((source.sample_ids[i], values[i]) for i in present))
    else:
        labels = _names(source.feature_names or source.axis_coordinates.get(source.axes[-1]), values.shape[-1], ["sample_id"])
        if values.dtype.kind == "O":
            _csv(path, ["sample_id", *labels], ((source.sample_ids[i], *map(_mixed_cell, values[i])) for i in present))
        else:
            _csv(path, ["sample_id", *labels], ((source.sample_ids[i], *values[i]) for i in present))
    return "csv"


def _multimodal(dataset: MultimodalDataset, root: Path, owner: Dataset | None = None) -> dict[str, Any]:
    ids = dataset.sample_ids
    columns: dict[str, Any] = {"sample_id": ids, "partition": dataset.partitions}
    for key, column in (("group", dataset.groups), ("independent_unit_id", dataset.independent_unit_ids), ("repetition_id", dataset.repetition_ids)):
        if column is not None:
            columns[key] = column

    if owner is not None:
        for key in ("origin_ids", "fold_ids", "copy_of"):
            values = getattr(owner, key)
            if values is not None:
                columns[key] = values
    sources = dataset.descriptors()
    for number, descriptor in enumerate(sources, 1):
        name = descriptor["source_id"]
        source = dataset.sources[name]
        if tuple(source.sample_ids) != tuple(ids):
            raise ValueError(f"IO source {name!r} is not aligned to the cohort")
        stem = f"source_{number:03d}"
        path = root / f"{stem}.csv"
        columns[f"{stem}_present"] = source.presence_mask
        descriptor.update(path=path.name, presence_column=f"{stem}_present", format=_source(source, path))
        if source.values.dtype.kind == "O":
            descriptor["cell_encoding"] = "json"
    _csv(root / "samples.csv", list(columns), zip(*columns.values(), strict=True))
    index: dict[str, Any] = {
        "kind": "multimodal", "name": dataset.name, "source_alignment": dataset.source_alignment,
        "task_type": dataset.task_type, "join_key": "sample_id", "samples": "samples.csv",
        "target_names": list(dataset.target_names), "sources": sources,
    }
    if dataset.metadata:
        labels = _names(list(dataset.metadata), len(dataset.metadata), ["sample_id"])
        metadata_columns = []
        encodings = []
        for column in dataset.metadata.values():
            types = {type(cell).__name__ for cell in column if cell is not None}
            metadata_columns.append(map(_mixed_cell, column) if len(types) > 1 else column)
            encodings.append("json" if len(types) > 1 else next(iter(types), "null"))
        _csv(root / "metadata.csv", ["sample_id", *labels], zip(ids, *metadata_columns, strict=True))
        index.update(metadata="metadata.csv", metadata_names=list(dataset.metadata), metadata_encodings=encodings)
    if dataset.y is not None:
        shape = (len(ids), len(dataset.target_names))
        y = dataset.y.reshape(shape)
        mask = dataset.target_mask.reshape(shape)
        header = ["sample_id", *_names(dataset.target_names, shape[1], ["sample_id"])]
        # A false flag can withhold a finite value. Do not expose it as a label in a general-purpose CSV.
        def targets() -> Iterable[tuple[Any, ...]]:
            for sid, row, flags in zip(ids, y, mask, strict=True):
                cells = map(_mixed_cell, row) if y.dtype.kind == "O" else row
                yield (sid, *(v if valid else None for v, valid in zip(cells, flags, strict=True)))

        _csv(root / "targets.csv", header, targets())
        _csv(root / "target_mask.csv", header, ((sid, *flags) for sid, flags in zip(ids, mask, strict=True)))
        index.update(targets="targets.csv", target_mask="target_mask.csv", target_dtype=str(y.dtype), target_shape=list(dataset.y.shape))
        if y.dtype.kind == "O":
            index["target_cell_encoding"] = "json"
    return index


def export_standard(dataset: NirsDataset | MultimodalDataset | Dataset, out_dir: str | Path) -> Path:
    """Write a versioned local interchange directory without modifying the input.

    Args:
        dataset: A prepared canonical dataset or an IO multimodal cohort.
        out_dir: New directory for UTF-8 CSV files, PNG or NPY samples and index.json.

    Returns:
        The new directory. Its index contains relative paths and SHA-256 digests.
        Unobserved source rows are omitted and withheld labels are blank. Use the
        sample presence columns and target mask to identify valid observations.

    Raises:
        FileExistsError: The destination already exists.
        TypeError: The object is not a supported prepared dataset.
    """
    destination = Path(out_dir)
    if destination.exists() or destination.is_symlink():
        raise FileExistsError(destination)
    destination.parent.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=destination.parent) as temp:
        root = Path(temp)
        if isinstance(dataset, NirsDataset):
            index = _canonical(dataset, root)
        else:
            from nirs4all_io import Dataset, MultimodalDataset

            if isinstance(dataset, Dataset):
                index = _multimodal(dataset.multimodal, root, owner=dataset)
            elif isinstance(dataset, MultimodalDataset):
                index = _multimodal(dataset, root)
            else:
                raise TypeError("Standard export requires a NirsDataset or IO MultimodalDataset")
        return _publish(index, root, destination)


def _publish(index: dict[str, Any], root: Path, destination: Path) -> Path:
    hashes = {file.relative_to(root).as_posix(): sha256_file(file) for file in sorted(root.rglob("*")) if file.is_file()}
    index.update(schema="nirs4all.datasets.standard", schema_version=1, sha256=hashes)
    (root / "index.json").write_text(json.dumps(index, ensure_ascii=False, indent=2, allow_nan=False) + "\n", encoding="utf-8")
    if destination.exists() or destination.is_symlink():
        raise FileExistsError(destination)
    root.rename(destination)
    return destination


def export_signals(files: Sequence[str | Path], out_dir: str | Path) -> Path:
    """Export instrument signals via the embedded Formats registry, preserving each native grid."""
    from nirs4all_datasets.public_pull.native import open_records

    if not files or isinstance(files, (str, bytes)):
        raise ValueError("Provide a sequence of instrument files")
    destination = Path(out_dir)
    if destination.exists() or destination.is_symlink():
        raise FileExistsError(destination)
    destination.parent.mkdir(parents=True, exist_ok=True)
    records: list[dict[str, Any]] = []
    with TemporaryDirectory(dir=destination.parent) as temp:
        root = Path(temp)
        for file in files:
            decoded = open_records(file)
            if not decoded:
                raise ValueError(f"No instrument records in {Path(file).name}")
            for record in decoded:
                if not record["signals"]:
                    raise ValueError(f"No signals in {Path(file).name}")
                for number, signal in enumerate(record["signals"].values(), 1):
                    axis = signal["axis"].pop("values")
                    values = signal.pop("values")
                    if signal.get("shape") != [len(axis)] or len(values) != len(axis):
                        raise ValueError("A signal CSV requires one value per native coordinate")
                    name = f"record_{len(records) + 1:05d}_signal_{number:03d}.csv"
                    _csv(root / name, ["coordinate", "value"], zip(axis, values, strict=True))
                    signal["path"] = name
                for source in record["provenance"]["sources"]:
                    if source.get("path"):
                        source["path"] = Path(source["path"]).name
                records.append(record)
        return _publish({"kind": "instrument", "records": records}, root, destination)
