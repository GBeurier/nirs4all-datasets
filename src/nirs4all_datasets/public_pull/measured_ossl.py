"""OSSL 1.3 soil layers, site records and standardized laboratory properties."""

from __future__ import annotations

import csv
import gzip
from pathlib import Path

import numpy as np
import pandas as pd

_LAYER = "id.layer_local_c"
_SAMPLE = "id.sample_local_c"
_SCAN = "scan.id_local_c"
_CODE = "dataset.code_ascii_txt"
_UUID = "id.layer_uuid_txt"
# Spectrum, laboratory and site counts differ. Only exact in-collection matches
# are permitted, even for apparently trivial punctuation differences.
_LAYOUTS = {
    # modality, intensity suffix, grid, spectra, lab, sites, unmatched, properties
    "LF_BRA": ("visnir", "ref", range(450, 2151, 2), 102, 102, 102, 0, 8),
    "GPKOR": ("nir", "ref", range(1400, 2501, 2), 1500, 1500, 1500, 0, 1),
    "HLF_CAN": ("mir", "abs", range(600, 4001, 2), 271, 289, 289, 12, 9),
    "PF_NZL": ("mir", "abs", range(4000, 599, -2), 775, 776, 777, 0, 27),
    "WS_SWIND": ("mir", "bc.abs", range(600, 4001, 2), 182, 189, 189, 0, 17),
}


def _check(valid: bool, message: str) -> None:
    if not valid:
        raise ValueError(f"OSSL 1.3: {message}")


def _table(path: Path, count: int, *, skip_unlinked: bool = False) -> pd.DataFrame:
    with gzip.open(path, "rt", encoding="utf-8-sig", newline="") as stream:
        rows = csv.reader(stream, strict=True)
        header = next(rows, [])
        _check(_LAYER in header and len(header) == len(set(header)), "invalid columns")
        data: list[list[str]] = []
        for row in rows:
            _check(len(row) == len(header) and len(data) < count, "invalid row dimensions")
            data.append(row)
    _check(len(data) == count, "unexpected row count")
    table = pd.DataFrame(data, columns=header)
    if skip_unlinked:
        unlinked = table[_LAYER].eq("NA")
        _check(table.loc[unlinked, _SAMPLE].tolist() == ["S40920"], "unexpected unlinked site")
        table = table.loc[~unlinked].copy()
    for field in (_LAYER, _SAMPLE, _SCAN):
        if field in table:
            keys = table[field]
            _check(keys.is_unique and not keys.str.strip().isin(["", "NA", "#N/A"]).any(), f"invalid {field}")
    return table


def read_blocks(paths: list[Path], spec: dict) -> list[tuple[str, np.ndarray, np.ndarray, pd.DataFrame]]:
    """Read three version-pinned tables in native spectral order with a left join."""
    code = spec["layout"]
    _check(code in _LAYOUTS, "unsupported collection")
    modality, signal, grid, n, n_lab, n_sites, n_missing, n_properties = _LAYOUTS[code]
    expected = [f"ossl_{kind}_v1.3.csv.gz" for kind in (modality, "soillab", "soilsite")]
    _check([p.name for p in paths] == expected, "expected spectra, laboratory and site tables")
    spectra = _table(paths[0], n)
    lab = _table(paths[1], n_lab)
    site = _table(paths[2], n_sites, skip_unlinked=code == "PF_NZL")
    keys = [_LAYER] + {"PF_NZL": [_SAMPLE], "WS_SWIND": [_SCAN]}.get(code, [])
    _check(list(spectra) == keys + [f"scan_{modality}.{k}_{signal}" for k in grid], "changed spectral layout")
    x = spectra.iloc[:, len(keys) :].to_numpy(dtype=float)
    _check(np.isfinite(x).all(), "invalid spectral values")
    _check(_CODE in site and site[_CODE].eq(code).all(), "wrong site collection")
    _check(_UUID in site and site[_UUID].nunique() == (1 if code == "WS_SWIND" else len(site)), "unexpected UUID cardinality")
    _check(len(lab.columns) == n_properties + 1 and set(lab[_LAYER]) <= set(site[_LAYER]), "invalid laboratory coverage")
    site_keys = [_LAYER, _SAMPLE] if code == "PF_NZL" else [_LAYER]
    labels = spectra[keys].merge(site, on=site_keys, how="left", sort=False, validate="1:1")
    missing = ~labels[_LAYER].isin(lab[_LAYER])
    _check(missing.sum() == n_missing and missing.equals(labels[_CODE].isna()), "unmatched layer or sample")
    labels[_CODE] = code
    labels["lab_match"] = np.where(missing, "unmatched", "exact")
    # Keep every lab field. Missing cells (including unpaired layers) stay masked.
    for field in lab.columns.drop(_LAYER):
        values = lab[field].replace("NA", np.nan).astype(float)
        _check(np.isfinite(values[lab[field] != "NA"]).all(), "non-finite lab value")
        lab[field] = values
    labels = labels.merge(lab, on=_LAYER, how="left", sort=False, validate="1:1")
    for field in site.columns:
        if field.endswith(("_cm", "_dd", "_m", "_deg")):
            labels[field] = labels[field].replace("NA", np.nan).astype(float)
        else:
            labels[field] = labels[field].replace("NA", "")
    labels.insert(0, "observation_id", code + ":" + labels[_SCAN if _SCAN in labels else _LAYER])
    labels.insert(1, "sample_id", code + ":" + labels[_SAMPLE if _SAMPLE in labels else _LAYER])
    return [(code, x, np.asarray(grid, dtype=float), labels)]
