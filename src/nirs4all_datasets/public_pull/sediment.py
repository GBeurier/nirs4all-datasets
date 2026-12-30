"""Public DataverseNO lake sediment reflectance and loss on ignition."""
from __future__ import annotations

from pathlib import Path

import pandas as pd

from nirs4all_datasets.public_pull.common import PullContext
from nirs4all_datasets.schema import DatasetDescriptor

_URL = "https://dataverse.no/api/access/datafile/17646?format=original"
_SHA256 = "87036f6c7167f0b0755f2016f85a4afc3c31ff4fe01f95dd028e48ad232773da"


def supports(dataset_id: str) -> bool:
    return dataset_id == "lake_sediment_loi"


def originals(descriptor: DatasetDescriptor, context: PullContext) -> list[Path]:
    return [context.download(_URL, sha256=_SHA256, size=13763460)]


def build(descriptor: DatasetDescriptor, context: PullContext) -> Path:
    """Retain the reported sample groups and mask both conflicting references."""
    path = originals(descriptor, context)[0]
    data = pd.read_csv(path, sep="\t", encoding="utf-8-sig", dtype={"Sample_ID": str})
    axis = [str(n) for n in range(350, 2501)]
    if list(data.columns) != ["Sample_ID", *axis, "LOI", "Lake"] or len(data) != 537:
        raise ValueError("Unexpected sediment observations or wavelength grid")
    conflicts = data.Sample_ID.duplicated(keep=False)
    if data.Sample_ID.isna().any() or conflicts.sum() != 2 or data.Lake.nunique() != 6 or data.LOI.isna().any():
        raise ValueError("Unexpected lake, reference or sample inventory")
    observations = [f"X1:row:{i}" for i in range(1, len(data) + 1)]
    spectra = data[axis].copy()
    spectra.insert(0, "observation_id", observations)
    metadata = pd.DataFrame({"observation_id": observations, "sample_id": data.Sample_ID, "Lake": data.Lake, "key_conflict": conflicts.astype(int)})
    targets = pd.DataFrame({"observation_id": observations, "LOI": data.LOI.mask(conflicts)})
    return context.write_tables({"X": spectra}, targets, metadata)
