"""Fresh citrus composites and the independent laboratory traceability table."""

from __future__ import annotations

from pathlib import Path
from zipfile import ZipFile

import numpy as np
import pandas as pd

from nirs4all_datasets.public_pull.common import PullContext
from nirs4all_datasets.schema import DatasetDescriptor

_URL = "https://zenodo.org/records/22764834/files/reproducibility_package.zip?download=1"
_SHA256 = "0ac8a1336d503ad86d9dd774d9225877a134e4d9545f8911e7c9d1340e281836"
_FOLDER = "ATTENTIA_citrus_N_reproducibility/"


def supports(dataset_id: str) -> bool:
    return dataset_id == "huelva_citrus_leaf_nitrogen"


def _check_audit(rows: pd.DataFrame, audit: pd.DataFrame) -> None:
    """Bind the audit by sample ID before comparing laboratory keys and measurements."""
    for frame in (rows, audit):
        if not frame.ID_muestra.is_unique or frame.ID_muestra.str.strip().eq("").any():
            raise ValueError("Missing or repeated citrus sample ID")
    if set(rows.ID_muestra) != set(audit.ID_muestra):
        raise ValueError("Different sample sets in the citrus audit and measurements")
    ordered = audit.set_index("ID_muestra").loc[rows.ID_muestra].reset_index()
    for column in ("ID_laboratorio", "lote", "fecha_muestra", "fecha_envio", "fecha_analisis"):
        if not rows[column].equals(ordered[column]):
            raise ValueError(f"Citrus audit disagrees on {column}")
    if not rows.N_Dumas.equals(ordered.N_Dumas_pct_DM):
        raise ValueError("Citrus audit disagrees on N_Dumas")


def originals(descriptor: DatasetDescriptor, context: PullContext) -> list[Path]:
    return [context.download(_URL, sha256=_SHA256, size=772714)]


def build(descriptor: DatasetDescriptor, context: PullContext) -> Path:
    """Stage only the two pinned CSV members, preserving sample and capture keys."""
    archive = originals(descriptor, context)[0]
    with ZipFile(archive) as source:
        with source.open(_FOLDER + "citrus_leaf_nitrogen_VNIR_fresh.csv") as data:
            rows = pd.read_csv(data, sep=";", dtype=str, keep_default_na=False)
        with source.open(_FOLDER + "Dumas_traceability_audit.csv") as data:
            audit = pd.read_csv(data, sep=";", dtype=str, keep_default_na=False)
    _check_audit(rows, audit)
    obs = rows.pop("ID_captura_fresca")
    if len(obs) != 684 or not obs.is_unique or obs.str.strip().eq("").any():
        raise ValueError("Expected 684 distinct fresh citrus captures")
    axis = rows.columns[-204:]
    spectra = rows[axis].replace(",", ".", regex=True).astype(float).copy()
    if not np.isfinite(spectra.to_numpy()).all() or not np.all(np.diff(axis.astype(float)) > 0):
        raise ValueError("Invalid citrus reflectance or wavelength grid")
    spectra.insert(0, "observation_id", obs)
    metadata = rows.drop(columns=[*axis, "observaciones"]).rename(columns={"ID_muestra": "sample_id"})
    metadata.insert(0, "observation_id", obs)
    for field, prefix in (("finca", "orchard"), ("muestreador", "operator")):
        labels = {value: f"{prefix}_{i}" for i, value in enumerate(sorted(set(metadata[field]) - {""}), 1)}
        metadata[field] = metadata[field].map(labels)
    for variable in descriptor.variables:
        if variable.type.value == "numeric":
            metadata[variable.name] = pd.to_numeric(metadata[variable.name].str.replace(",", ".", regex=False))
    targets = pd.DataFrame({"observation_id": obs, "N_Dumas": metadata.pop("N_Dumas")})
    if not np.isfinite(targets.N_Dumas).all():
        raise ValueError("Incomplete Dumas measurements")
    return context.write_tables({"X": spectra}, targets, metadata)
