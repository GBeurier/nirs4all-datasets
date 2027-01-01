"""Focused coverage for original-source tabular recipe mappings."""
from types import SimpleNamespace

import numpy as np
import pandas as pd
import pytest

from nirs4all_datasets.public_pull import other


class Context:
    def __init__(self, path):
        self.path = path
        self.source_url = None
        self.result = None

    def download(self, url, filename=None):
        self.source_url = url
        return self.path

    def write_tables(self, sources, targets, metadata):
        self.result = (sources, targets, metadata)
        return self.path.parent


def test_twinspectra_keeps_both_instruments_as_sources_of_the_same_samples(tmp_path):
    path = tmp_path / "raw.csv"
    pd.DataFrame({"id": [101, 102], "sample": [1, 2], "group": ["A", "B"], "fold": [0, 1], "908.1": [0.5, 0.6]}).to_csv(path, index=False)
    context = Context(path)
    result = other.build(SimpleNamespace(id="zenodo_twinspectra_rdf_nir"), context)
    sources, y, m = context.result
    assert result == tmp_path
    assert context.source_url.startswith("https://zenodo.org/")
    assert list(sources) == ["X_fieldspec", "X_micronir"]
    assert sources["X_micronir"]["908.1"].tolist() == [0.5, 0.6]
    assert y["group"].tolist() == ["A", "B", "A", "B"]
    assert m["sample_id"].tolist() == ["1", "2", "1", "2"]
    assert m["fold"].tolist() == [0, 1, 0, 1]
    observations = pd.concat([frame["observation_id"] for frame in sources.values()], ignore_index=True)
    assert observations.is_unique and observations.equals(y["observation_id"])


def test_flanagan_original_loader_keeps_product_grouping(tmp_path):
    from nirs4all_datasets.curation import curate_tables

    spectra = tmp_path / "spectra.csv"
    products = tmp_path / "products.xlsx"
    pd.DataFrame({"label": ["A", "A", "B"], "500": [1, 2, 3], "501": [2, 3, 4]}).to_csv(spectra, index=False)
    pd.DataFrame({"Compound": ["A", "B"], "Common Application": ["x", "y"], "Solvent / Reagent": ["s", "r"], "Organic": [True, True], "Formula": ["x", "y"], "Supplier - Product": ["a", "b"], "Assay %": [99, 98], "Exposure (secs)": [1, 1], "Pixel Fill %": [2, 2], "Samples": [1, 1], "Approx. Raman bands (deviation of 2 cm-1 per external sources)": [5, 6]}).to_excel(products, index=False)

    class FlanaganContext(Context):
        def provider_files(self, *_):
            return [{"name": "raman_spectra_api_compounds.csv", "url": "spectra"}, {"name": "API_Product_Information.xlsx", "url": "products"}]

        def download(self, url, filename=None):
            return spectra if url == "spectra" else products

    context = FlanaganContext(spectra)
    other.build(SimpleNamespace(id="flanagan_api_compounds_raman"), context)
    _, targets, metadata = context.result
    assert list(targets.columns[1:]) == ["compound", "common_application", "solvent_reagent"]
    result = curate_tables("flanagan_api_compounds_raman", metadata, targets)
    assert result.structure["sample_id"].tolist() == ["A", "A", "B"]
    assert result.report["identity"]["n_samples"] == 2


def test_milk_uses_total_transmittance_and_all_targets(tmp_path):
    path = tmp_path / "raw.csv"
    metadata = {k: [1] for k in ("Cow_ID", "Fat", "Prot", "Lact", "SCC", "Urea", "Milk_yield", "Milk_Interv", "SET", "Time_Dark", "Time_Milk", "Time_PrevMilk", "Time_Sample", "Time_White")}
    fields = {f"Trans_{channel}_{i}": [float(i)] for channel in ("Tot", "Dark", "Sample", "White") for i in range(1, 257)}
    pd.DataFrame(metadata | fields).to_csv(path, index=False)
    context = Context(path)
    other.build(SimpleNamespace(id="zenodo_milk_composition_transmittance_nir"), context)
    sources, y, m = context.result
    assert np.allclose(sources["X"].iloc[0, 1:].astype(float), np.arange(1, 257))
    assert list(y.columns[1:]) == ["Fat", "Prot", "Lact", "SCC", "Urea", "Milk_yield"]
    assert m["Cow_ID"].tolist() == [1]


def test_chembl_originals_pin_version_size_and_digest(tmp_path, monkeypatch):
    from nirs4all_datasets.public_pull.common import PullContext

    descriptor = SimpleNamespace(id="chembl_ir_raman_multiblock")
    context = PullContext(descriptor.id, tmp_path, tmp_path)
    calls = []

    def metadata(url):
        calls.append(url)
        current = url.endswith("/28593698")
        return {"files": [{"name": "Raman-ChEMBL-part1.db", "download_url": "current" if current else "pinned", "size": 4_998_307_840}]}

    def download(url, filename, *, size, sha256):
        assert url == "pinned" and filename == "Raman-ChEMBL-part1.db"
        assert size == 4_998_307_840 and sha256 == "8fde570f17b9d3f6b5d44b5d7e0769ea806b1d8a59832f145e2d2ec5d43440bb"
        return tmp_path / filename

    monkeypatch.setattr(context, "get_json", metadata)
    monkeypatch.setattr(context, "download", download)
    assert other.originals(descriptor, context) == [tmp_path / "Raman-ChEMBL-part1.db"]
    assert context.provider_files("figshare", "10.6084/m9.figshare.28593698")[0]["url"] == "current"
    with pytest.raises(ValueError, match="invalid Figshare"):
        context.provider_files("figshare", "10.6084/m9.figshare.28593698.v0")
    assert calls == ["https://api.figshare.com/v2/articles/28593698/versions/3", "https://api.figshare.com/v2/articles/28593698"]
    context.session.close()


def test_chembl_preserves_native_peaks_and_distinct_frequency_axes(tmp_path, monkeypatch):
    import json
    import sqlite3
    import zlib

    path = tmp_path / "raw.db"
    with sqlite3.connect(path) as db:
        db.execute("CREATE TABLE molecule (id INTEGER, SMILES TEXT, sdf_name TEXT, database_tag TEXT, Eg REAL, Homo REAL, Lumo REAL, Dtotal REAL, isotropic_pol REAL, electronic_ext REAL, heat_capacity REAL, Rx REAL, Ry REAL, Rz REAL, Dx REAL, Dy REAL, Dz REAL, xyz_name TEXT, blob_data BLOB)")
        for number, freq in [(1, [100.5, 200.5]), (2, [90.5])]:
            data = {"freq": freq, "IR Inten": [float(i + 1) for i in range(len(freq))], "Raman Activ": [float(i + 3) for i in range(len(freq))], "atoms": [6]}
            blob = zlib.compress(json.dumps(data).encode())
            db.execute("INSERT INTO molecule VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)", (number, "C", f"CHEMBL{number}.xyz.sdf", "ChEMBL", 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, "original.xyz", blob))

    class ChemblContext(Context):
        timeout = 30

        def provider_files(self, provider, locator):
            assert locator == "10.6084/m9.figshare.28593698.v3"
            return [{"name": "Raman-ChEMBL-part1.db", "url": "https://origin.example/db", "size": path.stat().st_size}]

        def download(self, url, filename=None, **kwargs):
            return path

    monkeypatch.setattr(other, "_CHEMBL_LIMIT", 2)
    monkeypatch.setattr(other, "_CHEMBL_SIZE", path.stat().st_size)
    context = ChemblContext(path)
    other.build(SimpleNamespace(id="chembl_ir_raman_multiblock"), context)
    sources, y, m = context.result
    assert y["chembl_id"].tolist() == ["CHEMBL1", "CHEMBL2"]
    assert sources["X1"].iloc[0, 1:].tolist() == [1.0, 2.0]
    assert sources["X2"].iloc[0, 1:].tolist() == [3.0, 4.0]
    assert np.isnan(sources["X1"].iloc[1, 2])
    assert json.loads(m["mode_frequencies_cm1"].iloc[1]) == [90.5]
    assert m["Rx"].tolist() == [8.0, 8.0]
    with sqlite3.connect(path) as db:
        assert json.loads(zlib.decompress(db.execute("SELECT blob_data FROM molecule WHERE id = 1").fetchone()[0]))["freq"] == [100.5, 200.5]
    layout = json.loads((tmp_path / "pull-layout.json").read_text())
    assert layout["representation"] == "native_peak_lists"
    assert layout["sources"]["X1"]["axis_unit"] == "index"


def test_malaria_joins_publisher_sample_ids_and_keeps_stage_split(tmp_path, monkeypatch):
    import zipfile

    from nirs4all_datasets.public_pull import native

    calibration = tmp_path / "calibration.dta"
    validation = tmp_path / "validation.dta"
    pd.DataFrame({"sampleid": ["M214C001", "S214C002"], "Stage": [2, 1], "parasite_load": [12.0, 3.0], "age": [4, 5]}).to_stata(calibration, write_index=False)
    pd.DataFrame({"sampleid": ["M113G3"], "Stage": [2], "parasiteload": [22.0], "age": [6]}).to_stata(validation, write_index=False)
    archive = tmp_path / "spectra.zip"
    with zipfile.ZipFile(archive, "w") as z:
        z.writestr("Spectra training dataset oocyst infection/21C400001.spc", b"1")
        z.writestr("Spectra test dataset oocyst infection/113G00003.spc", b"3")
        z.writestr("Spectra training dataset sporozoite infection/214C00002.spc", b"5")

    class MalariaContext(Context):
        local_path = tmp_path

        def dataverse_file(self, file_id, filename, *, guestbook_id):
            assert guestbook_id == 293
            return {3326596: archive, 3326589: calibration, 3330651: validation}[file_id]

    def parse(name, payload):
        value = int(payload.decode())
        return [{"signals": {"signal": {"axis": {"values": [1000, 1001]}, "values": [value, value + 1]}}}]

    monkeypatch.setattr(native, "open_bytes", parse)
    context = MalariaContext(archive)
    other.build(SimpleNamespace(id="harvard_dataverse_malaria_anopheles_gambiae_nir"), context)
    sources, targets, metadata = context.result
    assert sources["X"]["1000"].tolist() == [1, 3, 5]
    assert targets["parasite_load"].tolist() == [12.0, 22.0, 3.0]
    assert metadata["sample_id"].tolist() == ["M214C001", "M113G3", "S214C002"]
    assert metadata["infection_stage"].tolist() == ["oocyst", "oocyst", "sporozoite"]
    assert metadata["split_original"].tolist() == ["train", "test", "train"]
    assert metadata["age"].tolist() == [4, 6, 5]


def test_malaria_does_not_submit_a_missing_guestbook_profile(tmp_path, monkeypatch):
    from nirs4all_datasets.public_pull.common import PullContext

    context = PullContext("harvard_dataverse_malaria_anopheles_gambiae_nir", tmp_path / "stage", tmp_path / "cache")
    monkeypatch.setattr(context, "get_json", lambda *_args, **_kwargs: {"data": {"nameRequired": True, "customQuestions": []}})
    monkeypatch.setattr(context.session, "post", lambda *_args, **_kwargs: (_ for _ in ()).throw(AssertionError("unexpected submission")))
    import pytest
    with pytest.raises(ValueError, match="guestbook_response.*name"):
        other.build(SimpleNamespace(id="harvard_dataverse_malaria_anopheles_gambiae_nir"), context)


def test_origin_metadata_uses_names_visible_after_canonical_conversion(tmp_path):
    context = Context(tmp_path / "source.csv")
    raw = pd.DataFrame({"target": [7], "source_file": ["raw.spc"], "source_split_index": [12]})
    other._write(context, "example", raw, {"X": pd.DataFrame({"1000": [0.4]})}, ["target"], None, "https://origin.example/raw.spc")
    metadata = context.result[2]
    assert metadata["origin_file"].tolist() == ["raw.spc"]
    assert metadata["origin_split_index"].tolist() == [12]
    assert metadata["origin_url"].tolist() == ["https://origin.example/raw.spc"]


def test_huelva_audit_joins_by_id_and_refuses_permuted_nitrogen():
    import pytest

    from nirs4all_datasets.public_pull.huelva import _check_audit

    frame = pd.DataFrame({"ID_muestra": ["1", "3"], "N_Dumas": ["1,2", "2,3"], "ID_laboratorio": ["a", "b"], "lote": "1", "fecha_muestra": "a", "fecha_envio": "b", "fecha_analisis": "c"})
    audit = frame.rename(columns={"N_Dumas": "N_Dumas_pct_DM"}).iloc[::-1]
    _check_audit(frame, audit)
    with pytest.raises(ValueError, match="N_Dumas"):
        _check_audit(frame, audit.assign(N_Dumas_pct_DM=frame.N_Dumas.tolist()))
    with pytest.raises(ValueError, match="sample sets"):
        _check_audit(frame, audit.iloc[:1])
    with pytest.raises(ValueError, match="repeated"):
        _check_audit(frame, audit.assign(ID_muestra="3"))


def test_sediment_recipe_preserves_duplicate_spectra_and_masks_both_targets(tmp_path, monkeypatch):
    from nirs4all_datasets.public_pull import sediment

    context = Context(tmp_path / "sediments.txt")
    frame = pd.DataFrame(np.zeros((537, 2151)), columns=[str(i) for i in range(350, 2501)])
    frame.insert(0, "Sample_ID", [str(i) for i in range(536)] + ["3"])
    frame["LOI"] = np.arange(537) / 10
    frame["Lake"] = np.arange(537) % 6
    frame.loc[536, "350"] = 0.25
    monkeypatch.setattr(context, "download", lambda url, **kwargs: context.path)
    monkeypatch.setattr(pd, "read_csv", lambda *args, **kwargs: frame)
    sediment.build(SimpleNamespace(id="lake_sediment_loi"), context)
    sources, targets, metadata = context.result
    assert sources["X"].observation_id.is_unique
    assert sources["X"].loc[536, "350"] == 0.25
    assert metadata.sample_id.nunique() == 536
    assert metadata.index[metadata.key_conflict == 1].tolist() == [3, 536]
    assert targets.index[targets.LOI.isna()].tolist() == [3, 536]
    assert targets.LOI.count() == 535


def test_huelva_reads_only_pinned_tables_and_keeps_capture_identity(tmp_path, monkeypatch):
    import zipfile

    from nirs4all_datasets.public_pull import huelva

    n = 684
    archive = tmp_path / "package.zip"
    ids = [f"leaf-{i}" for i in range(n)]
    audit = pd.DataFrame({"ID_muestra": ids, "ID_laboratorio": ids, "lote": "1", "fecha_muestra": "a", "fecha_envio": "b",
                          "fecha_analisis": "c", "N_Dumas_pct_DM": ["1,2"] * n})
    captures = [f"photo-{i}" for i in range(n)]
    data = audit.rename(columns={"N_Dumas_pct_DM": "N_Dumas"}).assign(ID_captura_fresca=captures, finca="A", muestreador="B", observaciones="free text")
    data = pd.concat([data, pd.DataFrame(np.ones((n, 204)), columns=list(range(400, 604)))], axis=1)
    with zipfile.ZipFile(archive, "w") as z:
        z.writestr(huelva._FOLDER + "citrus_leaf_nitrogen_VNIR_fresh.csv", data.to_csv(index=False, sep=";"))
        z.writestr(huelva._FOLDER + "Dumas_traceability_audit.csv", audit.iloc[::-1].to_csv(index=False, sep=";"))
    context = Context(archive)

    def download(url, *, sha256, size):
        assert url == huelva._URL and sha256 == huelva._SHA256 and size == 772714
        return archive

    monkeypatch.setattr(context, "download", download)
    variable = SimpleNamespace(name="N_Dumas", type=SimpleNamespace(value="numeric"))
    huelva.build(SimpleNamespace(variables=[variable]), context)
    sources, targets, metadata = context.result
    assert sources["X"].observation_id.tolist() == targets.observation_id.tolist() == captures
    assert metadata.sample_id.tolist() == ids
    assert targets.N_Dumas.eq(1.2).all() and "N_Dumas" not in metadata
    assert "observaciones" not in metadata and metadata.muestreador.eq("operator_1").all()
