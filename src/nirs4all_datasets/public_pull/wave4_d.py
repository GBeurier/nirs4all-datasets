"""Measured archive layouts. Read vetted members in memory, never extract executables."""

from __future__ import annotations

import io
import re
from pathlib import Path
from typing import cast
from zipfile import ZipFile

import numpy as np
import pandas as pd


def _need(ok, reason):
    if not ok:
        raise ValueError(reason)


def _members(z):
    files = [
        f for f in z.namelist() if not f.startswith("__MACOSX/") and not f.endswith("/")
    ]
    _need(len(files) == len(set(files)), "Duplicate archive member")
    return sorted(files)


def _table(z, needle):
    (member,) = [f for f in _members(z) if needle in f]
    return pd.read_csv(io.BytesIO(z.read(member)), float_precision="round_trip")


def _block(name, x, axis, metadata):
    x = np.asarray(x, float)
    a = np.asarray(axis, float)
    m = pd.DataFrame(metadata).reset_index(drop=True)
    _need(x.shape == (len(m), len(a)), "Unaligned observations")
    _need(np.all(np.diff(a) > 0) or np.all(np.diff(a) < 0), "Non-monotone axis")
    _need(
        m.observation_id.notna().all() and m.observation_id.is_unique,
        "Ambiguous identifiers",
    )
    return name, x, a, m


def _link(table, key, identifiers):
    reference = table.set_index(key, verify_integrity=True)
    _need(set(identifiers) == set(reference.index), "Mismatched keys")
    return reference.loc[list(identifiers)].reset_index()


def _snow(z):
    means = _table(z, "_average.csv")
    sd = _table(z, "_standard_deviation.csv")
    _need(
        sd.columns.equals(means.columns) and means.Wavelength.equals(sd.Wavelength),
        "SD axis or IDs",
    )
    labels = _link(
        _table(z, "_measurement_site_characteristics.csv"), "ID", means.columns[1:]
    )
    labels = labels.replace(-99, np.nan).rename(columns={"ID": "observation_id"})
    _need(
        labels.observation_id.str[:8].eq(labels.Date.astype(str)).all(),
        "Inconsistent date",
    )
    labels["surface"] = labels.TargetType.map(
        {
            1: "snow",
            2: "snow_trunk_shadow",
            3: "snow_branch_shadow",
            4: "open_ground",
            5: "lichen",
            7: "moss",
        }
    )
    _need(labels.surface.notna().all(), "Unrecognized surface")
    for field in (
        "SnowDepth",
        "SnowTemp5cm",
        "SnowTempHalf",
        "SoilTemp",
        "AirTemp",
        "GrainSize",
        "SnowPatch",
        "cloudiness",
    ):
        labels[field] = labels[field].astype(float)
    is_snow = labels.TargetType.isin([1, 2, 3])
    return [
        _block(
            name,
            means.iloc[:, 1:].T.values[mask.values],
            means.Wavelength,
            labels[mask],
        )
        for name, mask in [("snow", is_snow), ("bare", ~is_snow)]
    ]


def _pigments(z):
    out = []
    identifiers = set()
    for name in ("native", "firstderivative", "secondderivative"):
        t = _table(z, "pigments_" + name)
        if not identifiers:
            identifiers = set(t.identifier)
        _need(
            set(t.identifier) == identifiers and t.statistic.eq("average").all(),
            "Pigment keys",
        )
        labels = t.iloc[:, :4].copy()
        labels["observation_id"] = name + "_" + t.identifier
        labels["sample_id"] = "pigment_" + t.identifier
        out.append(_block(name, t.iloc[:, 4:], t.columns[4:], labels))
    return out


def _coatings(z):
    out = []
    for coating in ("PC", "SFC"):
        baseline = None
        for watts in (60, 120):
            key = f"{coating}_{watts}W"
            t = _table(z, "/01_data/" + key + ".csv")
            labels = t.iloc[:, :2].copy()
            labels["time"] = labels.time.astype(float)
            labels["coating"] = coating
            labels["irradiance"] = float(watts)
            labels["observation_id"] = (
                key
                + "_"
                + labels.wavenumber
                + "_"
                + labels.time.astype(int).astype(str)
            )
            if baseline is None:
                baseline = t[t.time == 0]
            else:
                _need(
                    baseline.equals(t[t.time == 0]), "Unverified baseline duplication"
                )
                labels = labels[t.time != 0]
                t = t[t.time != 0]
            labels.loc[labels.time == 0, "irradiance"] = np.nan
            out.append(_block(key.lower(), t.iloc[:, 2:], t.columns[2:], labels))
    return out


def _soils(paths):
    out = []
    treatments = pd.read_csv(paths[1], float_precision="round_trip")
    treatments["Sample_nr"] = treatments.Sample_nr.astype(str)
    treatments["Treatment"] = treatments.Treatment.str.strip()
    bulk = ["Sample_unique", "TOC_bulk_pc", "TIC_bulk_pc"]
    soil = treatments[["Soil", *bulk]].drop_duplicates()
    _need(soil.Soil.is_unique and len(soil) == 6, "Conflicting bulk samples")
    with ZipFile(paths[2]) as z:
        bas = _table(z, "soil_bulk_spc")
        raw = _table(z, "treatment_soil_spc")
        refs = _link(soil, "Soil", bas.ID.str.replace(" ", "_"))
        refs["observation_id"] = "bulk_" + refs.Soil
        refs["sample_id"] = refs.Soil
        out.append(_block("bulk", bas.iloc[:, 1:], bas.columns[1:], refs))
        treated = _link(treatments, "Sample_nr", raw.ID.astype(str))
        treated["observation_id"] = "treated_" + treated.Sample_nr
        treated["sample_id"] = treated.Soil
        out.append(_block("treated", raw.iloc[:, 1:], raw.columns[1:], treated))
        for key, start in [("reference_minerals", 5), ("spiking", 3)]:
            t = _table(z, key + "_spc")
            m = t.iloc[:, :start].copy()
            m["sample_id"] = key + "_" + t.material_ID
            m["observation_id"] = key + "_" + t.ID
            out.append(_block(key, t.iloc[:, start:], t.columns[start:], m))
    with ZipFile(paths[0]) as z:
        t = _table(z, "/data/spc_data_all.csv")
        all_ids = pd.concat(
            [refs.assign(ID=refs.Soil), treated.assign(ID=treated.Sample_nr)]
        )
        labels = _link(all_ids, "ID", t.ID)
        labels["Replicate"] = t.Replicate
        labels["observation_id"] = (
            "rep_" + labels.observation_id + "_" + t.Replicate.astype(str)
        )
        out.append(
            _block(
                "replicates",
                t.iloc[:, 2:],
                t.columns[2:].str.removeprefix("spc."),
                labels,
            )
        )
    return out


def _catalysis(z):
    out = []
    for key, part in (("rdc", "FTIR_RDC_irradiation"), ("dimer", "FTIR_RhCl_dimer")):
        t = _table(z, part)
        labels = {"observation_id": t.columns[1:], "condition": t.columns[1:]}
        out.append(_block(key, t.iloc[:, 1:].T, t.wavenumber_cm1, labels))
    return out


def _series(z, layout, paths):
    entries = {
        "daly_fuels": (r"[^/]+\.CSV", ",", 0, 248),
        "agricultural_particles": (r".+\.csv", ";", 1, 356),
        "ganoderma_ftir": (r"Data/FTIR/[1-8] no[12]\.csv", ";", 2, 16),
        "easylift_raman": (r"3\. Raman/data/.+\.csv", ",", 0, 4),
        "oxide_raman": (r"Data/Raman/.+\.txt", None, 1, 4),
        "ingv_kaolinite": (r"SAMPLE_1/.+\.txt", None, 1, 8),
        "alberts_ir": (r"Experimental Data/MAA-\d+/MAA-\d+[ -]IR\.csv", ";", 2, 16),
    }
    pattern, delim, skip, n = entries[layout]
    files = [k for k in _members(z) if re.fullmatch(pattern, k)]
    _need(len(files) == n, "Unexpected file count")
    if layout == "alberts_ir":
        compounds = pd.read_excel(
            io.BytesIO(z.read("Experimental Data/Reference.xlsx"))
        ).set_index("ID", verify_integrity=True)
        _need(
            set(compounds.index) == {Path(f).parent.name for f in files},
            "Reference mismatch",
        )
    if layout == "ingv_kaolinite":
        sites = pd.read_csv(paths[1]).set_index("spectrum_file", verify_integrity=True)
        _need(
            set(sites.index) == {Path(f).name.replace(".mn.", "_mn.") for f in files},
            "Missing sample metadata",
        )
    groups = {}
    for file in files:
        key = Path(file).stem
        meta = {"observation_id": key, "member": file}
        data = z.read(file)
        if layout == "daly_fuels":
            meta["sample_id"] = re.sub(r"-REP\d+$", "", key)
            meta["formulation"] = meta["sample_id"]
        elif layout == "agricultural_particles":
            _need(data.startswith(b"Wavenumber;Intensity"), "Unexpected FTIR header")
            meta["collection"] = file.split("/")[1]
        elif layout == "ganoderma_ftir":
            data = data.replace(b",", b".")
            k = int(key[0]) - 1
            meta.update(
                variant=key[0],
                replicate=key[-1],
                fungus=["G. lingzhi", "G. sessile"][k // 4],
                lignin_pct=[0.0, 0.5][(k // 2) % 2],
                post_treatment=["none", "glycerol"][k % 2],
            )
        elif layout == "easylift_raman" or layout == "oxide_raman":
            meta["preparation"] = key
        elif layout == "ingv_kaolinite":
            m = sites.loc[Path(file).name.replace(".mn.", "_mn.")]
            _need(
                f"spc_{key[14]}_kaolinite.mn".encode() in data,
                "Kaolinite header mismatch",
            )
            meta.update(
                sample_id=m.sample_name,
                acquisition_date=m.acquisition_date,
                mode=m.measurement_mode,
                site=m.location,
            )
            data = data[data.rindex(b"Wavelength") :].replace(b",", b".")
        elif layout == "alberts_ir":
            ident = Path(file).parent.name
            _need(key.startswith(ident), "Mismatched compound")
            r = compounds.loc[ident]
            meta.update(
                sample_id=ident,
                compound=r.Name,
                smiles=r.Smiles,
                formula=r["Chemical Formula"],
            )
        t = np.loadtxt(io.BytesIO(data), delimiter=delim, skiprows=skip)
        _need(t.shape[1] == 2, "Invalid spectral series")
        a = t[:, 0]
        if layout == "ingv_kaolinite":
            _need(
                len(a) == m.n_bands and np.array_equal(a, np.arange(350, 2501)),
                "Kaolinite range",
            )
        groups.setdefault(a.tobytes(), []).append((t, meta))
    out = []
    for j, rows in enumerate(groups.values(), 1):
        a = rows[0][0][:, 0]
        out.append(
            _block(f"grid_{j}", [t[:, 1] for t, _ in rows], a, [m for _, m in rows])
        )
    return out


def read(paths: list[Path], layout: str) -> list:
    """Load pinned measurement files and keep all exact native grid variants."""
    if layout == "soil_oxidation":
        return cast(list, _soils(paths))
    with ZipFile(paths[2 if layout == "ingv_kaolinite" else 0]) as z:
        handlers = {
            "snow_field": _snow,
            "pigment_qcl": _pigments,
            "wood_weathering": _coatings,
            "rdc_ftir": _catalysis,
        }
        if layout in handlers:
            return cast(list, handlers[layout](z))
        return cast(list, _series(z, layout, paths))
